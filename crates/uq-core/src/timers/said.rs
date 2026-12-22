//! Timers and alarms as they are typed: `timer 10 min tea`, `alarm 7:30 on weekdays`.

use super::{Ask, MAX_NAME, MAX_SECONDS};

const UNITS: [(&[&str], i64); 3] = [
    (&["s", "sec", "secs", "second", "seconds"], 1),
    (&["m", "min", "mins", "minute", "minutes"], 60),
    (&["h", "hr", "hrs", "hour", "hours"], 3600),
];

fn unit(s: &str) -> Option<i64> {
    UNITS
        .iter()
        .find(|(names, _)| names.contains(&s))
        .map(|u| u.1)
}

fn number(s: &str) -> Option<f64> {
    match s {
        "a" | "an" | "one" => Some(1.0),
        "half" => Some(0.5),
        _ => {
            let digits = s.chars().all(|c| c.is_ascii_digit() || c == '.');
            s.parse().ok().filter(|n: &f64| digits && n.is_finite())
        }
    }
}

/// The words of a name: what is left, without a leading "for" or "to".
fn name_of(words: &[&str]) -> String {
    let words = match words {
        ["for" | "to" | "called" | "named", rest @ ..] => rest,
        all => all,
    };
    let name = words.join(" ");
    let clean = crate::settings::clean_text(&name, MAX_NAME);
    let mut c = clean.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// The length at the start of `words`, and the words after it: `10 min`, `1h30m`, `1 hour 30`,
/// `5:00` (minutes and seconds), `10` (minutes).
fn length<'a>(words: &'a [&'a str]) -> Option<(i64, &'a [&'a str])> {
    let mut total = 0.0;
    let mut i = 0;
    let mut last_unit = 0;
    while let Some(w) = words.get(i) {
        let w = w.to_ascii_lowercase();
        if i > 0 && w == "and" {
            i += 1;
            continue;
        }
        if i == 0
            && let Some((m, s)) = w.split_once(':')
        {
            let (m, s): (i64, i64) = (m.parse().ok()?, s.parse().ok()?);
            return (s < 60).then_some((m * 60 + s, &words[1..]));
        }
        if let Some(n) = number(&w) {
            let next = words.get(i + 1).map(|u| u.to_ascii_lowercase());
            // "half an hour"
            let (next, more) = match next.as_deref() {
                Some("a" | "an") if w == "half" => {
                    (words.get(i + 2).map(|u| u.to_ascii_lowercase()), 1)
                }
                _ => (next, 0),
            };
            match next.as_deref().and_then(unit) {
                Some(u) => {
                    total += n * u as f64;
                    last_unit = u;
                    i += 2 + more;
                }
                // "1 hour 30", or a bare number of minutes. "a" and "one" alone are words.
                None if w.starts_with(|c: char| c.is_ascii_digit()) => {
                    total += n * if last_unit == 60 { 1.0 } else { 60.0 };
                    i += 1;
                    break;
                }
                None => break,
            }
            continue;
        }
        // "1h30m", "90s"
        let mut rest = w.as_str();
        let mut sum = 0.0;
        while !rest.is_empty() {
            let digits = rest.find(|c: char| !c.is_ascii_digit() && c != '.');
            let Some(at) = digits.filter(|at| *at > 0) else {
                break;
            };
            let end = rest[at..]
                .find(|c: char| c.is_ascii_digit())
                .map_or(rest.len(), |e| at + e);
            let (Some(n), Some(u)) = (number(&rest[..at]), unit(&rest[at..end])) else {
                break;
            };
            sum += n * u as f64;
            last_unit = u;
            rest = &rest[end..];
        }
        // "1h30": the minutes after an hour.
        if sum > 0.0
            && last_unit == 3600
            && let Some(n) = number(rest)
        {
            sum += n * 60.0;
            rest = "";
        }
        if sum == 0.0 || !rest.is_empty() {
            break;
        }
        total += sum;
        i += 1;
    }
    let seconds = total.round() as i64;
    (seconds > 0).then_some((seconds, &words[i..]))
}

/// `7`, `7:30`, `7.30`, `7pm`, `7:30pm`, `19:30`, and a separate `am`/`pm`.
fn time<'a>(words: &'a [&'a str]) -> Option<(u16, &'a [&'a str])> {
    let first = words.first()?.to_ascii_lowercase();
    match first.as_str() {
        "noon" => return Some((12 * 60, &words[1..])),
        "midnight" => return Some((0, &words[1..])),
        _ => {}
    }
    let mut used = 1;
    let (digits, mut half) = match first.strip_suffix("am") {
        Some(d) => (d, Some(0)),
        None => match first.strip_suffix("pm") {
            Some(d) => (d, Some(12)),
            None => (first.as_str(), None),
        },
    };
    if half.is_none() {
        half = match words.get(1).map(|w| w.to_ascii_lowercase()).as_deref() {
            Some("am") => Some(0),
            Some("pm") => Some(12),
            _ => None,
        };
        used += usize::from(half.is_some());
    }
    let (h, m) = digits.split_once([':', '.']).unwrap_or((digits, "00"));
    let ok = |s: &str| !s.is_empty() && s.len() <= 2 && s.bytes().all(|b| b.is_ascii_digit());
    if !ok(h) || !ok(m) || m.len() != 2 {
        return None;
    }
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    let h = match half {
        Some(add) if (1..=12).contains(&h) => h % 12 + add,
        Some(_) => return None,
        None => h,
    };
    (h < 24 && m < 60).then_some((h * 60 + m, &words[used..]))
}

const DAYS: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

/// One word as weekdays: `weekdays`, `daily`, `mondays`, `tue`.
fn days_word(w: &str) -> Option<Vec<u8>> {
    let w = w.trim_end_matches(',').to_ascii_lowercase();
    match w.as_str() {
        "weekdays" | "weekday" => return Some((1..=5).collect()),
        "weekends" | "weekend" => return Some(vec![6, 7]),
        "daily" | "everyday" | "day" => return Some((1..=7).collect()),
        _ => {}
    }
    let one = w.strip_suffix('s').filter(|d| d.len() > 4).unwrap_or(&w);
    let at = DAYS
        .iter()
        .position(|d| *d == one || (one.len() >= 3 && one.len() <= 5 && d.starts_with(one)))?;
    Some(vec![at as u8 + 1])
}

/// Take the weekdays out of `words`, wherever they are: "7:30 on weekdays wake up".
fn take_days<'a>(words: &[&'a str]) -> (Vec<u8>, Vec<&'a str>) {
    let mut days: Vec<u8> = Vec::new();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let lower = words[i].to_ascii_lowercase();
        let lead = matches!(lower.as_str(), "on" | "every" | "and");
        let at = i + usize::from(lead);
        // "and" joins days, and nothing else; "day" alone is a word ("day trip").
        let joins = lower != "and" || !days.is_empty();
        let found = words
            .get(at)
            .filter(|w| joins && (lower == "every" || !w.eq_ignore_ascii_case("day")))
            .and_then(|w| days_word(w));
        match found {
            Some(d) => {
                days.extend(d);
                i = at + 1;
            }
            None => {
                rest.push(words[i]);
                i += 1;
            }
        }
    }
    days.sort_unstable();
    days.dedup();
    (days, rest)
}

