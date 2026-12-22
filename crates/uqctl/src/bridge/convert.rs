//! look=see>do_'s Convert rows: units (`5 miles in km`, `6 ft 1 in to cm`), the time somewhere
//! else (`3pm London in Tokyo`, `time in Paris`) and money (`20 usd to gbp`).
//!
//! Units and times are worked out here with nothing sent anywhere. Money needs the day's
//! exchange rates (money.rs), which are only fetched when `privacy.currency_rates` is on; while
//! it is off, one row says so and opens that setting.
//!
//! A query that names what to convert to scores 1, so it leads the results. A lone amount
//! (`5 miles`) offers its usual conversions below whatever else matches.

use super::calc::ProviderItem;
use jiff::Timestamp;
use jiff::tz::TimeZone;

pub(crate) mod money;
mod units;
mod zones;

/// The provider's id, also its id in the look=see>do_ preferences.
pub(crate) const PROVIDER: &str = "convert";
pub(crate) const NAME: &str = "Convert";
/// The row that opens the exchange rate setting.
pub(crate) const RATES_ROW: &str = "rates-setting";
/// The row that sets a timer or an alarm.
pub(crate) const TIMER_ROW: &str = "timer";
const MAX_LEN: usize = 96;
const ICON: &str = "accessories-calculator";
/// A row whose target was named, and one that is only offered.
const ASKED: f64 = 1.0;
const OFFERED: f64 = 0.45;

/// One answer: what the row says and what Enter copies.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Row {
    pub title: String,
    pub subtitle: String,
    pub copy: String,
}

/// What the answer depends on besides the query.
pub(crate) struct Place {
    /// `GB` from `en_GB.UTF-8`; empty when the locale names no country.
    pub region: String,
    pub zone: TimeZone,
    pub now: Timestamp,
    /// Times are shown with am and pm (they also are when the query uses them).
    pub twelve: bool,
}

impl Place {
    pub(crate) fn here(twelve: bool) -> Place {
        let var = |names: &[&str]| {
            names
                .iter()
                .filter_map(|n| std::env::var(n).ok())
                .find(|v| !v.is_empty())
                .unwrap_or_default()
        };
        Place {
            region: region(&var(&["LC_ALL", "LC_MEASUREMENT", "LANG"])),
            zone: TimeZone::system(),
            now: Timestamp::now(),
            twelve,
        }
    }
}

fn region(locale: &str) -> String {
    locale
        .split(['.', '@'])
        .next()
        .and_then(|l| l.split_once('_'))
        .map(|(_, r)| r.to_ascii_uppercase())
        .unwrap_or_default()
}

/// What a query asks for: the rows, and whether it named what to convert to.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Answer {
    pub rows: Vec<Row>,
    pub asked: bool,
}

/// Unit and time answers for the query. Money is asked for separately ([`money::parse`]).
pub(crate) fn answer(query: &str, place: &Place) -> Option<Answer> {
    let q = clean(query)?;
    zones::answer(q, place).or_else(|| units::answer(q, &place.region))
}

/// The query without the words that only ask (`convert`, `what is`), or None when it can't be
/// a conversion.
pub(crate) fn clean(query: &str) -> Option<&str> {
    let mut q = query.trim();
    if q.is_empty() || q.len() > MAX_LEN || q.starts_with(['=', '>', ':', '/', '~']) {
        return None;
    }
    q = q.trim_end_matches(['?', '=']).trim_end();
    for ask in ["convert ", "what is ", "what's ", "whats ", "how much is "] {
        if q.get(..ask.len())
            .is_some_and(|h| h.eq_ignore_ascii_case(ask))
        {
            q = q[ask.len()..].trim_start();
            break;
        }
    }
    (!q.is_empty()).then_some(q)
}

/// The rows as the launcher shows them. Their ids are their positions, so [`copy_of`] can find
/// them again.
pub(crate) fn items(answer: &Answer) -> Vec<ProviderItem> {
    let score = if answer.asked { ASKED } else { OFFERED };
    answer
        .rows
        .iter()
        .enumerate()
        .map(|(i, r)| item(i.to_string(), &r.title, &r.subtitle, "copy", score))
        .collect()
}

/// The row that sets the timer or alarm `query` asks for (`timer 10 min tea`), which Enter
/// starts. Times in it are shown with am and pm when `twelve`.
pub(crate) fn timer_row(query: &str, twelve: bool) -> Option<ProviderItem> {
    use uq_core::timers::{self, Ask};
    let (title, name) = match timers::parse(query)? {
        Ask::Timer { seconds, name } => (
            format!("Start a timer for {}", timers::length_text(seconds)),
            name,
        ),
        Ask::Alarm { minute, days, name } => {
            let time = zones::clock_text(u32::from(minute), twelve);
            let again = match days.as_slice() {
                [] => "",
                [1, 2, 3, 4, 5] => " on weekdays",
                [6, 7] => " at weekends",
                d if d.len() == 7 => " every day",
                _ => " on the days you named",
            };
            (format!("Set an alarm for {time}{again}"), name)
        }
    };
    let mut row = item(TIMER_ROW.into(), &title, &name, "start", ASKED);
    row.icon = "chronometer".into();
    Some(row)
}

