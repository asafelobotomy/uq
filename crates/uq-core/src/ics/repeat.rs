//! The days a repeating event falls on (`RRULE`): daily, weekly, monthly and yearly, every so
//! many, on named weekdays, month days or months, until a day or a number of times. The parts
//! nobody's calendar app writes (by hour, by week number, by day of the year) are ignored.

use super::{When, when};
use jiff::ToSpan;
use jiff::civil::{Date, Weekday};
use jiff::tz::TimeZone;

/// The most periods looked at: a daily event for over a hundred years.
const MAX_PERIODS: i64 = 40_000;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Every {
    Day,
    Week,
    Month,
    Year,
}

struct Rule {
    every: Every,
    interval: i64,
    count: Option<usize>,
    until: Option<When>,
    /// `2MO`, `-1FR`, `TU`: which one in the month (0 for each), and the weekday.
    weekdays: Vec<(i8, Weekday)>,
    month_days: Vec<i8>,
    months: Vec<i8>,
    /// Which of a period's days: 1 the first, -1 the last.
    places: Vec<i32>,
    week_start: Weekday,
}

fn weekday(s: &str) -> Option<Weekday> {
    Some(match s {
        "MO" => Weekday::Monday,
        "TU" => Weekday::Tuesday,
        "WE" => Weekday::Wednesday,
        "TH" => Weekday::Thursday,
        "FR" => Weekday::Friday,
        "SA" => Weekday::Saturday,
        "SU" => Weekday::Sunday,
        _ => return None,
    })
}

fn numbers<T: std::str::FromStr>(v: &str) -> Vec<T> {
    v.split(',').filter_map(|n| n.trim().parse().ok()).collect()
}

fn parse(text: &str) -> Option<Rule> {
    let text = text.to_ascii_uppercase();
    let get = |name: &str| {
        text.split(';')
            .filter_map(|p| p.split_once('='))
            .find(|p| p.0.trim() == name)
            .map(|p| p.1.trim())
    };
    let every = match get("FREQ")? {
        "DAILY" => Every::Day,
        "WEEKLY" => Every::Week,
        "MONTHLY" => Every::Month,
        "YEARLY" => Every::Year,
        _ => return None,
    };
    let weekdays = get("BYDAY").unwrap_or_default().split(',').filter_map(|d| {
        let d = d.trim();
        let at = d.len().checked_sub(2)?;
        let nth = d.get(..at)?;
        let nth = if nth.is_empty() { 0 } else { nth.parse().ok()? };
        Some((nth, weekday(d.get(at..)?)?))
    });
    Some(Rule {
        every,
        interval: get("INTERVAL")
            .and_then(|n| n.parse().ok())
            .unwrap_or(1)
            .clamp(1, 1000),
        count: get("COUNT").and_then(|n| n.parse().ok()),
        until: get("UNTIL").and_then(|u| when(u, &TimeZone::UTC)),
        weekdays: weekdays.collect(),
        month_days: numbers(get("BYMONTHDAY").unwrap_or_default()),
        months: numbers(get("BYMONTH").unwrap_or_default()),
        places: numbers(get("BYSETPOS").unwrap_or_default()),
        week_start: get("WKST").and_then(weekday).unwrap_or(Weekday::Monday),
    })
}

impl Rule {
    fn month_ok(&self, d: Date) -> bool {
        self.months.is_empty() || self.months.contains(&d.month())
    }

    /// The rule's days in the month that starts on `month`.
    fn in_month(&self, month: Date, start: Date) -> Vec<Date> {
        let length = month.days_in_month();
        let day = |n: i8| {
            let n = if n < 0 { length + 1 + n } else { n };
            Date::new(month.year(), month.month(), n).ok()
        };
        if !self.month_days.is_empty() {
            let days = self.month_days.iter().filter_map(|n| day(*n));
            // "Friday the 13th" names both.
            return days
                .filter(|d| {
                    self.weekdays.is_empty() || self.weekdays.iter().any(|w| w.1 == d.weekday())
                })
                .collect();
        }
        if self.weekdays.is_empty() {
            // The 31st is left out of a month without one.
            return day(start.day()).into_iter().collect();
        }
        let mut out = Vec::new();
        for (nth, w) in &self.weekdays {
            if *nth == 0 {
                out.extend((1..=length).filter_map(day).filter(|d| d.weekday() == *w));
            } else {
                out.extend(month.nth_weekday_of_month(*nth, *w));
            }
        }
        out
    }

