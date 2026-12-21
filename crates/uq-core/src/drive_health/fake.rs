//! A fake UDisks2 on a private bus, for the tests of everything that reads drive health.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use zbus::fdo;
use zbus::wire::{ObjectPath, OwnedObjectPath, OwnedVariant as OwnedValue, Variant as Value};

use super::udisks::NAME;

/// What the fake drives report; change it to have them wear out.
#[derive(Debug, Clone)]
pub struct Disks {
    /// The hard disk's bad sectors, and its own verdict.
    pub bad: i64,
    pub failing: bool,
    /// The NVMe drive's wear, lost reads and warnings.
    pub used: u8,
    pub media_errors: u64,
    pub critical: Vec<String>,
    /// When both last read their health.
    pub updated: u64,
    /// The options of every `SmartUpdate` call, sorted.
    pub updates: Vec<Vec<String>>,
    /// The hard disk sleeps: `SmartUpdate` with `nowakeup` is refused.
    pub asleep: bool,
}

impl Default for Disks {
    fn default() -> Self {
        Disks {
            bad: 0,
            failing: false,
            used: 7,
            media_errors: 0,
            critical: Vec::new(),
            updated: 4_000_000_000,
            updates: Vec::new(),
            asleep: false,
        }
    }
}

type Shared = Arc<Mutex<Disks>>;
type Options = HashMap<String, OwnedValue>;

fn note(s: &Shared, o: &Options) {
    let mut keys: Vec<String> = o.keys().cloned().collect();
    keys.sort();
    s.lock().unwrap().updates.push(keys);
}

struct Drive {
    vendor: &'static str,
    model: &'static str,
    id: &'static str,
    size: u64,
    rotation: i32,
    optical: bool,
}

#[zbus::interface(name = "org.freedesktop.UDisks2.Drive")]
impl Drive {
    #[zbus(property)]
    fn vendor(&self) -> &str {
        self.vendor
    }
    #[zbus(property)]
    fn model(&self) -> &str {
        self.model
    }
    #[zbus(property)]
    fn serial(&self) -> &str {
        "S1"
    }
    #[zbus(property)]
    fn id(&self) -> &str {
        self.id
    }
    #[zbus(property)]
    fn size(&self) -> u64 {
        self.size
    }
    #[zbus(property)]
    fn rotation_rate(&self) -> i32 {
        self.rotation
    }
    #[zbus(property)]
    fn optical(&self) -> bool {
        self.optical
    }
}

struct Ata(Shared);

