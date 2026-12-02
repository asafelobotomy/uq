//! `uqctl brightness [up|down|N%]`: the screen backlight, in place of brightnessctl. Reads
//! `/sys/class/backlight` (readable by everyone) and writes through logind's
//! `Session.SetBrightness`, which lets the person at the active session change it with no root,
//! setuid or udev rule. Prints one line in brightnessctl's `-m` shape
//! (`device,backlight,current,percent%,max`), which the shell's brightness keys and slider read.
//! Exit 1 with no output when there is no backlight (a desktop with external screens only).
//!
//! Local files and logind only: no uqd.

use std::path::Path;
use std::process::ExitCode;
use uq_core::backlight::{self, Device};

const SYSFS: &str = "/sys/class/backlight";
const SESSION: &str = "org.freedesktop.login1.Session";
const DEST: &str = "org.freedesktop.login1";

fn read_u64(p: &Path) -> Option<u64> {
    std::fs::read_to_string(p).ok()?.trim().parse().ok()
}

/// Every backlight under `root` (`/sys/class/backlight` outside tests).
pub fn devices(root: &Path) -> Vec<Device> {
    let Ok(rd) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    rd.flatten()
        .filter_map(|e| {
            let dir = e.path();
            Some(Device {
                name: e.file_name().to_str()?.to_string(),
                kind: std::fs::read_to_string(dir.join("type"))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default(),
                current: read_u64(&dir.join("brightness"))?,
                max: read_u64(&dir.join("max_brightness"))?,
            })
        })
        .collect()
}

/// Ask logind to set `name` to `value` in our session. The shell runs in a user service, outside
/// any session scope, so the session is found the way the bridge finds it.
async fn set(name: &str, value: u64) -> Result<(), String> {
    let conn = zbus::Connection::system()
        .await
        .map_err(|e| format!("can't reach the system bus: {e}"))?;
    let session = crate::bridge::logind::find_session(
        &conn,
        crate::bridge::logind::own_uid(),
        std::env::var("XDG_SESSION_ID").ok(),
    )
    .await
    .ok_or("no login session to change the brightness in")?;
    let value = u32::try_from(value).unwrap_or(u32::MAX);
    conn.call_method(
        Some(DEST),
        session.as_str(),
        Some(SESSION),
        "SetBrightness",
        &("backlight", name, value),
    )
    .await
    .map(|_| ())
    .map_err(|e| format!("the brightness wasn't changed: {e}"))
}

pub async fn main(change: Option<String>) -> ExitCode {
    run(Path::new(SYSFS), change).await
}

async fn run(root: &Path, change: Option<String>) -> ExitCode {
    let all = devices(root);
    let Some(dev) = backlight::pick(&all) else {
        eprintln!("uqctl brightness: this computer has no screen backlight to change");
        return ExitCode::FAILURE;
    };
    let Some(arg) = change else {
        println!("{}", backlight::line(&dev.name, dev.current, dev.max));
        return ExitCode::SUCCESS;
    };
    let Some(change) = backlight::parse_change(&arg) else {
        eprintln!("uqctl brightness: use up, down or a percent such as 40%");
        return ExitCode::from(2);
    };
    let Some(value) = backlight::target(dev.current, dev.max, change) else {
        return ExitCode::from(2);
    };
    if value != dev.current
        && let Err(e) = set(&dev.name, value).await
    {
        eprintln!("uqctl brightness: {e}");
        return ExitCode::FAILURE;
    }
    // Print what was asked for: sysfs may lag the write by a frame.
    println!("{}", backlight::line(&dev.name, value, dev.max));
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(root: &Path, name: &str, kind: &str, cur: u64, max: u64) {
        let d = root.join(name);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("type"), format!("{kind}\n")).unwrap();
        std::fs::write(d.join("brightness"), format!("{cur}\n")).unwrap();
        std::fs::write(d.join("max_brightness"), format!("{max}\n")).unwrap();
    }

    #[test]
    fn reads_sysfs_and_skips_broken_entries() {
        let t = tempfile::tempdir().unwrap();
        add(t.path(), "intel_backlight", "raw", 16, 256);
        std::fs::create_dir_all(t.path().join("broken")).unwrap();
        let ds = devices(t.path());
        assert_eq!(ds.len(), 1);
        assert_eq!(ds[0].kind, "raw");
        assert_eq!(
            backlight::line(&ds[0].name, ds[0].current, ds[0].max),
            "intel_backlight,backlight,16,50%,256"
        );
        assert!(devices(&t.path().join("missing")).is_empty());
    }

    #[tokio::test]
    async fn no_backlight_and_bad_arguments() {
        let t = tempfile::tempdir().unwrap();
        assert_eq!(run(t.path(), None).await, ExitCode::FAILURE);
        add(t.path(), "acpi_video0", "firmware", 16, 256);
        assert_eq!(run(t.path(), None).await, ExitCode::SUCCESS);
        assert_eq!(run(t.path(), Some("loud".into())).await, ExitCode::from(2));
        // Already there: nothing to ask logind for.
        assert_eq!(run(t.path(), Some("50%".into())).await, ExitCode::SUCCESS);
    }
}