    /// The days of the `n`th period from `start`, in order.
    fn period(&self, start: Date, n: i64) -> Option<Vec<Date>> {
        let n = n * self.interval;
        let mut days = match self.every {
            Every::Day => {
                let d = start.checked_add(n.days()).ok()?;
                let named =
                    self.weekdays.is_empty() || self.weekdays.iter().any(|w| w.1 == d.weekday());
                let numbered = self.month_days.is_empty() || self.month_days.contains(&d.day());
                Vec::from_iter((named && numbered && self.month_ok(d)).then_some(d))
            }
            Every::Week => {
                let back = i64::from(self.week_start.until(start.weekday()));
                let week = start.checked_add((n * 7 - back).days()).ok()?;
                let named = |d: &Date| match self.weekdays.as_slice() {
                    [] => d.weekday() == start.weekday(),
                    all => all.iter().any(|w| w.1 == d.weekday()),
                };
                (0..7)
                    .filter_map(|i| week.checked_add(i.days()).ok())
                    .filter(|d| named(d) && self.month_ok(*d))
                    .collect()
            }
            Every::Month => {
                let month = start.first_of_month().checked_add(n.months()).ok()?;
                if self.month_ok(month) {
                    self.in_month(month, start)
                } else {
                    Vec::new()
                }
            }
            Every::Year => {
                let year = i16::try_from(i64::from(start.year()) + n).ok()?;
                let own = [start.month()];
                let months = if self.months.is_empty() {
                    &own[..]
                } else {
                    &self.months
                };
                let firsts = months.iter().filter_map(|m| Date::new(year, *m, 1).ok());
                firsts.flat_map(|m| self.in_month(m, start)).collect()
            }
        };
        days.sort_unstable();
        days.dedup();
        if self.places.is_empty() {
            return Some(days);
        }
        let len = days.len() as i32;
        let kept = days.iter().enumerate().filter(|(i, _)| {
            let i = *i as i32;
            self.places.iter().any(|p| *p == i + 1 || *p == i - len)
        });
        Some(kept.map(|(_, d)| *d).collect())
    }
}

/// The days from `start`'s on that the rule names, up to `last`. The first day always counts,
/// whether or not the rule names it; a rule that can't be read is just that day.
pub(super) fn days(rule: &str, start: &When, last: Date, here: &TimeZone) -> Vec<Date> {
    let first = start.civil().date();
    let Some(rule) = parse(rule) else {
        return vec![first];
    };
    let mut out = vec![first];
    let limit = rule.count.unwrap_or(usize::MAX);
    let until = rule.until.as_ref();
    let over = |d: Date| match until {
        None => false,
        Some(When::Day(u)) => d > *u,
        Some(u) => match (start, start.on(d).instant(here), u.instant(here)) {
            // An all-day event's UNTIL written as a time counts by its day.
            (When::Day(_), _, _) => d > u.civil().date(),
            (_, Some(at), Some(end)) => at > end,
            _ => true,
        },
    };
    for n in 0..MAX_PERIODS {
        let Some(days) = rule.period(first, n) else {
            break;
        };
        for d in days {
            if d <= first {
                continue;
            }
            if d > last || out.len() >= limit || over(d) {
                return out;
            }
            out.push(d);
        }
        // Periods with no day of their own (a 31st, a leap day) still end.
        if n % 64 == 0
            && let Some(at) = rule.starts(first, n)
            && at > last
        {
            break;
        }
    }
    out
}

impl Rule {
    /// About when the `n`th period starts.
    fn starts(&self, start: Date, n: i64) -> Option<Date> {
        let n = n * self.interval;
        let start = start.first_of_month();
        match self.every {
            Every::Day => start.checked_add(n.days()).ok(),
            Every::Week => start.checked_add((n * 7).days()).ok(),
            Every::Month => start.checked_add(n.months()).ok(),
            Every::Year => start.checked_add(n.years()).ok(),
        }
    }
}
