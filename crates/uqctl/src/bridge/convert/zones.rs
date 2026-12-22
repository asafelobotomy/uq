//! The time somewhere else: `time in Tokyo`, `3pm London in Tokyo`, `15:00 UTC to Paris`,
//! `9am PST`. A place is a city in the time zone database, a country or big city from the short
//! list below, or a time zone's usual letters.

use super::{Answer, Place, Row, splits};
use crate::bridge::worldclock::label;
use jiff::civil::Time;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Names people type that aren't a city of the time zone database.
#[rustfmt::skip]
const ALSO: &[(&str, &str)] = &[
    ("utc", "UTC"), ("gmt", "UTC"), ("bst", "Europe/London"), ("uk", "Europe/London"),
    ("england", "Europe/London"), ("scotland", "Europe/London"), ("wales", "Europe/London"),
    ("edinburgh", "Europe/London"), ("manchester", "Europe/London"), ("ireland", "Europe/Dublin"),
    ("cet", "Europe/Paris"), ("cest", "Europe/Paris"), ("france", "Europe/Paris"),
    ("germany", "Europe/Berlin"), ("munich", "Europe/Berlin"), ("frankfurt", "Europe/Berlin"),
    ("spain", "Europe/Madrid"), ("barcelona", "Europe/Madrid"), ("italy", "Europe/Rome"),
    ("milan", "Europe/Rome"), ("netherlands", "Europe/Amsterdam"), ("belgium", "Europe/Brussels"),
    ("switzerland", "Europe/Zurich"), ("geneva", "Europe/Zurich"), ("austria", "Europe/Vienna"),
    ("sweden", "Europe/Stockholm"), ("norway", "Europe/Oslo"), ("denmark", "Europe/Copenhagen"),
    ("finland", "Europe/Helsinki"), ("greece", "Europe/Athens"), ("ukraine", "Europe/Kyiv"),
    ("est", "America/New_York"), ("edt", "America/New_York"), ("et", "America/New_York"),
    ("cst", "America/Chicago"), ("cdt", "America/Chicago"), ("ct", "America/Chicago"),
    ("mst", "America/Denver"), ("mdt", "America/Denver"), ("mt", "America/Denver"),
    ("pst", "America/Los_Angeles"), ("pdt", "America/Los_Angeles"), ("pt", "America/Los_Angeles"),
    ("nyc", "America/New_York"), ("boston", "America/New_York"), ("miami", "America/New_York"),
    ("washington", "America/New_York"), ("atlanta", "America/New_York"),
    ("la", "America/Los_Angeles"), ("california", "America/Los_Angeles"),
    ("san francisco", "America/Los_Angeles"), ("seattle", "America/Los_Angeles"),
    ("las vegas", "America/Los_Angeles"), ("san diego", "America/Los_Angeles"),
    ("dallas", "America/Chicago"), ("houston", "America/Chicago"), ("austin", "America/Chicago"),
    ("texas", "America/Chicago"), ("montreal", "America/Toronto"), ("rio", "America/Sao_Paulo"),
    ("ist", "Asia/Kolkata"), ("india", "Asia/Kolkata"), ("mumbai", "Asia/Kolkata"),
    ("delhi", "Asia/Kolkata"), ("bangalore", "Asia/Kolkata"), ("china", "Asia/Shanghai"),
    ("beijing", "Asia/Shanghai"), ("jst", "Asia/Tokyo"), ("osaka", "Asia/Tokyo"),
    ("kst", "Asia/Seoul"), ("korea", "Asia/Seoul"), ("south korea", "Asia/Seoul"),
    ("vietnam", "Asia/Ho_Chi_Minh"), ("thailand", "Asia/Bangkok"), ("abu dhabi", "Asia/Dubai"),
    ("pakistan", "Asia/Karachi"), ("aest", "Australia/Sydney"), ("canberra", "Australia/Sydney"),
    ("new zealand", "Pacific/Auckland"), ("wellington", "Pacific/Auckland"),
    ("hawaii", "Pacific/Honolulu"), ("cape town", "Africa/Johannesburg"),
    ("south africa", "Africa/Johannesburg"), ("nigeria", "Africa/Lagos"), ("kenya", "Africa/Nairobi"),
];

