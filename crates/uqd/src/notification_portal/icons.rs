//! Icons that come as a file descriptor (xdg-desktop-portal sends every image icon that way,
//! already checked to be a PNG, JPEG or SVG): copied to a file under `$XDG_RUNTIME_DIR`, whose
//! path goes to the notification server, and deleted with the notification.

use std::io::Read;
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};
use zbus::{OwnedVariant, Variant};

/// Larger icons are left out.
const MAX_BYTES: u64 = 4 << 20;

/// The file descriptor in a serialized `('file-descriptor', <h>)` icon.
pub fn icon_fd(icon: &OwnedVariant) -> Option<std::os::fd::OwnedFd> {
    let mut v: &Variant<'_> = icon;
    while let Variant::Variant(inner) = v {
        v = inner;
    }
    let Variant::Structure(st) = v else {
        return None;
    };
    let [kind, value] = st.fields() else {
        return None;
    };
    let (Variant::Str(kind), mut value) = (kind, value) else {
        return None;
    };
    while let Variant::Variant(inner) = value {
        value = inner;
    }
    match (kind.as_str(), value) {
        ("file-descriptor", Variant::Fd(fd)) => fd.as_fd().try_clone_to_owned().ok(),
        _ => None,
    }
}

#[derive(Clone)]
pub struct IconDir(PathBuf);

impl IconDir {
    /// `$XDG_RUNTIME_DIR/uqd-portal-icons`, emptied: icons of an earlier uqd belong to
    /// notifications it can no longer remove.
    pub fn new(dir: PathBuf) -> IconDir {
        let _ = std::fs::remove_dir_all(&dir);
        IconDir(dir)
    }

    /// Copy the icon behind `fd` to a file named `name`; its path.
    pub fn store(&self, name: &str, fd: std::os::fd::OwnedFd) -> Option<String> {
        let mut bytes = Vec::new();
        let mut file = std::fs::File::from(fd);
        (&mut file)
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes.is_empty() || bytes.len() as u64 > MAX_BYTES {
            return None;
        }
        std::fs::create_dir_all(&self.0).ok()?;
        let _ =
            std::fs::set_permissions(&self.0, std::os::unix::fs::PermissionsExt::from_mode(0o700));
        let path = self.0.join(name);
        std::fs::write(&path, &bytes).ok()?;
        Some(path.to_string_lossy().into_owned())
    }

    pub fn remove(&self, path: &str) {
        if Path::new(path).parent() == Some(self.0.as_path()) {
            let _ = std::fs::remove_file(path);
        }
    }
}
