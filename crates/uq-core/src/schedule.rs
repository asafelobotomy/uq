//! Dark/light schedule: off, fixed local times, or sunrise/sunset at a location.

use crate::sun;
use crate::theme::Variant;
use jiff::civil::{Date, Time};
use jiff::tz::{AmbiguousOffset, TimeZone};
use jiff::{ToSpan, ZonedDateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum Schedule {
    #[default]
    Off,
    /// Light from `light_at` until `dark_at` (local time); the window may wrap midnight.
    Fixed { light_at: Time, dark_at: Time },
    /// Light from sunrise to sunset at this location.
    Sun { lat: f64, lon: f64 },
}

impl Schedule {
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Schedule::Off => Ok(()),
            Schedule::Fixed { light_at, dark_at } if light_at == dark_at => {
                Err("light and dark times must differ".into())
            }
            Schedule::Fixed { .. } => Ok(()),
            Schedule::Sun { lat, lon } if sun::valid(*lat, *lon) => Ok(()),
            Schedule::Sun { lat, lon } => Err(format!("invalid coordinates {lat}, {lon}")),
        }
    }
}

/// Resolve a local wall-clock time. A time inside a DST gap moves to the first instant that
/// exists; an ambiguous time (DST fold) takes the earlier instant.
fn resolve(tz: &TimeZone, date: Date, t: Time) -> Option<ZonedDateTime> {
    let mut dt = date.to_datetime(t);
    for _ in 0..=180 {
        let amb = tz.to_ambiguous_zoned_datetime(dt);
        match amb.offset() {
            AmbiguousOffset::Gap { .. } => dt = dt.checked_add(1.minute()).ok()?,
            _ => return amb.earlier().ok(),
        }
    }
    None
}

