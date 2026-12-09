//! The terminals uQ falls back to when none is chosen on Settings › Default apps, in the order
//! they are tried: kyko (uQ's own) first, then common terminals. The first one installed is the
//! one used: by the terminal shortcut (`keybinds::defaults::TERMINAL`, `config/hypr/base.lua`),
//! by launches that need a terminal, by the desktop menu's Open entries and in `kdeglobals` and
//! `xdg-terminals.list`. Each one takes `-e <command> [args…]`, which is how a fallback launch
//! runs a command in it.

use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;

/// A terminal by its program name and its desktop id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Terminal {
    pub bin: &'static str,
    pub desktop_id: &'static str,
}

const fn t(bin: &'static str, desktop_id: &'static str) -> Terminal {
    Terminal { bin, desktop_id }
}

pub const FALLBACKS: [Terminal; 7] = [
    t("kyko", "org.kyko.Kyko.desktop"),
    t("kitty", "kitty.desktop"),
    t("foot", "foot.desktop"),
    t("alacritty", "Alacritty.desktop"),
    t("ghostty", "com.mitchellh.ghostty.desktop"),
    t("konsole", "org.kde.konsole.desktop"),
    t("xterm", "xterm.desktop"),
];

/// The first of [`FALLBACKS`] that `installed` accepts.
pub fn first(installed: impl Fn(&Terminal) -> bool) -> Option<Terminal> {
    FALLBACKS.into_iter().find(installed)
}

/// Whether `bin` is an executable file in a folder of `$PATH`.
pub fn on_path(bin: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|paths| in_search_path(&paths, bin))
}

/// Whether `bin` is an executable file in one of the `:`-separated folders of `paths`.
fn in_search_path(paths: &OsStr, bin: &str) -> bool {
    std::env::split_paths(paths).any(|d| {
        std::fs::metadata(d.join(bin))
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

/// The first of [`FALLBACKS`] whose program is on `$PATH`.
pub fn first_on_path() -> Option<Terminal> {
    first(|t| on_path(t.bin))
}

/// The shell loop the terminal shortcut falls back to: it runs the first of [`FALLBACKS`] that
/// is installed.
pub fn shell_fallback() -> String {
    let bins: Vec<&str> = FALLBACKS.iter().map(|t| t.bin).collect();
    format!(
        "for t in {}; do command -v $t >/dev/null && exec $t; done",
        bins.join(" ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keybinds::defaults::TERMINAL;

    #[test]
    fn the_shortcut_tries_every_fallback_in_order() {
        assert!(
            TERMINAL.ends_with(&format!(" -- sh -c '{}'", shell_fallback())),
            "{TERMINAL}"
        );
    }

    #[test]
    fn kyko_comes_first_and_ids_are_desktop_files() {
        assert_eq!(FALLBACKS[0].bin, "kyko");
        for t in FALLBACKS {
            assert!(t.desktop_id.ends_with(".desktop"), "{t:?}");
            assert!(crate::settings::valid_pinned_id(t.desktop_id), "{t:?}");
            assert!(t.bin.bytes().all(|b| b.is_ascii_lowercase()), "{t:?}");
        }
    }

    #[test]
    fn first_is_the_first_installed() {
        assert_eq!(
            first(|t| t.bin == "xterm" || t.bin == "foot").unwrap().bin,
            "foot"
        );
        assert_eq!(first(|_| false), None);
    }

    #[test]
    fn on_path_needs_an_executable_file() {
        let d = tempfile::tempdir().unwrap();
        let exe = d.path().join("uq-term-x");
        std::fs::write(&exe, "").unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(d.path().join("uq-term-y"), "").unwrap();
        let paths = std::env::join_paths(["/nonexistent", d.path().to_str().unwrap()]).unwrap();
        assert!(in_search_path(&paths, "uq-term-x"));
        assert!(!in_search_path(&paths, "uq-term-y"));
        assert!(!in_search_path(&paths, "uq-term-z"));
    }
}
