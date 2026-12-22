//! QR codes in a picture, and what each is for.

use super::picture::Grey;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub(crate) struct Code {
    /// What it says.
    pub data: String,
    /// "link" (http and https only), "wifi" or "text".
    pub kind: &'static str,
    /// What a person calls it: the link's site, the Wi-Fi network's name, or "".
    pub name: String,
    /// The Wi-Fi password, "" for none.
    pub secret: String,
}

impl Code {
    pub fn new(data: String) -> Self {
        let lower = data.trim().to_ascii_lowercase();
        let (mut kind, mut name, mut secret) = ("text", String::new(), String::new());
        if let Some(rest) = lower
            .strip_prefix("https://")
            .or_else(|| lower.strip_prefix("http://"))
        {
            let host = rest.split(['/', '?', '#']).next().unwrap_or("");
            // The part after an "@" is where it really goes.
            name = host.rsplit('@').next().unwrap_or("").to_string();
            if !name.is_empty() && !data.trim().contains(char::is_whitespace) {
                kind = "link";
            }
        } else if lower.starts_with("wifi:")
            && let Some((ssid, pass)) = wifi(&data.trim()[5..])
        {
            (kind, name, secret) = ("wifi", ssid, pass);
        }
        Self {
            data,
            kind,
            name,
            secret,
        }
    }
}

/// The network's name and password from `T:WPA;S:name;P:password;;` (`\` escapes a character).
fn wifi(s: &str) -> Option<(String, String)> {
    let (mut fields, mut cur, mut chars) = (Vec::new(), String::new(), s.chars());
    while let Some(c) = chars.next() {
        match c {
            '\\' => cur.extend(chars.next()),
            ';' => fields.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    fields.push(cur);
    let get = |k: &str| fields.iter().find_map(|f| f.strip_prefix(k));
    let ssid = get("S:").filter(|s| !s.is_empty())?;
    Some((ssid.to_string(), get("P:").unwrap_or("").to_string()))
}

fn scan(g: &Grey, out: &mut Vec<Code>) {
    let mut img = rqrr::PreparedImage::prepare_from_greyscale(g.w, g.h, |x, y| g.px[y * g.w + x]);
    for grid in img.detect_grids() {
        if let Ok((_, data)) = grid.decode()
            && !data.is_empty()
            && !out.iter().any(|c| c.data == data)
        {
            out.push(Code::new(data));
        }
    }
}

/// Every QR code in the picture; also light ones on dark, and small ones once enlarged.
pub(super) fn find(g: &Grey) -> Vec<Code> {
    let mut out = Vec::new();
    if g.w < 15 || g.h < 15 {
        return out;
    }
    scan(g, &mut out);
    if out.is_empty() {
        scan(&g.inverted(), &mut out);
    }
    if out.is_empty() && g.px.len() < 1_500_000 {
        scan(&g.enlarged(3, 24), &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_says_what_it_is() {
        let c = Code::new("https://User@Example.org/path?q=1".into());
        assert_eq!((c.kind, c.name.as_str()), ("link", "example.org"));
        let c = Code::new(r"WIFI:T:WPA;S:Caf\;e \\ 5G;P:p\:a;H:false;;".into());
        assert_eq!(
            (c.kind, c.name.as_str(), c.secret.as_str()),
            ("wifi", r"Caf;e \ 5G", "p:a")
        );
        for plain in [
            "hello",
            "javascript:alert(1)",
            "file:///etc/passwd",
            "https://",
            "WIFI:T:WPA;;",
            "https://a b",
        ] {
            assert_eq!(Code::new(plain.into()).kind, "text", "{plain}");
        }
    }
}
