//! Desktop-wide settings outside Hyprland: GTK colour scheme, icons, cursor, fonts.

use std::path::PathBuf;
use uq_core::theme::{Theme, Variant};

pub trait SystemSettings: Send + Sync {
    fn apply(&self, theme: &Theme) -> std::io::Result<()>;
    /// One key's current value (`gsettings get`), as plain text: `'Inter 11'` reads `Inter 11`
    /// and `uint32 24` reads `24`. `None` when gsettings is missing or fails.
    fn read(&self, schema: &str, key: &str) -> Option<String>;
    /// Set one key (`gsettings set`).
    fn set(&self, schema: &str, key: &str, value: &str) -> std::io::Result<()>;
    /// Restart uQ's shell (`uq-shell.service`) if it is running, so it starts again with the
    /// icon theme in the `shell.env` just written: Quickshell reads it only at start.
    fn restart_shell(&self) -> std::io::Result<()>;
    /// Start or stop the microphone's noise filter (`uq-clear-voice.service`).
    fn clear_voice(&self, on: bool) -> std::io::Result<()>;
    /// Tell running KDE/Qt apps that kdeglobals changed, as Plasma does: rewriting the file
    /// alone leaves every open window (Dolphin, Kate, Okular...) in the old colours, style and
    /// icons until it is restarted.
    fn notify_kde_apps(&self) -> std::io::Result<()>;
}

/// The D-Bus signals Plasma sends after it rewrites kdeglobals, as (object path, signal,
/// arguments) for `gdbus emit`: KGlobalSettings' palette (0), font (1) and style (2) changes,
/// which the `kde` platform theme (plasma-integration) reloads from kdeglobals, and
/// KIconLoader's icon theme change.
pub const KDE_CHANGE_SIGNALS: [(&str, &str, &[&str]); 4] = [
    (
        "/KGlobalSettings",
        "org.kde.KGlobalSettings.notifyChange",
        &["0", "0"],
    ),
    (
        "/KGlobalSettings",
        "org.kde.KGlobalSettings.notifyChange",
        &["1", "0"],
    ),
    (
        "/KGlobalSettings",
        "org.kde.KGlobalSettings.notifyChange",
        &["2", "0"],
    ),
    ("/KIconLoader", "org.kde.KIconLoader.iconChanged", &["0"]),
];

/// `gsettings get` output as plain text: no type prefix, no quotes around a string.
fn gvariant_text(out: &str) -> String {
    let s = out.trim();
    let s = ["uint32 ", "int32 ", "uint64 ", "int64 ", "double "]
        .iter()
        .find_map(|p| s.strip_prefix(p))
        .unwrap_or(s);
    s.strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .unwrap_or(s)
        .to_string()
}

const IFACE: &str = "org.gnome.desktop.interface";

/// `[schema, key, value]` for every gsettings key a theme sets.
pub fn gsettings_commands(t: &Theme) -> Vec<[String; 3]> {
    let scheme = match t.variant {
        Variant::Dark => "prefer-dark",
        Variant::Light => "prefer-light",
    };
    [
        ("color-scheme", scheme.to_string()),
        ("icon-theme", t.icons.theme.clone()),
        ("cursor-theme", t.icons.cursor_theme.clone()),
        ("cursor-size", t.icons.cursor_size.to_string()),
        ("font-name", format!("{} {}", t.fonts.ui, t.fonts.size)),
        (
            "monospace-font-name",
            format!("{} {}", t.fonts.mono, t.fonts.size),
        ),
    ]
    .into_iter()
    .map(|(k, v)| [IFACE.to_string(), k.to_string(), v])
    .collect()
}

/// The GTK 3 theme that follows the colour scheme: adw-gtk3 is built on libadwaita's named
/// colours (which `gtk-3.0/gtk.css` redefines), so it turns uQ's colours into every GTK 3 widget.
/// Stock Adwaita for GTK 3 ignores `color-scheme` and stays light. `None` when it isn't installed.
pub fn gtk_theme(variant: Variant, installed: impl Fn(&str) -> bool) -> Option<&'static str> {
    let name = match variant {
        Variant::Dark => "adw-gtk3-dark",
        Variant::Light => "adw-gtk3",
    };
    installed(name).then_some(name)
}

/// Whether a GTK theme directory is installed in the usual places.
fn gtk_theme_installed(name: &str) -> bool {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let data =
        std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    let mut dirs: Vec<std::path::PathBuf> = data
        .split(':')
        .map(|d| std::path::Path::new(d).join("themes"))
        .collect();
    if let Some(h) = home {
        dirs.push(h.join(".local/share/themes"));
        dirs.push(h.join(".themes"));
    }
    dirs.iter().any(|d| d.join(name).join("gtk-3.0").is_dir())
}

#[derive(Debug, Clone)]
pub struct GSettings {
    binary: PathBuf,
    gtk_theme_installed: fn(&str) -> bool,
}

impl Default for GSettings {
    fn default() -> Self {
        GSettings::with_binary("gsettings")
    }
}

