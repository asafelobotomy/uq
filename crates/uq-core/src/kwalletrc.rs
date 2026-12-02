//! One keyring (uQ 0.3.55): uQ keeps saved passwords in GNOME Keyring, which its login screen
//! unlocks. KDE apps (Dolphin's network folders, Kate, KIO) still ask KDE Wallet; since KF6's
//! KWallet rewrite, `kwalletd6` is a thin layer over the Secret Service and can use GNOME Keyring
//! instead of its own store (`ksecretd`). Two keys in `~/.config/kwalletrc` say so:
//!
//! ```ini
//! [KSecretD]
//! Enabled=false
//!
//! [Migration]
//! MigrateTo3rdParty=true
//! ```
//!
//! The second copies what an existing `kdewallet` holds into GNOME Keyring the first time a KDE
//! app opens it (KWallet asks for that wallet's password once). Pure: uqd reads and writes the
//! file once per person (`uqd/src/one_keyring.rs`).

/// The keys uQ sets: (group, key, value).
pub const KEYS: [(&str, &str, &str); 2] = [
    ("KSecretD", "Enabled", "false"),
    ("Migration", "MigrateTo3rdParty", "true"),
];

fn key_of(line: &str) -> Option<&str> {
    let (k, _) = line.split_once('=')?;
    Some(k.split('[').next().unwrap_or(k).trim())
}

fn header(line: &str) -> Option<&str> {
    let t = line.trim();
    t.strip_prefix('[')?.strip_suffix(']')
}

/// Whether `existing` sets `[KSecretD] Enabled` itself: the person (or KDE's settings) chose a
/// backend, and uQ leaves it.
pub fn chose_backend(existing: &str) -> bool {
    let mut group = "";
    for line in existing.lines() {
        if let Some(g) = header(line) {
            group = g;
        } else if group == "KSecretD" && key_of(line) == Some("Enabled") {
            return true;
        }
    }
    false
}

/// `existing` with [`KEYS`] set: a key already in its group gets the value in place, a missing
/// key goes at the end of its group, a missing group at the end of the file. Other lines stay as
/// they are. `None` when nothing changes, or when [`chose_backend`].
pub fn with_keyring(existing: &str) -> Option<String> {
    if chose_backend(existing) {
        return None;
    }
    let mut lines: Vec<String> = existing.lines().map(str::to_string).collect();
    for (g, k, v) in KEYS {
        let wanted = format!("{k}={v}");
        let mut group = "";
        let mut found = false;
        let mut end_of_group = None;
        for (i, line) in lines.iter().enumerate() {
            if let Some(h) = header(line) {
                group = h;
                continue;
            }
            if group == g {
                if !line.trim().is_empty() {
                    end_of_group = Some(i);
                }
                if key_of(line) == Some(k) {
                    found = true;
                    end_of_group = Some(i);
                    break;
                }
            }
        }
        if found {
            let i = end_of_group.unwrap_or_default();
            lines[i] = wanted;
            continue;
        }
        let in_file = lines.iter().position(|l| header(l) == Some(g));
        match (in_file, end_of_group) {
            (_, Some(i)) => lines.insert(i + 1, wanted),
            (Some(h), None) => lines.insert(h + 1, wanted),
            (None, None) => {
                while lines.last().is_some_and(|l| l.trim().is_empty()) {
                    lines.pop();
                }
                if !lines.is_empty() {
                    lines.push(String::new());
                }
                lines.push(format!("[{g}]"));
                lines.push(wanted);
            }
        }
    }
    let mut new = lines.join("\n");
    new.push('\n');
    (new != existing).then_some(new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_gets_both_groups() {
        assert_eq!(
            with_keyring("").unwrap(),
            "[KSecretD]\nEnabled=false\n\n[Migration]\nMigrateTo3rdParty=true\n"
        );
    }

    #[test]
    fn keeps_other_lines_and_fills_existing_groups() {
        let old = "[Wallet]\nFirst Use=false\n\n[Migration]\nMigrateTo3rdParty=false\nWalletsMigratedToSecretService=\n";
        let new = with_keyring(old).unwrap();
        assert_eq!(
            new,
            "[Wallet]\nFirst Use=false\n\n[Migration]\nMigrateTo3rdParty=true\nWalletsMigratedToSecretService=\n\n[KSecretD]\nEnabled=false\n"
        );
        assert_eq!(with_keyring(&new), None, "a second run changes nothing");
    }

    #[test]
    fn an_empty_group_gets_the_key_under_its_header() {
        let new = with_keyring("[Migration]\n\n[Wallet]\nEnabled=true\n").unwrap();
        assert!(
            new.starts_with("[Migration]\nMigrateTo3rdParty=true\n"),
            "{new}"
        );
        assert!(new.contains("[Wallet]\nEnabled=true"), "{new}");
    }

    #[test]
    fn a_backend_someone_chose_is_left() {
        for v in ["true", "false"] {
            let old = format!("[KSecretD]\nEnabled={v}\n");
            assert!(chose_backend(&old));
            assert_eq!(with_keyring(&old), None);
        }
        // `Enabled` in [Wallet] is the whole wallet switch, not the backend.
        assert!(!chose_backend("[Wallet]\nEnabled=false\n"));
    }
}