/// A place: how to name it and its zone.
struct Spot {
    name: String,
    zone: TimeZone,
}

/// City (lower case, with spaces) → IANA name, from the installed database.
fn cities() -> &'static HashMap<String, String> {
    static CITIES: OnceLock<HashMap<String, String>> = OnceLock::new();
    CITIES.get_or_init(|| {
        let mut out: HashMap<String, String> = HashMap::new();
        for name in jiff::tz::db().available() {
            let name = name.as_str();
            // The `Etc/`, `posix/` … names repeat the others or read backwards (Etc/GMT+5).
            if ["Etc/", "posix/", "right/", "SystemV/"]
                .iter()
                .any(|p| name.starts_with(p))
            {
                continue;
            }
            out.entry(label(name).to_lowercase())
                .or_insert_with(|| name.to_string());
        }
        out
    })
}

fn spot(text: &str) -> Option<Spot> {
    let t = text.trim().to_lowercase();
    if t.len() < 2 || !t.starts_with(char::is_alphabetic) {
        return None;
    }
    let also = ALSO.iter().find(|(n, _)| *n == t).map(|(_, z)| *z);
    let zone = match also {
        Some(z) => z,
        None => cities().get(&t)?.as_str(),
    };
    // Letters stay capitals (`PST`); a name starts each word with one.
    let name = if also.is_some() && t.len() <= 4 && !matches!(t.as_str(), "rio") {
        t.to_uppercase()
    } else {
        t.split(' ')
            .map(|w| {
                let mut c = w.chars();
                c.next()
                    .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    Some(Spot {
        name,
        zone: jiff::tz::db().get(zone).ok()?,
    })
}

/// A time of day at the start of `s`, what follows it, and whether it was typed with am/pm.
/// A bare number is not a time.
fn clock(s: &str) -> Option<(Time, &str, bool)> {
    let s = s.trim();
    for (word, h) in [("noon", 12), ("midday", 12), ("midnight", 0)] {
        if let Some(rest) = strip_word(s, word) {
            return Some((Time::constant(h, 0, 0, 0), rest, false));
        }
    }
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    let mut hour: i8 = s[..end].parse().ok()?;
    let mut rest = &s[end..];
    let mut minute: Option<i8> = None;
    if let Some(r) = rest.strip_prefix([':', '.']) {
        let e = r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len());
        if e != 2 {
            return None;
        }
        minute = r[..e].parse().ok();
        rest = &r[e..];
    }
    let half = [("am", 0), ("a.m.", 0), ("pm", 12), ("p.m.", 12)]
        .into_iter()
        .find_map(|(w, add)| Some((strip_word(rest.trim_start(), w)?, add)));
    match half {
        Some((r, add)) => {
            if !(1..=12).contains(&hour) {
                return None;
            }
            hour = hour % 12 + add;
            rest = r;
        }
        None if minute.is_none() => return None,
        None => {}
    }
    let t = Time::new(hour, minute.unwrap_or(0), 0, 0).ok()?;
    Some((t, rest, half.is_some()))
}

/// `s` after `word`, when it starts with that whole word.
fn strip_word<'a>(s: &'a str, word: &str) -> Option<&'a str> {
    let head = s.get(..word.len())?;
    let rest = &s[word.len()..];
    (head.eq_ignore_ascii_case(word) && !rest.starts_with(char::is_alphanumeric)).then_some(rest)
}

fn shown(z: &ZonedDateTime, twelve: bool) -> String {
    clock_text(z.hour() as u32 * 60 + z.minute() as u32, twelve)
}