impl GSettings {
    pub fn with_binary(binary: impl Into<PathBuf>) -> Self {
        GSettings {
            binary: binary.into(),
            gtk_theme_installed,
        }
    }
}

impl SystemSettings for GSettings {
    fn apply(&self, theme: &Theme) -> std::io::Result<()> {
        let mut commands = gsettings_commands(theme);
        if let Some(name) = gtk_theme(theme.variant, self.gtk_theme_installed) {
            commands.push([IFACE.to_string(), "gtk-theme".to_string(), name.to_string()]);
        }
        for [schema, key, value] in commands {
            let status = std::process::Command::new(&self.binary)
                .args(["set", &schema, &key, &value])
                .status()?;
            if !status.success() {
                return Err(std::io::Error::other(format!(
                    "gsettings set {schema} {key} failed: {status}"
                )));
            }
        }
        Ok(())
    }

    fn set(&self, schema: &str, key: &str, value: &str) -> std::io::Result<()> {
        let status = std::process::Command::new(&self.binary)
            .args(["set", schema, key, value])
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(std::io::Error::other(format!(
                "gsettings set {schema} {key} failed: {status}"
            )))
        }
    }

    fn read(&self, schema: &str, key: &str) -> Option<String> {
        let out = std::process::Command::new(&self.binary)
            .args(["get", schema, key])
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| gvariant_text(&String::from_utf8_lossy(&out.stdout)))
    }

    fn notify_kde_apps(&self) -> std::io::Result<()> {
        // gdbus comes with glib2, like gsettings. The numbers are GVariant text (int32).
        for (path, signal, args) in KDE_CHANGE_SIGNALS {
            let status = std::process::Command::new("gdbus")
                .args([
                    "emit",
                    "--session",
                    "--object-path",
                    path,
                    "--signal",
                    signal,
                ])
                .args(args)
                .stdout(std::process::Stdio::null())
                .status()?;
            if !status.success() {
                return Err(std::io::Error::other(format!(
                    "gdbus emit {signal} failed: {status}"
                )));
            }
        }
        Ok(())
    }

    fn restart_shell(&self) -> std::io::Result<()> {
        // try-restart: a stopped shell (a dev session, or one the user stopped) stays stopped.
        // --no-block: uqd must not wait on a unit that may be waiting on uqd's bus.
        let status = std::process::Command::new("systemctl")
            .args(["--user", "--no-block", "try-restart", "uq-shell.service"])
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(std::io::Error::other(format!(
                "systemctl --user try-restart uq-shell.service failed: {status}"
            )))
        }
    }

    fn clear_voice(&self, on: bool) -> std::io::Result<()> {
        let verb = if on { "start" } else { "stop" };
        let status = std::process::Command::new("systemctl")
            .args(["--user", "--no-block", verb, "uq-clear-voice.service"])
            .stderr(std::process::Stdio::null())
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(std::io::Error::other(format!(
                "systemctl --user {verb} uq-clear-voice.service failed: {status}"
            )))
        }
    }
}

/// Records the themes it was asked to apply.
#[cfg(any(test, feature = "fake"))]
#[derive(Debug, Default)]
pub struct FakeSystem {
    pub applied: std::sync::Mutex<Vec<String>>,
    /// Makes `apply` fail, as a missing or broken gsettings would.
    pub fail: std::sync::atomic::AtomicBool,
    /// How many times `restart_shell` was called.
    pub shell_restarts: std::sync::atomic::AtomicUsize,
    /// How many times `notify_kde_apps` was called.
    pub kde_notifies: std::sync::atomic::AtomicUsize,
    /// What `clear_voice` was asked, in order.
    pub clear_voice: std::sync::Mutex<Vec<bool>>,
    /// What `read` answers per `(schema, key)`.
    pub values: std::sync::Mutex<std::collections::HashMap<(String, String), String>>,
}

#[cfg(any(test, feature = "fake"))]
impl FakeSystem {
    pub fn set_value(&self, schema: &str, key: &str, value: &str) {
        self.values
            .lock()
            .unwrap()
            .insert((schema.to_string(), key.to_string()), value.to_string());
    }
}

