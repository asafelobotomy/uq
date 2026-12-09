//! uQ's portal routing at login (`uq_core::portals_conf` has the why): a
//! `~/.config/xdg-desktop-portal/hyprland-portals.conf` that uqportal or noti-fi wrote hides
//! `uq-portals.conf`, so it is removed, or turned into a user `uq-portals.conf` when it holds
//! lines of the person's own. xdg-desktop-portal reads its configuration once, when it starts,
//! so the change shows from the next login.

use std::path::{Path, PathBuf};
use uq_core::paths::StartupPaths;
use uq_core::portals_conf::{Migration, lists_uq, migrate};

const SUBDIR: &str = "xdg-desktop-portal";

pub struct Where {
    /// `~/.config/xdg-desktop-portal`.
    pub user_dir: PathBuf,
    /// Where the system copies are looked for, in order (`$XDG_DATA_DIRS`).
    pub data_dirs: Vec<PathBuf>,
}

impl Where {
    pub fn new(startup: &StartupPaths) -> Where {
        Where {
            user_dir: startup.config_home.join(SUBDIR),
            data_dirs: startup.data_dirs.clone(),
        }
    }

    fn system(&self, name: &str) -> String {
        self.data_dirs
            .iter()
            .find_map(|d| std::fs::read_to_string(d.join(SUBDIR).join(name)).ok())
            .unwrap_or_default()
    }
}

/// Do it, for a session whose `XDG_CURRENT_DESKTOP` is `desktops`. Returns what was done.
pub fn run(w: &Where, desktops: &str) -> Migration {
    if !lists_uq(desktops) {
        return Migration::Leave;
    }
    let old = w.user_dir.join("hyprland-portals.conf");
    let new = w.user_dir.join("uq-portals.conf");
    // A user uq-portals.conf is read first already.
    if new.symlink_metadata().is_ok() {
        return Migration::Leave;
    }
    let Ok(text) = std::fs::read_to_string(&old) else {
        return Migration::Leave;
    };
    let action = migrate(
        &text,
        &w.system("hyprland-portals.conf"),
        &w.system("uq-portals.conf"),
    );
    match &action {
        Migration::Leave => {
            tracing::warn!(
                "[START-007] {} is your own and is read instead of uQ's portal routing",
                old.display()
            );
        }
        Migration::Remove => {
            if !remove(&old) {
                return Migration::Leave;
            }
            tracing::info!(
                "removed {}, which uqportal or noti-fi wrote: uQ's portal routing applies from \
                 the next login",
                old.display()
            );
        }
        Migration::Replace(text) => {
            if let Err(e) = uq_core::atomic::atomic_write(&new, text) {
                tracing::warn!("[START-004] portal routing: writing {}: {e}", new.display());
                return Migration::Leave;
            }
            if !remove(&old) {
                return Migration::Leave;
            }
            tracing::info!(
                "moved your own lines from {} into {}, over uQ's portal routing",
                old.display(),
                new.display()
            );
        }
    }
    action
}

fn remove(path: &Path) -> bool {
    match std::fs::remove_file(path) {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!(
                "[START-004] portal routing: removing {}: {e}",
                path.display()
            );
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTIFY_FILE: &str = "# managed by notify: routes portal notifications through notifd\n\
        [preferred]\norg.freedesktop.impl.portal.FileChooser=uq\n\
        org.freedesktop.impl.portal.AppChooser=uq\ndefault=hyprland;gtk\n\
        org.freedesktop.impl.portal.Notification=gtk\n";
    const UQ: &str = include_str!("../../../packaging/portal/uq-portals.conf");

    fn setup(user: Option<&str>) -> (tempfile::TempDir, Where) {
        let d = tempfile::tempdir().unwrap();
        let share = d.path().join("share");
        std::fs::create_dir_all(share.join(SUBDIR)).unwrap();
        std::fs::write(
            share.join(SUBDIR).join("hyprland-portals.conf"),
            "[preferred]\ndefault=hyprland;gtk\n",
        )
        .unwrap();
        std::fs::write(share.join(SUBDIR).join("uq-portals.conf"), UQ).unwrap();
        let w = Where {
            user_dir: d.path().join("config").join(SUBDIR),
            data_dirs: vec![d.path().join("missing"), share],
        };
        if let Some(text) = user {
            std::fs::create_dir_all(&w.user_dir).unwrap();
            std::fs::write(w.user_dir.join("hyprland-portals.conf"), text).unwrap();
        }
        (d, w)
    }

    #[test]
    fn the_programs_file_is_removed_in_a_uq_session() {
        let (_d, w) = setup(Some(NOTIFY_FILE));
        assert_eq!(run(&w, "uQ:Hyprland"), Migration::Remove);
        assert!(!w.user_dir.join("hyprland-portals.conf").exists());
        assert!(!w.user_dir.join("uq-portals.conf").exists());
        assert_eq!(run(&w, "uQ:Hyprland"), Migration::Leave);
    }

    #[test]
    fn a_plain_hyprland_session_keeps_it() {
        let (_d, w) = setup(Some(NOTIFY_FILE));
        assert_eq!(run(&w, "Hyprland"), Migration::Leave);
        assert!(w.user_dir.join("hyprland-portals.conf").exists());
    }

    #[test]
    fn own_lines_move_to_a_user_uq_file() {
        let user = format!("{NOTIFY_FILE}org.freedesktop.impl.portal.Print=kde\n");
        let (_d, w) = setup(Some(&user));
        assert!(matches!(run(&w, "uQ:Hyprland"), Migration::Replace(_)));
        assert!(!w.user_dir.join("hyprland-portals.conf").exists());
        let new = std::fs::read_to_string(w.user_dir.join("uq-portals.conf")).unwrap();
        assert!(new.contains("org.freedesktop.impl.portal.Background=uqd\n"));
        assert!(new.ends_with("org.freedesktop.impl.portal.Print=kde\n"));
    }

    #[test]
    fn the_persons_own_files_are_left() {
        let mine = "[preferred]\ndefault=kde\n";
        let (_d, w) = setup(Some(mine));
        assert_eq!(run(&w, "uQ:Hyprland"), Migration::Leave);
        assert_eq!(
            std::fs::read_to_string(w.user_dir.join("hyprland-portals.conf")).unwrap(),
            mine
        );
        // A user uq-portals.conf is already read first; the old file doesn't matter.
        let (_d, w) = setup(Some(NOTIFY_FILE));
        std::fs::write(w.user_dir.join("uq-portals.conf"), mine).unwrap();
        assert_eq!(run(&w, "uQ:Hyprland"), Migration::Leave);
        assert!(w.user_dir.join("hyprland-portals.conf").exists());
    }

    #[test]
    fn no_file_no_change() {
        let (_d, w) = setup(None);
        assert_eq!(run(&w, "uQ:Hyprland"), Migration::Leave);
        assert!(!w.user_dir.exists());
    }
}
