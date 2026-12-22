//! Subscribed calendars (iCalendar, RFC 5545): what happens between two days. Pure; the bridge
//! fetches the files and the clock's popup shows the events. Reads what Google, Outlook, iCloud,
//! Nextcloud and holiday calendars write: folded lines, zones by IANA or Windows name, all-day
//! events, repeating ones (`repeat.rs`), and single occurrences that were moved or cancelled.

use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};
use serde::Serialize;
use std::collections::HashSet;

mod repeat;
mod zone;

/// The most events one calendar gives.
pub const MAX_EVENTS: usize = 1000;
pub const MAX_TITLE: usize = 200;

/// One thing on the calendar, in the reader's own time zone.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Event {
    pub title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub place: String,
    /// The first and last day it touches, `2026-12-24`.
    pub from: String,
    pub to: String,
    /// Unix seconds; both the start of the day for an all-day event.
    pub start: i64,
    pub end: i64,
    pub all_day: bool,
}

/// A calendar's name for itself, and its events.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Calendar {
    pub name: Option<String>,
    pub events: Vec<Event>,
}

/// A moment as the file gives it: a day, or a time in a zone.
#[derive(Debug, Clone, PartialEq)]
enum When {
    Day(Date),
    Time(DateTime, TimeZone),
}

impl When {
    fn civil(&self) -> DateTime {
        match self {
            When::Day(d) => d.to_datetime(jiff::civil::Time::midnight()),
            When::Time(t, _) => *t,
        }
    }

    /// The same clock time on another day.
    fn on(&self, date: Date) -> When {
        match self {
            When::Day(_) => When::Day(date),
            When::Time(t, z) => When::Time(date.to_datetime(t.time()), z.clone()),
        }
    }

    /// Unix seconds; a day starts at midnight in `here`.
    fn instant(&self, here: &TimeZone) -> Option<i64> {
        let zone = match self {
            When::Day(_) => here,
            When::Time(_, z) => z,
        };
        let at = self.civil().to_zoned_datetime(zone.clone()).ok()?;
        Some(at.timestamp().as_second())
    }
}

/// One `VEVENT` as it is written.
#[derive(Debug, Default)]
struct Raw {
    uid: String,
    title: String,
    place: String,
    start: Option<When>,
    end: Option<When>,
    seconds: Option<i64>,
    rule: Option<String>,
    more: Vec<When>,
    except: Vec<When>,
    instead_of: Option<When>,
    cancelled: bool,
}

/// `NAME;PARAM=VALUE;…:VALUE`.
struct Line<'a> {
    name: String,
    params: Vec<(String, &'a str)>,
    value: &'a str,
}

fn line(text: &str) -> Option<Line<'_>> {
    let mut quoted = false;
    let colon = text.find(|c| {
        quoted ^= c == '"';
        c == ':' && !quoted
    })?;
    let mut parts = text[..colon].split(';');
    let name = parts.next()?.to_ascii_uppercase();
    let params = parts
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.to_ascii_uppercase(), v.trim_matches('"')))
        .collect();
    Some(Line {
        name,
        params,
        value: text[colon + 1..].trim_end(),
    })
}

impl Line<'_> {
    fn param(&self, name: &str) -> Option<&str> {
        self.params.iter().find(|p| p.0 == name).map(|p| p.1)
    }

    /// The moments in the value (`EXDATE` lists several).
    fn whens(&self, here: &TimeZone) -> Vec<When> {
        let zone = self
            .param("TZID")
            .and_then(zone::named)
            .unwrap_or_else(|| here.clone());
        self.value
            .split(',')
            .filter_map(|v| when(v, &zone))
            .collect()
    }
}