#[cfg(any(test, feature = "fake"))]
impl SystemSettings for FakeSystem {
    fn apply(&self, theme: &Theme) -> std::io::Result<()> {
        if self.fail.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(std::io::Error::other("gsettings failed"));
        }
        self.applied
            .lock()
            .unwrap()
            .push(format!("{} {}", theme.id, theme.variant));
        Ok(())
    }
    fn read(&self, schema: &str, key: &str) -> Option<String> {
        self.values
            .lock()
            .unwrap()
            .get(&(schema.to_string(), key.to_string()))
            .cloned()
    }
    fn set(&self, schema: &str, key: &str, value: &str) -> std::io::Result<()> {
        self.set_value(schema, key, value);
        Ok(())
    }
    fn notify_kde_apps(&self) -> std::io::Result<()> {
        self.kde_notifies
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
    fn clear_voice(&self, on: bool) -> std::io::Result<()> {
        self.clear_voice.lock().unwrap().push(on);
        Ok(())
    }
    fn restart_shell(&self) -> std::io::Result<()> {
        self.shell_restarts
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use uq_core::theme::{ThemeRegistry, Variant};

    fn theme(id: &str, v: Variant) -> Theme {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes");
        ThemeRegistry::load_dir(&dir)
            .unwrap()
            .get(id, v)
            .unwrap()
            .clone()
    }

    #[test]
    fn gtk_theme_follows_the_variant_when_installed() {
        assert_eq!(
            gtk_theme(Variant::Dark, |n| n == "adw-gtk3-dark"),
            Some("adw-gtk3-dark")
        );
        assert_eq!(
            gtk_theme(Variant::Light, |n| n == "adw-gtk3"),
            Some("adw-gtk3")
        );
        assert_eq!(
            gtk_theme(Variant::Dark, |_| false),
            None,
            "left alone without adw-gtk3"
        );
    }

    #[test]
    fn gsettings_commands_for_dark_theme() {
        let cmds = gsettings_commands(&theme("gruvbox", Variant::Dark));
        let get = |key: &str| cmds.iter().find(|c| c[1] == key).map(|c| c[2].clone());
        assert!(cmds.iter().all(|c| c[0] == "org.gnome.desktop.interface"));
        assert_eq!(get("color-scheme").as_deref(), Some("prefer-dark"));
        assert_eq!(get("icon-theme").as_deref(), Some("uQ-Ring"));
        assert_eq!(
            get("cursor-theme").as_deref(),
            Some("Bibata-Modern-Classic")
        );
        assert_eq!(get("cursor-size").as_deref(), Some("24"));
        assert_eq!(get("font-name").as_deref(), Some("Inter 11"));
        assert_eq!(
            get("monospace-font-name").as_deref(),
            Some("JetBrains Mono 11")
        );
    }

    #[test]
    fn gsettings_light_prefers_light() {
        let cmds = gsettings_commands(&theme("graphite", Variant::Light));
        assert!(
            cmds.iter()
                .any(|c| c[1] == "color-scheme" && c[2] == "prefer-light")
        );
    }

    #[test]
    fn gsettings_apply_runs_binary_per_key() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log");
        let bin = dir.path().join("gsettings");
        crate::test_util::write_script(
            &bin,
            &format!("#!/bin/sh\necho \"$@\" >> {}\n", log.display()),
        );
        let t = theme("dracula", Variant::Dark);
        let without = GSettings {
            gtk_theme_installed: |_| false,
            ..GSettings::with_binary(&bin)
        };
        crate::test_util::retry_busy(|| without.apply(&t)).unwrap();
        let lines = std::fs::read_to_string(&log).unwrap();
        assert_eq!(lines.lines().count(), 6, "{lines}");
        assert!(
            lines
                .lines()
                .any(|l| l == "set org.gnome.desktop.interface color-scheme prefer-dark"),
            "{lines}"
        );
        assert!(!lines.contains("gtk-theme"), "{lines}");

        std::fs::remove_file(&log).unwrap();
        let with = GSettings {
            gtk_theme_installed: |n| n == "adw-gtk3-dark",
            ..GSettings::with_binary(&bin)
        };
        crate::test_util::retry_busy(|| with.apply(&t)).unwrap();
        let lines = std::fs::read_to_string(&log).unwrap();
        assert_eq!(lines.lines().count(), 7, "{lines}");
        assert!(
            lines
                .lines()
                .any(|l| l == "set org.gnome.desktop.interface gtk-theme adw-gtk3-dark"),
            "{lines}"
        );
    }

    #[test]
    fn gsettings_read_strips_type_and_quotes() {
        assert_eq!(gvariant_text("'Inter 11'\n"), "Inter 11");
        assert_eq!(gvariant_text("uint32 24\n"), "24");
        assert_eq!(gvariant_text("24"), "24");
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("gsettings");
        crate::test_util::write_script(
            &bin,
            "#!/bin/sh\n[ \"$1 $2 $3\" = \"get org.gnome.desktop.interface cursor-theme\" ] || exit 1\necho \"'Breeze'\"\n",
        );
        let g = GSettings::with_binary(&bin);
        // `read` maps every failure to None, so retry a fresh script's ETXTBSY by hand.
        let got = (0..250).find_map(|_| {
            let v = g.read("org.gnome.desktop.interface", "cursor-theme");
            if v.is_none() {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            v
        });
        assert_eq!(got.as_deref(), Some("Breeze"));
        assert_eq!(
            GSettings::with_binary("/nonexistent/gsettings").read("a", "b"),
            None
        );
    }

    #[test]
    fn gsettings_failure_is_an_error() {
        let res = GSettings::with_binary("/nonexistent/gsettings")
            .apply(&theme("dracula", Variant::Dark));
        assert!(res.is_err());
    }
}