/// Transitions from the day before `now` to two days after, sorted by time.
fn events(s: &Schedule, now: &ZonedDateTime) -> Vec<(ZonedDateTime, Variant)> {
    let tz = now.time_zone();
    let today = now.date();
    let mut out = Vec::new();
    for offset in -1..=2 {
        let Ok(date) = today.checked_add(offset.days()) else {
            continue;
        };
        match s {
            Schedule::Off => {}
            Schedule::Fixed { light_at, dark_at } => {
                out.extend(resolve(tz, date, *light_at).map(|d| (d, Variant::Light)));
                out.extend(resolve(tz, date, *dark_at).map(|d| (d, Variant::Dark)));
            }
            Schedule::Sun { lat, lon } => {
                for (morning, v) in [(true, Variant::Light), (false, Variant::Dark)] {
                    out.extend(
                        sun::event(*lat, *lon, date, morning)
                            .map(|t| (t.to_zoned_datetime(tz.clone()), v)),
                    );
                }
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Polar day or night: no sunrise/sunset nearby, so the season decides.
fn polar_variant(lat: f64, month: i8) -> Variant {
    let northern_summer = (4..=9).contains(&month);
    if (lat >= 0.0) == northern_summer {
        Variant::Light
    } else {
        Variant::Dark
    }
}

/// The variant the schedule wants at `now`; `None` when the schedule is off.
pub fn variant_at(s: &Schedule, now: &ZonedDateTime) -> Option<Variant> {
    if *s == Schedule::Off {
        return None;
    }
    let last = events(s, now)
        .into_iter()
        .rev()
        .find(|(at, _)| at <= now)
        .map(|(_, v)| v);
    match (last, s) {
        (Some(v), _) => Some(v),
        (None, Schedule::Sun { lat, .. }) => Some(polar_variant(*lat, now.month())),
        (None, _) => None,
    }
}

/// The most recent scheduled transition at or before `now` (within the last day or so).
pub fn last_event(s: &Schedule, now: &ZonedDateTime) -> Option<(ZonedDateTime, Variant)> {
    events(s, now).into_iter().rev().find(|(at, _)| at <= now)
}

/// The next scheduled transition strictly after `now` (what `last_event` will return once that
/// time has come); `None` when the schedule is off or has none in the next two days.
pub fn next_event(s: &Schedule, now: &ZonedDateTime) -> Option<ZonedDateTime> {
    events(s, now)
        .into_iter()
        .find(|(at, _)| at > now)
        .map(|(at, _)| at)
}

/// The next time the schedule changes variant, and the variant it changes to.
pub fn next_transition(s: &Schedule, now: &ZonedDateTime) -> Option<(ZonedDateTime, Variant)> {
    let current = variant_at(s, now)?;
    events(s, now)
        .into_iter()
        .find(|(at, v)| at > now && *v != current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::{date, time};

    fn hm(h: i8, m: i8) -> Time {
        time(h, m, 0, 0)
    }

    /// A wall-clock time in London.
    fn london(y: i16, mo: i8, d: i8, h: i8, mi: i8) -> ZonedDateTime {
        date(y, mo, d)
            .at(h, mi, 0, 0)
            .in_tz("Europe/London")
            .unwrap()
    }

    /// A time in UTC.
    fn utc(y: i16, mo: i8, d: i8, h: i8, mi: i8) -> ZonedDateTime {
        date(y, mo, d)
            .at(h, mi, 0, 0)
            .to_zoned_datetime(TimeZone::UTC)
            .unwrap()
    }

    fn fixed() -> Schedule {
        Schedule::Fixed {
            light_at: hm(7, 0),
            dark_at: hm(19, 0),
        }
    }

    #[test]
    fn off_has_no_variant_or_transition() {
        let now = utc(2027, 1, 1, 12, 0);
        assert_eq!(variant_at(&Schedule::Off, &now), None);
        assert_eq!(next_transition(&Schedule::Off, &now), None);
    }

    #[test]
    fn next_event_is_the_next_boundary() {
        let now = london(2027, 1, 10, 20, 0);
        let at = next_event(&fixed(), &now).unwrap();
        assert_eq!(at, london(2027, 1, 11, 7, 0));
        // Once it has come, it is the last event.
        assert_eq!(last_event(&fixed(), &at).map(|e| e.0), Some(at.clone()));
        // Exactly on a boundary: the one after.
        assert_eq!(next_event(&fixed(), &at), Some(london(2027, 1, 11, 19, 0)));
        assert_eq!(next_event(&Schedule::Off, &now), None);
    }

    #[test]
    fn fixed_before_light_is_dark() {
        let now = london(2027, 1, 10, 6, 59);
        assert_eq!(variant_at(&fixed(), &now), Some(Variant::Dark));
        let noon = london(2027, 1, 10, 12, 0);
        assert_eq!(variant_at(&fixed(), &noon), Some(Variant::Light));
    }

    #[test]
    fn fixed_next_transition_wraps_midnight() {
        let now = london(2027, 1, 10, 20, 0);
        let (at, v) = next_transition(&fixed(), &now).unwrap();
        assert_eq!(at, london(2027, 1, 11, 7, 0));
        assert_eq!(v, Variant::Light);
    }

    #[test]
    fn fixed_inverted_window_wraps() {
        // Light overnight (e.g. a night-shift user): light 22:00, dark 06:00.
        let s = Schedule::Fixed {
            light_at: hm(22, 0),
            dark_at: hm(6, 0),
        };
        let late = london(2027, 1, 10, 23, 0);
        assert_eq!(variant_at(&s, &late), Some(Variant::Light));
        let noon = london(2027, 1, 10, 12, 0);
        assert_eq!(variant_at(&s, &noon), Some(Variant::Dark));
    }

    #[test]
    fn fixed_handles_dst_gap() {
        // 2027-03-28: London clocks jump 01:00 GMT -> 02:00 BST, so 01:30 does not exist.
        let s = Schedule::Fixed {
            light_at: hm(1, 30),
            dark_at: hm(19, 0),
        };
        let now = london(2027, 3, 28, 0, 30);
        let (at, v) = next_transition(&s, &now).unwrap();
        assert_eq!(v, Variant::Light);
        assert_eq!(at.timestamp(), utc(2027, 3, 28, 1, 0).timestamp());
    }

    #[test]
    fn sun_london_midsummer() {
        let s = Schedule::Sun {
            lat: 51.5,
            lon: -0.13,
        };
        let noon = london(2027, 6, 21, 12, 0);
        assert_eq!(variant_at(&s, &noon), Some(Variant::Light));
        let (at, v) = next_transition(&s, &noon).unwrap();
        assert_eq!(v, Variant::Dark);
        let expected = london(2027, 6, 21, 21, 21);
        assert!(
            (at.timestamp().as_second() - expected.timestamp().as_second()).abs() <= 300,
            "sunset at {at}"
        );
    }

    #[test]
    fn sun_polar_day_is_constant_light() {
        // Svalbard (78°N) in midsummer: the sun never sets.
        let s = Schedule::Sun {
            lat: 78.2,
            lon: 15.6,
        };
        let now = utc(2027, 6, 21, 0, 0);
        assert_eq!(variant_at(&s, &now), Some(Variant::Light));
        assert_eq!(next_transition(&s, &now), None);
    }

    #[test]
    fn schedule_json_forms() {
        let s: Schedule =
            serde_json::from_str(r#"{"mode":"fixed","light_at":"07:00:00","dark_at":"19:30:00"}"#)
                .unwrap();
        assert_eq!(
            s,
            Schedule::Fixed {
                light_at: hm(7, 0),
                dark_at: hm(19, 30)
            }
        );
        let s: Schedule = serde_json::from_str(r#"{"mode":"sun","lat":51.5,"lon":-0.13}"#).unwrap();
        assert!(matches!(s, Schedule::Sun { .. }));
        assert_eq!(
            serde_json::from_str::<Schedule>(r#"{"mode":"off"}"#).unwrap(),
            Schedule::Off
        );
    }
}
