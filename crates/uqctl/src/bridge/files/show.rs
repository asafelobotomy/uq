//! "Show it in its folder" (Shift+Enter on a file row of look=see>do_): the file manager opens
//! the folder the file or folder is in, with it picked.
//!
//! The default file manager decides how. uQportal and Dolphin both take `--select PATH`; any
//! other file manager is asked over D-Bus (`org.freedesktop.FileManager1.ShowItems`), and when
//! nothing answers the folder just opens.

use std::path::Path;

const DEST: &str = "org.freedesktop.FileManager1";
const PATH: &str = "/org/freedesktop/FileManager1";

/// The program to run as `program --select PATH`, from the default app for folders
/// (`default_id`, a desktop file id) and what is installed. None: ask over D-Bus.
pub fn program(default_id: Option<&str>, installed: impl Fn(&str) -> bool) -> Option<&'static str> {
    let id = default_id.unwrap_or("").to_lowercase();
    let pick = if id.contains("uqportal") {
        "uqportal"
    } else if id.contains("dolphin") || id.is_empty() {
        "dolphin"
    } else {
        return None;
    };
    installed(pick).then_some(pick)
}

/// Show `path` picked in its folder.
pub async fn in_folder(conn: Option<zbus::Connection>, path: &str) -> Result<(), String> {
    let default = super::paths::manager_id();
    if let Some(p) = program(default.as_deref(), |b| super::on_path(b).is_some()) {
        let argv = [p.to_string(), "--select".to_string(), path.to_string()];
        return super::super::opener::open_argv(&argv, Some("file"));
    }
    let uri = uq_core::dolphin::file_url(Path::new(path));
    if let Some(conn) = conn {
        let body = (vec![uri], "");
        let call = conn.call_method(Some(DEST), PATH, Some(DEST), "ShowItems", &body);
        match tokio::time::timeout(std::time::Duration::from_secs(3), call).await {
            Ok(Ok(_)) => return Ok(()),
            Ok(Err(e)) => {
                eprintln!("uqctl bridge: no file manager showed the file ({e}); opening its folder")
            }
            Err(_) => {
                eprintln!("uqctl bridge: no file manager answered in 3 s; opening its folder")
            }
        }
    }
    let folder = Path::new(path)
        .parent()
        .and_then(Path::to_str)
        .unwrap_or("/");
    super::super::opener::open("xdg-open", folder, Some("file"))
}

#[cfg(test)]
mod tests {
    use super::program;

    #[test]
    fn the_default_file_manager_decides() {
        let all = |_: &str| true;
        let id = "io.github.asafelobotomy.uqportal.files.desktop";
        assert_eq!(program(Some(id), all), Some("uqportal"));
        assert_eq!(
            program(Some("org.kde.dolphin.desktop"), all),
            Some("dolphin")
        );
        // No default set: Dolphin when it is installed, as folders open.
        assert_eq!(program(None, all), Some("dolphin"));
        assert_eq!(program(None, |_| false), None);
        // Another file manager is asked over D-Bus, and so is one whose command is missing.
        assert_eq!(program(Some("org.gnome.Nautilus.desktop"), all), None);
        assert_eq!(program(Some(id), |b| b == "dolphin"), None);
    }
}