/// `20261224`, `20261224T183000` in `zone`, or `20261224T183000Z`.
fn when(v: &str, zone: &TimeZone) -> Option<When> {
    let v = v.trim();
    let digits = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| s.parse::<i16>().ok())
            .flatten()
    };
    let small = |s: Option<&str>| s.and_then(digits).and_then(|n| i8::try_from(n).ok());
    let date = Date::new(
        digits(v.get(..4)?)?,
        small(v.get(4..6))?,
        small(v.get(6..8))?,
    )
    .ok()?;
    let Some(time) = v.get(8..).filter(|t| !t.is_empty()) else {
        return Some(When::Day(date));
    };
    let time = time.strip_prefix('T')?;
    // A leap second would be 60.
    let second = small(time.get(4..6)).unwrap_or(0).min(59);
    let at = date
        .at(small(time.get(..2))?, small(time.get(2..4))?, 0, 0)
        .checked_add(i64::from(second).seconds())
        .ok()?;
    let zone = if time.ends_with('Z') {
        TimeZone::UTC
    } else {
        zone.clone()
    };
    Some(When::Time(at, zone))
}

/// `PT1H30M`, `P1D`, `P2W` in seconds.
fn duration(v: &str) -> Option<i64> {
    let v = v.trim().trim_start_matches('+').strip_prefix('P')?;
    let mut total: i64 = 0;
    let mut n = String::new();
    for c in v.chars() {
        let unit = match c {
            'T' => continue,
            '0'..='9' => {
                n.push(c);
                continue;
            }
            'W' => 7 * 86400,
            'D' => 86400,
            'H' => 3600,
            'M' => 60,
            'S' => 1,
            _ => return None,
        };
        total = total.checked_add(n.parse::<i64>().ok()?.checked_mul(unit)?)?;
        n.clear();
    }
    Some(total)
}

/// Escapes (`\,`, `\n`) undone, on one line.
fn plain(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n' | 'N') => out.push(' '),
                Some(other) => out.push(other),
                None => {}
            },
            c => out.push(c),
        }
    }
    crate::settings::clean_text(out.trim(), MAX_TITLE)
}

/// The events of `text` that touch the days `first` to `last`, by when they start. None when it
/// isn't a calendar.
pub fn read(text: &str, first: Date, last: Date, here: &TimeZone) -> Option<Calendar> {
    // A line that starts with a space goes on from the one before it.
    let text = text
        .replace("\r\n", "\n")
        .replace("\n ", "")
        .replace("\n\t", "");
    let mut lines = text.lines().map(|l| l.trim_start_matches('\u{feff}'));
    if !lines
        .by_ref()
        .find(|l| !l.trim().is_empty())?
        .trim()
        .eq_ignore_ascii_case("BEGIN:VCALENDAR")
    {
        return None;
    }
    let mut out = Calendar::default();
    let mut raws: Vec<Raw> = Vec::new();
    // The blocks we are in: an alarm inside an event has its own TRIGGER and DESCRIPTION.
    let mut inside: Vec<String> = Vec::new();
    let mut now = Raw::default();
    for l in lines.filter_map(line) {
        match l.name.as_str() {
            "BEGIN" => {
                inside.push(l.value.to_ascii_uppercase());
                if inside.len() == 1 && inside[0] == "VEVENT" {
                    now = Raw::default();
                }
                continue;
            }
            "END" => {
                let was = inside.pop();
                if inside.is_empty() && was.as_deref() == Some("VEVENT") {
                    raws.push(std::mem::take(&mut now));
                }
                continue;
            }
            _ => {}
        }
        match (inside.len(), inside.first().map(String::as_str)) {
            (0, _) if l.name == "X-WR-CALNAME" || l.name == "NAME" => {
                out.name = Some(plain(l.value)).filter(|n| !n.is_empty());
            }
            (1, Some("VEVENT")) => field(&mut now, &l, here),
            _ => {}
        }
    }
    out.events = events(&raws, first, last, here);
    Some(out)
}

