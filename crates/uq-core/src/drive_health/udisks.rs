//! Reading drives from UDisks2, which asks each drive for its health itself every ten minutes
//! while it is awake. Nothing here can raise a password prompt.

use std::collections::HashMap;

use zbus::fdo::ManagedObjects;
use zbus::wire::{OwnedObjectPath, OwnedVariant as OwnedValue, Variant as Value};

use super::{Drive, Kind, NoSmart, Smart};

pub const NAME: &str = "org.freedesktop.UDisks2";
const PATH: &str = "/org/freedesktop/UDisks2";
const DRIVE: &str = "org.freedesktop.UDisks2.Drive";
const ATA: &str = "org.freedesktop.UDisks2.Drive.Ata";
const NVME: &str = "org.freedesktop.UDisks2.NVMe.Controller";
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
const FILESYSTEM: &str = "org.freedesktop.UDisks2.Filesystem";
/// A reading older than this is asked for again.
const STALE: u64 = 24 * 3600;

type Props = HashMap<String, OwnedValue>;

/// Whether to have the drives read their health again first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// Take what UDisks2 has.
    No,
    /// Only drives with no reading, or an old one, and without waking a sleeping disk.
    IfOld,
    /// Every drive, waking it if need be.
    Now,
}

fn props<'a>(
    o: &'a HashMap<zbus::names::OwnedInterfaceName, Props>,
    iface: &str,
) -> Option<&'a Props> {
    o.iter().find(|(k, _)| k.as_str() == iface).map(|(_, v)| v)
}

fn get<T: TryFrom<OwnedValue>>(p: &Props, key: &str) -> Option<T> {
    T::try_from(p.get(key)?.try_clone().ok()?).ok()
}

/// Text a drive reports, for a label: no control characters, single spaces, not too long.
fn clean(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_control()).take(120).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Kelvin to whole degrees Celsius; 0 is "not known".
fn celsius(kelvin: f64) -> Option<i32> {
    (kelvin > 0.0).then(|| (kelvin - 273.15).round() as i32)
}

fn known(n: u64) -> Option<u64> {
    (n > 0).then_some(n)
}

fn ata(p: &Props) -> Result<Smart, NoSmart> {
    if get(p, "SmartSupported") != Some(true) {
        return Err(NoSmart::Unsupported);
    }
    if get(p, "SmartEnabled") != Some(true) {
        return Err(NoSmart::Off);
    }
    let updated: u64 = get(p, "SmartUpdated").unwrap_or(0);
    if updated == 0 {
        return Err(NoSmart::NotYet);
    }
    // -1 is "not known" in both.
    let attrs: i32 = get(p, "SmartNumAttributesFailing").unwrap_or(-1);
    let bad: i64 = get(p, "SmartNumBadSectors").unwrap_or(-1);
    Ok(Smart {
        failing: get(p, "SmartFailing").unwrap_or(false),
        attrs_failing: u32::try_from(attrs).unwrap_or(0),
        bad_sectors: u64::try_from(bad).ok(),
        selftest: get(p, "SmartSelftestStatus").unwrap_or_default(),
        temp_c: get(p, "SmartTemperature").and_then(celsius),
        hours: get::<u64>(p, "SmartPowerOnSeconds").and_then(|s| known(s / 3600)),
        updated,
        ..Smart::default()
    })
}

/// `attrs` are the answers of `SmartGetAttributes`: empty when the controller refused.
fn nvme(p: &Props, attrs: &Props) -> Result<Smart, NoSmart> {
    let updated: u64 = get(p, "SmartUpdated").unwrap_or(0);
    if updated == 0 {
        return Err(NoSmart::NotYet);
    }
    Ok(Smart {
        critical: get(p, "SmartCriticalWarning").unwrap_or_default(),
        media_errors: get(attrs, "media_errors"),
        percent_used: get(attrs, "percent_used"),
        selftest: get(p, "SmartSelftestStatus").unwrap_or_default(),
        temp_c: get::<u16>(p, "SmartTemperature").and_then(|k| celsius(f64::from(k))),
        hours: get(p, "SmartPowerOnHours").and_then(known),
        updated,
        ..Smart::default()
    })
}

/// The drive a block device sits on: its own, or the one under an unlocked encrypted volume.
fn drive_of(objects: &ManagedObjects, block: &Props) -> Option<OwnedObjectPath> {
    let own: OwnedObjectPath = get(block, "Drive")?;
    if own.as_str() != "/" {
        return Some(own);
    }
    let backing: OwnedObjectPath = get(block, "CryptoBackingDevice")?;
    get(props(objects.get(&backing)?, BLOCK)?, "Drive")
}

/// Where each drive's file systems are mounted.
fn mounts(objects: &ManagedObjects) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for o in objects.values() {
        let (Some(block), Some(fs)) = (props(o, BLOCK), props(o, FILESYSTEM)) else {
            continue;
        };
        let points: Vec<Vec<u8>> = get(fs, "MountPoints").unwrap_or_default();
        let Some(drive) = drive_of(objects, block).filter(|_| !points.is_empty()) else {
            continue;
        };
        let list = out.entry(drive.as_str().to_string()).or_default();
        for p in points {
            // Paths arrive as NUL-terminated bytes.
            let text = String::from_utf8_lossy(&p);
            list.push(clean(text.trim_end_matches('\0')));
        }
    }
    for list in out.values_mut() {
        list.sort_by_key(|p| (p.len(), p.clone()));
        list.dedup();
    }
    out
}