#[zbus::interface(name = "org.freedesktop.UDisks2.Drive.Ata")]
impl Ata {
    #[zbus(property)]
    fn smart_supported(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn smart_enabled(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn smart_updated(&self) -> u64 {
        self.0.lock().unwrap().updated
    }
    #[zbus(property)]
    fn smart_failing(&self) -> bool {
        self.0.lock().unwrap().failing
    }
    #[zbus(property)]
    fn smart_power_on_seconds(&self) -> u64 {
        12_345 * 3600
    }
    #[zbus(property)]
    fn smart_temperature(&self) -> f64 {
        307.15
    }
    #[zbus(property)]
    fn smart_num_attributes_failing(&self) -> i32 {
        0
    }
    #[zbus(property)]
    fn smart_num_bad_sectors(&self) -> i64 {
        self.0.lock().unwrap().bad
    }
    #[zbus(property)]
    fn smart_selftest_status(&self) -> &str {
        "success"
    }
    fn smart_update(&self, options: Options) -> fdo::Result<()> {
        note(&self.0, &options);
        let mut s = self.0.lock().unwrap();
        if s.asleep && options.contains_key("nowakeup") {
            return Err(fdo::Error::Failed("the disk is asleep".into()));
        }
        s.updated = 4_000_000_000;
        Ok(())
    }
}

struct Nvme(Shared);

#[zbus::interface(name = "org.freedesktop.UDisks2.NVMe.Controller")]
impl Nvme {
    #[zbus(property)]
    fn smart_updated(&self) -> u64 {
        self.0.lock().unwrap().updated
    }
    #[zbus(property)]
    fn smart_critical_warning(&self) -> Vec<String> {
        self.0.lock().unwrap().critical.clone()
    }
    #[zbus(property)]
    fn smart_power_on_hours(&self) -> u64 {
        8_760
    }
    #[zbus(property)]
    fn smart_temperature(&self) -> u16 {
        314
    }
    #[zbus(property)]
    fn smart_selftest_status(&self) -> &str {
        "success"
    }
    fn smart_update(&self, options: Options) {
        note(&self.0, &options);
        self.0.lock().unwrap().updated = 4_000_000_000;
    }
    fn smart_get_attributes(&self, _options: Options) -> Options {
        let s = self.0.lock().unwrap();
        let v = |v: Value<'static>| OwnedValue::try_from(v).unwrap();
        HashMap::from([
            ("percent_used".to_string(), v(Value::from(s.used))),
            ("media_errors".to_string(), v(Value::from(s.media_errors))),
        ])
    }
}

struct Block {
    drive: &'static str,
    backing: &'static str,
}

fn path(p: &'static str) -> OwnedObjectPath {
    ObjectPath::try_from(p).unwrap().into()
}

#[zbus::interface(name = "org.freedesktop.UDisks2.Block")]
impl Block {
    #[zbus(property)]
    fn drive(&self) -> OwnedObjectPath {
        path(self.drive)
    }
    #[zbus(property)]
    fn crypto_backing_device(&self) -> OwnedObjectPath {
        path(self.backing)
    }
}

struct Filesystem(&'static [&'static str]);

#[zbus::interface(name = "org.freedesktop.UDisks2.Filesystem")]
impl Filesystem {
    #[zbus(property)]
    fn mount_points(&self) -> Vec<Vec<u8>> {
        let nul = |p: &&str| [p.as_bytes(), b"\0"].concat();
        self.0.iter().map(nul).collect()
    }
}

const SSD: &str = "/org/freedesktop/UDisks2/drives/ssd";
const HDD: &str = "/org/freedesktop/UDisks2/drives/hdd";
const STICK: &str = "/org/freedesktop/UDisks2/drives/stick";
const DVD: &str = "/org/freedesktop/UDisks2/drives/dvd";

/// An NVMe drive with an encrypted `/` and `/home`, a hard disk at `/mnt/storage`, a USB stick and
/// a DVD drive, served on `conn` for as long as it lives.
pub async fn serve(conn: &zbus::Connection) -> Arc<Mutex<Disks>> {
    let state = Shared::default();
    let os = conn.object_server();
    let drive = |vendor, model, id, size, rotation| Drive {
        vendor,
        model,
        id,
        size,
        rotation,
        optical: false,
    };
    let ssd = drive("", "SAMSUNG  MZVLB256", "SAMSUNG-1", 256_060_514_304, 0);
    let hdd = drive(
        "",
        "ST1000LM048-2E7172",
        "ST1000-1",
        1_000_204_886_016,
        5400,
    );
    let stick = drive("SanDisk", "Cruzer", "SanDisk-1", 16_000_000_000, 0);
    let mut dvd = drive("", "DVDRAM", "DVD-1", 4_700_000_000, 0);
    dvd.optical = true;
    for (p, d) in [(SSD, ssd), (HDD, hdd), (STICK, stick), (DVD, dvd)] {
        os.at(p, d).await.unwrap();
    }
    os.at(SSD, Nvme(state.clone())).await.unwrap();
    os.at(HDD, Ata(state.clone())).await.unwrap();
    let blocks: [(&str, &str, &str, &'static [&'static str]); 3] = [
        ("nvme0n1p2", SSD, "/", &[]),
        (
            "dm_2d0",
            "/",
            "/org/freedesktop/UDisks2/block_devices/nvme0n1p2",
            &["/home", "/"],
        ),
        ("sda1", HDD, "/", &["/mnt/storage"]),
    ];
    for (name, drive, backing, points) in blocks {
        let p = format!("/org/freedesktop/UDisks2/block_devices/{name}");
        os.at(p.as_str(), Block { drive, backing }).await.unwrap();
        os.at(p.as_str(), Filesystem(points)).await.unwrap();
    }
    os.at("/org/freedesktop/UDisks2", fdo::ObjectManager)
        .await
        .unwrap();
    conn.request_name(NAME).await.unwrap();
    state
}
