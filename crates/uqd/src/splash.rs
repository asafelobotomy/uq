//! Keep uQ's boot splash in step with the desktop: after a commit, the theme and the uQ
//! wallpaper style it shows (`uq_core::boot_splash`) go to `/etc/uq/boot-splash.conf` through
//! `uqctl greeter sync-splash` (uq-settings-helper, no password for an active local
//! administrator). Root's `uq-boot-splash` then draws the splash and rebuilds the initramfs.

use std::path::Path;

use uq_core::boot_splash;
use uq_core::settings::Wallpaper;

/// uQ's Plymouth theme, shipped with uQ; Plymouth itself is what Bindle's boot splash installs.
const THEME: &str = "/usr/share/plymouth/themes/uq/uq.plymouth";
const PLYMOUTHD: &str = "/usr/bin/plymouthd";

/// Best effort and in the background. Does nothing without Plymouth, or when the file already
/// says the same, so most commits cost one small read.
pub(crate) fn sync(theme_id: &str, variant: &str, wallpaper: &Wallpaper) {
    if !Path::new(PLYMOUTHD).is_file() || !Path::new(THEME).is_file() {
        return;
    }
    let style = boot_splash::style_of(wallpaper);
    let want = boot_splash::conf(theme_id, variant, style);
    if std::fs::read_to_string(boot_splash::CONF).is_ok_and(|have| have == want) {
        return;
    }
    let Ok(rt) = tokio::runtime::Handle::try_current() else {
        return;
    };
    // `conf` swapped a user theme for Graphite; send what it wrote.
    let field = |k: &str| {
        want.lines()
            .find_map(|l| l.strip_prefix(k))
            .unwrap_or_default()
            .to_owned()
    };
    let args = [
        "greeter".to_owned(),
        "sync-splash".to_owned(),
        "--theme".to_owned(),
        field("theme="),
        "--variant".to_owned(),
        field("variant="),
        "--style".to_owned(),
        field("style="),
    ];
    rt.spawn(async move {
        let _ = tokio::process::Command::new("uqctl")
            .args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(false)
            .status()
            .await;
    });
}