/// What `text` asks for: it starts with `timer` or `alarm` (or `set a timer for …`, `wake me
/// at …`). None when it isn't one, or names no time yet.
pub fn parse(text: &str) -> Option<Ask> {
    let mut words: Vec<&str> = text.split_whitespace().collect();
    if words.first().is_some_and(|w| w.eq_ignore_ascii_case("set")) {
        words.remove(0);
        if words.first().is_some_and(|w| matches!(*w, "a" | "an")) {
            words.remove(0);
        }
    }
    let kind = words.first()?.to_ascii_lowercase();
    // "10 minute timer", "10 min timer tea"
    if let Some((seconds, rest)) = length(&words)
        && rest
            .first()
            .is_some_and(|w| w.eq_ignore_ascii_case("timer"))
    {
        return timer(seconds, &rest[1..]);
    }
    let rest = match kind.as_str() {
        "timer" | "alarm" => &words[1..],
        "wake" if words.get(1).is_some_and(|w| w.eq_ignore_ascii_case("me")) => &words[2..],
        _ => return None,
    };
    let rest = match rest {
        ["for" | "of" | "at" | "in" | "up", rest @ ..] => match rest {
            ["at", rest @ ..] => rest,
            all => all,
        },
        all => all,
    };
    if kind == "timer" {
        let (seconds, rest) = length(rest)?;
        return timer(seconds, rest);
    }
    let (days, rest) = take_days(rest);
    let rest = match rest.as_slice() {
        ["at" | "for", rest @ ..] => rest,
        all => all,
    };
    let (minute, rest) = time(rest)?;
    Some(Ask::Alarm {
        minute,
        days,
        name: name_of(rest),
    })
}

fn timer(seconds: i64, name: &[&str]) -> Option<Ask> {
    (seconds <= MAX_SECONDS).then(|| Ask::Timer {
        seconds,
        name: name_of(name),
    })
}