fn field(e: &mut Raw, l: &Line<'_>, here: &TimeZone) {
    match l.name.as_str() {
        "UID" => e.uid = l.value.to_string(),
        "SUMMARY" => e.title = plain(l.value),
        "LOCATION" => e.place = plain(l.value),
        "DTSTART" => e.start = l.whens(here).into_iter().next(),
        "DTEND" => e.end = l.whens(here).into_iter().next(),
        "DURATION" => e.seconds = duration(l.value),
        "RRULE" => e.rule = Some(l.value.to_string()),
        "RDATE" => e.more.extend(l.whens(here)),
        "EXDATE" => e.except.extend(l.whens(here)),
        "RECURRENCE-ID" => e.instead_of = l.whens(here).into_iter().next(),
        "STATUS" => e.cancelled = l.value.eq_ignore_ascii_case("CANCELLED"),
        _ => {}
    }
}

fn events(raws: &[Raw], first: Date, last: Date, here: &TimeZone) -> Vec<Event> {
    // Occurrences written out by themselves: the series leaves them out.
    let moved: HashSet<(&str, i64)> = raws
        .iter()
        .filter_map(|r| Some((r.uid.as_str(), r.instead_of.as_ref()?.instant(here)?)))
        .collect();
    let mut out = Vec::new();
    for r in raws.iter().filter(|r| !r.cancelled) {
        let Some(start) = &r.start else { continue };
        let except: HashSet<i64> = r.except.iter().filter_map(|w| w.instant(here)).collect();
        let mut starts = vec![start.clone()];
        if r.instead_of.is_none() {
            if let Some(rule) = &r.rule {
                // A day's slack each way for zones, and a long event that began before.
                let until = last.saturating_add(2.days());
                starts = repeat::days(rule, start, until, here)
                    .into_iter()
                    .map(|d| start.on(d))
                    .collect();
            }
            starts.extend(r.more.iter().cloned());
        }
        for s in starts {
            let Some(at) = s.instant(here) else { continue };
            if r.instead_of.is_none()
                && (except.contains(&at) || moved.contains(&(r.uid.as_str(), at)))
            {
                continue;
            }
            if let Some(e) = event(r, start, &s, at, here)
                && e.from.as_str() <= last.to_string().as_str()
                && e.to.as_str() >= first.to_string().as_str()
            {
                out.push(e);
            }
        }
    }
    out.sort_by(|a, b| (a.start, !a.all_day, &a.title).cmp(&(b.start, !b.all_day, &b.title)));
    out.dedup();
    out.truncate(MAX_EVENTS);
    out
}

/// The occurrence of `r` that starts at `s`, as long as the first one is.
fn event(r: &Raw, first: &When, s: &When, at: i64, here: &TimeZone) -> Option<Event> {
    let title = if r.title.is_empty() {
        "Busy".to_string()
    } else {
        r.title.clone()
    };
    let day = |secs: i64| {
        let z = Timestamp::from_second(secs)
            .ok()?
            .to_zoned_datetime(here.clone());
        Some(z.date())
    };
    let (from, to, end, all_day) = match s {
        When::Day(d) => {
            // The end is the day after the last one.
            let days = match (&r.end, r.seconds) {
                (Some(e), _) => (e.civil().date() - first.civil().date()).get_days().into(),
                (None, Some(s)) => s / 86400,
                (None, None) => 1,
            };
            let to = d.checked_add((days.max(1) - 1).days()).ok()?;
            (*d, to, at, true)
        }
        When::Time(..) => {
            let length = match (&r.end, r.seconds) {
                (Some(e), _) => e.instant(here)? - first.instant(here)?,
                (None, s) => s.unwrap_or(0),
            };
            let end = at.checked_add(length.max(0))?;
            // One that ends at midnight doesn't touch the next day.
            (day(at)?, day((end - 1).max(at))?, end, false)
        }
    };
    Some(Event {
        title,
        place: r.place.clone(),
        from: from.to_string(),
        to: to.to_string(),
        start: at,
        end,
        all_day,
    })
}

#[cfg(test)]
mod tests;