fn kind(d: &Props, is_nvme: bool, is_ata: bool) -> Kind {
    match get::<i32>(d, "RotationRate") {
        _ if is_nvme => Kind::Ssd,
        // A USB stick or a card doesn't turn either.
        Some(0) if is_ata => Kind::Ssd,
        // -1 turns at a speed it doesn't tell.
        Some(r) if r != 0 => Kind::Hdd,
        _ => Kind::Other,
    }
}

async fn objects(conn: &zbus::Connection) -> zbus::Result<ManagedObjects> {
    let om = zbus::fdo::ObjectManagerProxy::builder(conn)
        .destination(NAME)
        .path(PATH)
        .build()
        .await?;
    Ok(om.get_managed_objects().await?)
}

async fn call(
    conn: &zbus::Connection,
    path: &str,
    iface: &str,
    method: &str,
    options: &[&str],
) -> zbus::Result<zbus::Message> {
    let options: HashMap<&str, Value> = options.iter().map(|o| (*o, Value::from(true))).collect();
    conn.call_method(Some(NAME), path, Some(iface), method, &(options,))
        .await
}

const QUIET: &str = "auth.no_user_interaction";

/// Have the drives `ask` picks read their health again. Whether any did. One that refuses (it
/// sleeps, it is busy) keeps its last reading.
async fn update(conn: &zbus::Connection, all: &ManagedObjects, ask: Ask) -> bool {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut any = false;
    for (path, o) in all {
        let (iface, p) = match (props(o, NVME), props(o, ATA)) {
            (Some(p), _) => (NVME, p),
            (_, Some(p)) if get(p, "SmartEnabled") == Some(true) => (ATA, p),
            _ => continue,
        };
        let last: u64 = get(p, "SmartUpdated").unwrap_or(0);
        if ask == Ask::IfOld && now.saturating_sub(last) < STALE {
            continue;
        }
        let options: &[&str] = match ask {
            Ask::IfOld if iface == ATA => &[QUIET, "nowakeup"],
            _ => &[QUIET],
        };
        match call(conn, path.as_str(), iface, "SmartUpdate", options).await {
            Ok(_) => any = true,
            Err(e) => tracing::debug!("reading the health of {}: {e}", path.as_str()),
        }
    }
    any
}

/// Every drive except empty readers and disc drives, the one holding `/` first. An error means
/// UDisks2 can't be reached.
pub async fn read(conn: &zbus::Connection, ask: Ask) -> zbus::Result<Vec<Drive>> {
    let mut all = objects(conn).await?;
    if ask != Ask::No && update(conn, &all, ask).await {
        all = objects(conn).await?;
    }
    let mut holds = mounts(&all);
    let mut out = Vec::new();
    for (path, o) in &all {
        let Some(d) = props(o, DRIVE) else { continue };
        let size: u64 = get(d, "Size").unwrap_or(0);
        if size == 0 || get(d, "Optical") == Some(true) {
            continue;
        }
        let nv = props(o, NVME);
        let smart = match (nv, props(o, ATA)) {
            (Some(p), _) => {
                let attrs =
                    match call(conn, path.as_str(), NVME, "SmartGetAttributes", &[QUIET]).await {
                        Ok(m) => m.body().deserialize::<Props>().unwrap_or_default(),
                        Err(e) => {
                            tracing::debug!("reading the wear of {}: {e}", path.as_str());
                            Props::new()
                        }
                    };
                nvme(p, &attrs)
            }
            (_, Some(p)) => ata(p),
            _ => Err(NoSmart::Unsupported),
        };
        let text = |k: &str| clean(&get::<String>(d, k).unwrap_or_default());
        let name = [format!("{} {}", text("Vendor"), text("Model")), text("Id")]
            .into_iter()
            .map(|s| s.trim().to_string())
            .find(|s| !s.is_empty())
            .unwrap_or_else(|| "Unnamed drive".into());
        // Two drives of one model that give neither are still two: UDisks2 names each apart.
        let id = match (text("Id"), text("Serial")) {
            (id, _) if !id.is_empty() => id,
            (_, serial) if !serial.is_empty() => format!("{name} {serial}"),
            _ => format!("{name} {}", path.as_str()),
        };
        out.push(Drive {
            id,
            name,
            kind: kind(d, nv.is_some(), props(o, ATA).is_some()),
            size,
            holds: holds.remove(path.as_str()).unwrap_or_default(),
            smart,
        });
    }
    let system = |d: &Drive| d.holds.first().is_some_and(|p| p == "/");
    out.sort_by(|a, b| (!system(a), &a.name, &a.id).cmp(&(!system(b), &b.name, &b.id)));
    Ok(out)
}
