//! Sleep modes: whether this computer can hibernate, sleep then hibernate, or sleep with the
//! session also saved to disk (logind's `CanHibernate` and friends), and turning hibernation on
//! through Bindle (`bindle bindo hibernate on --yes`), which makes a swap file as big as memory
//! and asks for the password through uQ's polkit agent. Nothing here touches the system itself.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde_json::{Value, json};
use tokio::process::Command;

use super::super::proxies::{Login1Proxy, fresh};
use super::super::sysbus::{self, SystemBus};

/// The arguments that turn hibernation on: Bindle's recipe, already confirmed on the page.
pub const TURN_ON: [&str; 4] = ["bindo", "hibernate", "on", "--yes"];

/// The longest a turn-on may take (writing a swap file as big as memory on a slow disk).
const TURN_ON_LIMIT: std::time::Duration = std::time::Duration::from_secs(600);

/// logind's answer for each sleep mode: `yes`, `no`, `na` (not set up), `challenge` (asks for a
/// password), or `unknown` when logind doesn't answer.
pub async fn can(system: &SystemBus) -> Value {
    let read = async {
        let conn = system.conn().await?;
        let l: Login1Proxy = fresh(&conn).await?;
        zbus::Result::Ok(json!({
            "hibernate": l.can_hibernate().await?,
            "suspend_then_hibernate": l.can_suspend_then_hibernate().await?,
            "hybrid_sleep": l.can_hybrid_sleep().await?,
        }))
    };
    sysbus::within(read).await.unwrap_or_else(|_| {
        json!({
            "hibernate": "unknown",
            "suspend_then_hibernate": "unknown",
            "hybrid_sleep": "unknown",
        })
    })
}

/// The `kB` number on `key`'s line of a `/proc/meminfo`-style text.
fn kib(text: &str, key: &str) -> Option<u64> {
    text.lines()
        .find_map(|l| l.strip_prefix(key)?.strip_prefix(':'))
        .and_then(|rest| rest.split_whitespace().next()?.parse().ok())
}

/// Memory and swap in MiB, from `proc/meminfo` under `root` (0 when unreadable).
pub fn sizes(root: &Path) -> (u64, u64) {
    let text = std::fs::read_to_string(root.join("proc/meminfo")).unwrap_or_default();
    let mem = kib(&text, "MemTotal").unwrap_or(0) / 1024;
    let swap = kib(&text, "SwapTotal").unwrap_or(0) / 1024;
    (mem, swap)
}

/// The page's `sleep` section.
pub async fn snapshot(system: &SystemBus, root: &Path, bindle: Option<&Path>) -> Value {
    let (mem, swap) = sizes(root);
    json!({
        "can": can(system).await,
        "memory_mib": mem,
        "swap_mib": swap,
        "bindle": bindle.is_some(),
    })
}

/// Run Bindle's hibernate recipe and say what happened: `Ok` with its last line, or `Err` with
/// the reason in its words.
pub async fn turn_on(bindle: Option<PathBuf>) -> Result<String, String> {
    let Some(bindle) = bindle else {
        return Err(
            "Bindle isn't installed, and it does the work of turning hibernation on.".into(),
        );
    };
    let run = Command::new(&bindle)
        .args(TURN_ON)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output();
    let out = match tokio::time::timeout(TURN_ON_LIMIT, run).await {
        Ok(Ok(o)) => o,
        Ok(Err(e)) => return Err(format!("couldn't start Bindle: {e}")),
        Err(_) => return Err("Bindle took too long; nothing more was done.".into()),
    };
    let last = |b: &[u8]| {
        String::from_utf8_lossy(b)
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .map(|l| l.trim().trim_start_matches("Error: ").to_string())
    };
    if out.status.success() {
        Ok(last(&out.stdout).unwrap_or_else(|| "Hibernation is on.".into()))
    } else {
        Err(last(&out.stderr)
            .or_else(|| last(&out.stdout))
            .unwrap_or_else(|| "Bindle couldn't turn hibernation on".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_meminfo() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("proc")).unwrap();
        std::fs::write(
            d.path().join("proc/meminfo"),
            "MemTotal:       16303472 kB\nMemFree: 1 kB\nSwapTotal:       8388604 kB\n",
        )
        .unwrap();
        assert_eq!(sizes(d.path()), (15921, 8191));
        let empty = tempfile::tempdir().unwrap();
        assert_eq!(sizes(empty.path()), (0, 0));
    }

    fn script(dir: &Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join("bindle");
        std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[tokio::test]
    async fn turn_on_passes_the_recipe_and_reports() {
        let d = tempfile::tempdir().unwrap();
        let args = d.path().join("args");
        let ok = script(
            d.path(),
            &format!(
                "echo \"$@\" > '{}'\necho 'Hibernation is on: systemctl hibernate.'",
                args.display()
            ),
        );
        let said = turn_on(Some(ok)).await.unwrap();
        assert_eq!(said, "Hibernation is on: systemctl hibernate.");
        let got = std::fs::read_to_string(&args).unwrap();
        assert_eq!(got.trim(), TURN_ON.join(" "));

        let d2 = tempfile::tempdir().unwrap();
        let bad = script(d2.path(), "echo 'Refused: it needs UEFI.' >&2\nexit 1");
        assert_eq!(
            turn_on(Some(bad)).await.unwrap_err(),
            "Refused: it needs UEFI."
        );
        assert!(
            turn_on(None)
                .await
                .unwrap_err()
                .contains("Bindle isn't installed")
        );
    }
}