/// `minute` of the day as a time: `15:30`, or `3:30 pm` when `twelve`.
pub(super) fn clock_text(minute: u32, twelve: bool) -> String {
    let (h, m) = (minute / 60, minute % 60);
    if !twelve {
        return format!("{h:02}:{m:02}");
    }
    let half = if h < 12 { "am" } else { "pm" };
    let h = if h.is_multiple_of(12) { 12 } else { h % 12 };
    if m == 0 {
        format!("{h} {half}")
    } else {
        format!("{h}:{m:02} {half}")
    }
}

/// `15:00 in London is 00:00 in Tokyo, the next day`.
fn row(at: &ZonedDateTime, from: &str, to: &TimeZone, to_name: &str, twelve: bool) -> Row {
    let there = at.with_time_zone(to.clone());
    let day = match there.date().cmp(&at.date()) {
        std::cmp::Ordering::Greater => ", the next day",
        std::cmp::Ordering::Less => ", the day before",
        std::cmp::Ordering::Equal => "",
    };
    let time = shown(&there, twelve);
    Row {
        title: format!("{time} {to_name}{day}"),
        subtitle: format!("{} {from}", shown(at, twelve)),
        copy: time,
    }
}

/// `t` today in `zone`.
fn today(t: Time, zone: &TimeZone, now: Timestamp) -> Option<ZonedDateTime> {
    now.to_zoned_datetime(zone.clone())
        .date()
        .to_datetime(t)
        .to_zoned_datetime(zone.clone())
        .ok()
}

/// Now in one place.
fn now_there(s: &Spot, place: &Place) -> Answer {
    let here = place.now.to_zoned_datetime(place.zone.clone());
    let r = row(&here, "here now", &s.zone, &named(s), place.twelve);
    Answer {
        rows: vec![r],
        asked: true,
    }
}

fn named(s: &Spot) -> String {
    format!("in {}", s.name)
}

pub(super) fn answer(q: &str, place: &Place) -> Option<Answer> {
    let lower = q.to_lowercase();
    // `time in Tokyo`, `what time is it in Tokyo`, `Tokyo time`
    for ask in [
        "what time is it in ",
        "the time in ",
        "time in ",
        "time now in ",
        "now in ",
    ] {
        if let Some(rest) = lower.strip_prefix(ask) {
            return spot(rest).map(|s| now_there(&s, place));
        }
    }
    if let Some(rest) = lower.strip_suffix(" time") {
        return spot(rest).map(|s| now_there(&s, place));
    }
    let (t, rest, twelve) = clock(q)?;
    let twelve = twelve || place.twelve;
    let rest = rest.trim();
    if rest.is_empty() {
        return None;
    }
    let one = |r: Row| {
        Some(Answer {
            rows: vec![r],
            asked: true,
        })
    };
    // `3pm London in Tokyo`, `3pm in London to Tokyo`
    for (a, b) in splits(rest) {
        let from = a.strip_prefix("in ").unwrap_or(a);
        if let (Some(from), Some(to)) = (spot(from), spot(b)) {
            let at = today(t, &from.zone, place.now)?;
            return one(row(&at, &named(&from), &to.zone, &named(&to), twelve));
        }
    }
    // `3pm to Tokyo`: from here. `3pm in Tokyo` could be either, so both are shown.
    if let Some(s) = strip_word(rest, "to").and_then(spot) {
        let at = today(t, &place.zone, place.now)?;
        return one(row(&at, "here", &s.zone, &named(&s), twelve));
    }
    let (s, both) = match strip_word(rest, "in").and_then(spot) {
        Some(s) => (s, true),
        None => (spot(rest)?, false),
    };
    let there = today(t, &s.zone, place.now)?;
    let mut rows = vec![row(&there, &named(&s), &place.zone, "here", twelve)];
    if both {
        let here = today(t, &place.zone, place.now)?;
        rows.push(row(&here, "here", &s.zone, &named(&s), twelve));
    }
    Some(Answer { rows, asked: true })
}
