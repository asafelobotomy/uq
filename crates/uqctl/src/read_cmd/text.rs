//! The words in a picture, through tesseract, put back in lines the way they stood: words it is
//! unsure of (icons, borders) are dropped, and the indent of each line in a block is kept, so code
//! pastes as code.

use super::picture::Grey;
use std::io::Write;
use std::process::{Command, Stdio};

/// Words tesseract is less sure of than this (of 100) are left out.
const SURE: f32 = 35.0;
/// More languages than this at once is slow and reads worse.
const MAX_LANGS: usize = 3;

/// `eng+deu`: the installed languages, this session's own first.
fn languages(listed: &str, locale: &str) -> Option<String> {
    let own = match locale.get(..2).unwrap_or("") {
        "de" => "deu",
        "fr" => "fra",
        "es" => "spa",
        "it" => "ita",
        "pt" => "por",
        "nl" => "nld",
        "pl" => "pol",
        "ru" => "rus",
        "uk" => "ukr",
        "cs" => "ces",
        "sv" => "swe",
        "da" => "dan",
        "nb" | "nn" | "no" => "nor",
        "fi" => "fin",
        "tr" => "tur",
        "el" => "ell",
        "hu" => "hun",
        "ro" => "ron",
        "ja" => "jpn",
        "ko" => "kor",
        "ar" => "ara",
        "he" => "heb",
        "zh" if locale.starts_with("zh_TW") || locale.starts_with("zh_HK") => "chi_tra",
        "zh" => "chi_sim",
        _ => "eng",
    };
    let mut langs: Vec<&str> = listed
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|l| {
            !matches!(*l, "" | "osd" | "equ" | "snum") && !l.ends_with("_vert") && !l.contains('/')
        })
        .collect();
    langs.sort_by_key(|l| (*l != own, *l != "eng"));
    langs.truncate(MAX_LANGS);
    (!langs.is_empty()).then(|| langs.join("+"))
}

struct Word<'a> {
    line: [u32; 3],
    left: i32,
    width: i32,
    text: &'a str,
}

/// tesseract's TSV as text: a line per line, an empty one between blocks.
fn layout(tsv: &str) -> String {
    let words: Vec<Word> = tsv
        .lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.splitn(12, '\t').collect();
            let int = |i: usize| f.get(i).and_then(|v| v.parse::<i32>().ok());
            if f.len() < 12 || f[0] != "5" || f[11].trim().is_empty() {
                return None;
            }
            (f[10].parse::<f32>().ok()? >= SURE).then_some(Word {
                line: [int(2)? as u32, int(3)? as u32, int(4)? as u32],
                left: int(6)?,
                width: int(8)?,
                text: f[11].trim(),
            })
        })
        .collect();
    let mut out: Vec<String> = Vec::new();
    for block in words.chunk_by(|a, b| a.line[0] == b.line[0]) {
        if !out.is_empty() {
            out.push(String::new());
        }
        let edge = block.iter().map(|w| w.left).min().unwrap_or(0);
        let letters: usize = block.iter().map(|w| w.text.chars().count()).sum();
        let wide: i32 = block.iter().map(|w| w.width).sum();
        let letter = (wide as f32 / letters.max(1) as f32).max(1.0);
        for line in block.chunk_by(|a, b| a.line == b.line) {
            // By twos, as code is indented: a letter's width is only known roughly.
            let indent = ((line[0].left - edge) as f32 / letter / 2.0).round() as usize * 2;
            // One letter's worth is a wobble, not an indent; half a line's is a centred title.
            let indent = if (2..=24).contains(&indent) {
                indent
            } else {
                0
            };
            let text: Vec<&str> = line.iter().map(|w| w.text).collect();
            out.push(" ".repeat(indent) + &text.join(" "));
        }
    }
    out.join("\n")
}

/// Whether there is a word in it, not only the marks a QR code or a picture is misread as.
pub(super) fn has_words(t: &str) -> bool {
    t.split_whitespace()
        .filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3)
        .count()
        >= 2
}

fn tesseract(pic: &Grey, langs: &str, mode: &str) -> Option<String> {
    let mut child = Command::new("tesseract")
        .args(["-", "-", "-l", langs, "--psm", mode, "--dpi", "300", "tsv"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdin = child.stdin.take()?;
    // It reads everything before it writes, so nothing waits on the other here.
    let wrote = stdin.write_all(&pic.pgm()).is_ok();
    drop(stdin);
    let out = child.wait_with_output().ok()?;
    (wrote && out.status.success()).then(|| layout(&String::from_utf8_lossy(&out.stdout)))
}

/// The text, or why it can't be looked for (`Found::missing`).
pub(super) fn read(g: &Grey) -> Result<String, &'static str> {
    let listed = Command::new("tesseract")
        .arg("--list-langs")
        .output()
        .map_err(|_| "tesseract")?;
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .unwrap_or_default();
    let langs = languages(&String::from_utf8_lossy(&listed.stdout), &locale).ok_or("languages")?;
    let times = match g.px.len() {
        0..1_500_000 => 3,
        1_500_000..5_000_000 => 2,
        _ => 1,
    };
    let dark = g.dark().then(|| g.inverted());
    let big = dark.as_ref().unwrap_or(g).enlarged(times, 30);
    let text = tesseract(&big, &langs, "3").ok_or("failed")?;
    if !text.is_empty() {
        return Ok(text);
    }
    // A single word or line is too little to find a page in: take it as one block.
    tesseract(&big, &langs, "6").ok_or("failed")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_put_the_sessions_own_first() {
        let list =
            "List of available languages in \"/usr/share/tessdata/\" (4):\ndeu\neng\nfra\nosd\n";
        assert_eq!(
            languages(list, "fr_FR.UTF-8").as_deref(),
            Some("fra+eng+deu")
        );
        assert_eq!(languages(list, "C").as_deref(), Some("eng+deu+fra"));
        assert_eq!(languages("List (1):\nosd\n", "en_GB"), None);
    }

    #[test]
    fn lines_blocks_and_indents_are_kept_and_noise_is_not() {
        let row = |b, l, left, w, conf: &str, t: &str| {
            format!("5\t1\t{b}\t1\t{l}\t1\t{left}\t0\t{w}\t20\t{conf}\t{t}\n")
        };
        let tsv = String::from("level\tpage\n4\t1\t1\t1\t1\t0\t0\t0\t9\t9\t-1\t\n")
            + &row(1, 1, 10, 20, "95", "if")
            + &row(1, 1, 40, 20, "91.5", "x:")
            + &row(1, 1, 90, 20, "12", "|~")
            + &row(1, 2, 50, 60, "90", "return")
            + &row(2, 1, 10, 40, "90", "Done");
        assert_eq!(layout(&tsv), "if x:\n    return\n\nDone");
        assert_eq!(layout("header\n"), "");
        assert!(has_words("Scan to join") && !has_words("El 3a || r"));
    }
}