/// The row shown for a money query while exchange rates are switched off.
pub(crate) fn rates_off() -> ProviderItem {
    item(
        RATES_ROW.into(),
        "Exchange rates are switched off",
        "Enter opens the setting. uQ then asks the European Central Bank for them once a day.",
        "open",
        OFFERED,
    )
}

/// The row shown when the rates are wanted but never came.
pub(crate) fn rates_missing() -> ProviderItem {
    item(
        RATES_ROW.into(),
        "Couldn't get today's exchange rates",
        "Check the network and try again in a few minutes. Enter opens the setting.",
        "open",
        OFFERED,
    )
}

/// The value Enter copies for row `id` of the shown rows.
pub(crate) fn copy_of(rows: &[Row], id: &str) -> Option<String> {
    let i: usize = id.parse().ok()?;
    rows.get(i).map(|r| r.copy.clone())
}

fn item(id: String, title: &str, subtitle: &str, action: &str, score: f64) -> ProviderItem {
    ProviderItem {
        id,
        title: title.into(),
        subtitle: subtitle.into(),
        icon: ICON.into(),
        score,
        actions: vec![action.into()],
        pending: false,
    }
}

/// A plain decimal number at the start of `s` (`1,250.5`, `.5`, `-40`), and what follows it.
fn number(s: &str) -> Option<(f64, &str)> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    let sign = s.len() - digits.len();
    let end = digits
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
        .unwrap_or(digits.len());
    let text = &digits[..end];
    // A comma only groups thousands here: `1,250`, not `1,5`.
    let whole = text.split('.').next().unwrap_or("");
    let mut groups = whole.split(',');
    let first = groups.next().unwrap_or("");
    let grouped = whole.contains(',');
    if text.is_empty()
        || text.split('.').nth(1).is_some_and(|f| f.contains(','))
        || (grouped && (first.is_empty() || first.len() > 3 || groups.any(|g| g.len() != 3)))
    {
        return None;
    }
    let v: f64 = text.replace(',', "").parse().ok()?;
    let v = if sign == 1 { -v } else { v };
    v.is_finite().then_some((v, &digits[end..]))
}

/// The two sides of `… in …`, `… to …`, `… as …` or `… = …`: every place it could split, the
/// last first (`5 in in cm`).
fn splits(q: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    for sep in [" in ", " to ", " into ", " as ", " = ", " -> ", " → "] {
        let mut from = 0;
        while let Some(at) = q
            .get(from..)
            .and_then(|r| find_ci(r, sep))
            .map(|i| i + from)
        {
            let (a, b) = (q[..at].trim(), q[at + sep.len()..].trim());
            if !a.is_empty() && !b.is_empty() {
                out.push((at, a, b));
            }
            from = at + 1;
        }
    }
    out.sort_by_key(|(at, _, _)| std::cmp::Reverse(*at));
    out.into_iter().map(|(_, a, b)| (a, b)).collect()
}

/// `find` for an ASCII needle in any letter case. The needle starts with a space, so the
/// match is on a character boundary.
fn find_ci(hay: &str, needle: &str) -> Option<usize> {
    let n = needle.as_bytes();
    hay.as_bytes()
        .windows(n.len())
        .position(|w| w.eq_ignore_ascii_case(n))
}

/// Six significant digits, no trailing zeros; thousands grouped for reading.
fn show(v: f64) -> String {
    let plain = copy_number(v);
    let (sign, rest) = plain
        .strip_prefix('-')
        .map_or(("", plain.as_str()), |r| ("-", r));
    if rest.contains('e') {
        return plain;
    }
    let (whole, frac) = rest
        .split_once('.')
        .map_or((rest, None), |(w, f)| (w, Some(f)));
    let mut out = String::from(sign);
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(f) = frac {
        out.push('.');
        out.push_str(f);
    }
    out
}

/// The same number without the grouping, for the clipboard. Whole numbers stay whole.
fn copy_number(v: f64) -> String {
    let near = v.round();
    if near != 0.0 && (v - near).abs() <= near.abs() * 1e-12 && near.abs() < 1e15 {
        return format!("{near:.0}");
    }
    let r: f64 = format!("{v:.5e}").parse().unwrap_or(v);
    if r == 0.0 {
        "0".into()
    } else if (1e-6..1e15).contains(&r.abs()) {
        format!("{r}")
    } else {
        format!("{r:e}")
    }
}

#[cfg(test)]
#[path = "convert/tests.rs"]
mod tests;
