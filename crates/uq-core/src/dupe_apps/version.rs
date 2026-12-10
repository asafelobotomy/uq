//! Comparing versions that came from different stacks: pacman's `1:128.0.3-1`, Flatpak's
//! `128.0.3`, an AppImage's `v128.0.3`. The epoch and pacman's release number are dropped, a
//! leading `v` too, then the rest is compared the way pacman's `vercmp` does (runs of digits as
//! numbers, runs of letters as text, a letter run sorting before a number run: `1.0rc1 < 1.0`).

use std::cmp::Ordering;

/// The upstream part of a version: no epoch (`1:`), no pacman release (`-1`), no `v`.
pub fn upstream(v: &str) -> &str {
    let v = v.trim();
    let v = v.split_once(':').map_or(v, |(e, rest)| {
        if e.chars().all(|c| c.is_ascii_digit()) {
            rest
        } else {
            v
        }
    });
    let v = match v.rsplit_once('-') {
        Some((head, rel))
            if !head.is_empty() && rel.chars().all(|c| c.is_ascii_digit() || c == '.') =>
        {
            head
        }
        _ => v,
    };
    v.strip_prefix(['v', 'V'])
        .filter(|r| r.starts_with(|c: char| c.is_ascii_digit()))
        .unwrap_or(v)
}

/// The segments of a version: runs of digits and runs of letters; everything else separates.
fn segments(v: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let b = v.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if !b[i].is_ascii_alphanumeric() {
            i += 1;
            continue;
        }
        let digit = b[i].is_ascii_digit();
        let start = i;
        while i < b.len() && b[i].is_ascii_alphanumeric() && b[i].is_ascii_digit() == digit {
            i += 1;
        }
        out.push(&v[start..i]);
    }
    out
}

fn is_num(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_digit())
}

/// Compare two versions (see the module notes). An empty version is never newer.
pub fn compare(a: &str, b: &str) -> Ordering {
    let (a, b) = (upstream(a), upstream(b));
    match (a.is_empty(), b.is_empty()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Less,
        (false, true) => return Ordering::Greater,
        _ => {}
    }
    let (sa, sb) = (segments(a), segments(b));
    for (x, y) in sa.iter().zip(&sb) {
        let ord = match (is_num(x), is_num(y)) {
            (true, true) => {
                let (x, y) = (x.trim_start_matches('0'), y.trim_start_matches('0'));
                x.len().cmp(&y.len()).then_with(|| x.cmp(y))
            }
            (false, false) => x.cmp(y),
            // A number beats letters: 1.0.1 > 1.0a.
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    match sa.len().cmp(&sb.len()) {
        Ordering::Equal => Ordering::Equal,
        // The longer one wins when it goes on with a number (1.0.1 > 1.0), and loses when it
        // goes on with letters (1.0rc1 < 1.0).
        Ordering::Greater => {
            if is_num(sa[sb.len()]) {
                Ordering::Greater
            } else {
                Ordering::Less
            }
        }
        Ordering::Less => {
            if is_num(sb[sa.len()]) {
                Ordering::Less
            } else {
                Ordering::Greater
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upstream_drops_epoch_release_and_v() {
        assert_eq!(upstream("1:128.0.3-1"), "128.0.3");
        assert_eq!(upstream("128.0.3-2.1"), "128.0.3");
        assert_eq!(upstream("v1.5.3"), "1.5.3");
        assert_eq!(upstream("1.0.0-rc.1"), "1.0.0-rc.1");
        assert_eq!(upstream("version"), "version");
    }

    #[test]
    fn compares_across_stacks() {
        assert_eq!(compare("1:128.0.3-1", "128.0.2"), Ordering::Greater);
        assert_eq!(compare("128.0-1", "v128.0"), Ordering::Equal);
        assert_eq!(compare("1.10", "1.9"), Ordering::Greater);
        assert_eq!(compare("1.0rc1", "1.0"), Ordering::Less);
        assert_eq!(compare("1.0.1", "1.0"), Ordering::Greater);
        assert_eq!(compare("1.0a", "1.0.1"), Ordering::Less);
        assert_eq!(compare("", "0.1"), Ordering::Less);
        assert_eq!(compare("2024.01.05", "2023.12.31"), Ordering::Greater);
    }
}
