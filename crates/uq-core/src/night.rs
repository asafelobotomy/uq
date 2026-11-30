//! When the night light is on: `[night]` (see [`NightLight`]) resolved against the clock and,
//! for sunset to sunrise, the weather location.

use crate::schedule::{self, Schedule};
use crate::settings::{Location, NightLight, NightSchedule};
use crate::theme::Variant;
use chrono::{DateTime, TimeZone};

/// What decides the hours: `None` when the clock doesn't (off, or on all day).
fn hours(n: &NightLight, place: Option<&Location>) -> Option<Schedule> {
    if !n.enabled || n.schedule == NightSchedule::Always {
        return None;
    }
    if n.schedule == NightSchedule::Sun
        && let Some(p) = place
    {
        let sun = Schedule::Sun {
            lat: p.lat,
            lon: p.lon,
        };
        if sun.validate().is_ok() {
            return Some(sun);
        }
    }
    // The night light is on while the theme schedule would be dark.
    let (from, to) = n.hours()?;
    (from != to).then_some(Schedule::Fixed {
        light_at: to,
        dark_at: from,
    })
}

/// The colour temperature the screen should have at `now`: `None` is no change to the colours.
pub fn temperature_at<Tz: TimeZone>(
    n: &NightLight,
    place: Option<&Location>,
    now: &DateTime<Tz>,
) -> Option<u16> {
    if !n.enabled {
        return None;
    }
    if n.schedule == NightSchedule::Always {
        return Some(n.temperature);
    }
    let s = hours(n, place)?;
    (schedule::variant_at(&s, now) == Some(Variant::Dark)).then_some(n.temperature)
}

/// The next time [`temperature_at`] may change; `None` when only a settings change can.
pub fn next_change<Tz: TimeZone>(
    n: &NightLight,
    place: Option<&Location>,
    now: &DateTime<Tz>,
) -> Option<DateTime<Tz>> {
    schedule::next_event(&hours(n, place)?, now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use chrono_tz::Europe::London;

    fn on(schedule: NightSchedule) -> NightLight {
        NightLight {
            enabled: true,
            schedule,
            ..NightLight::default()
        }
    }

    fn at(h: u32, m: u32) -> DateTime<chrono_tz::Tz> {
        London.with_ymd_and_hms(2027, 1, 10, h, m, 0).unwrap()
    }

    #[test]
    fn off_never_warms_the_screen() {
        let n = NightLight::default();
        assert_eq!(temperature_at(&n, None, &at(23, 0)), None);
        assert_eq!(next_change(&n, None, &at(23, 0)), None);
    }

    #[test]
    fn always_is_on_all_day_with_nothing_to_wait_for() {
        let n = on(NightSchedule::Always);
        assert_eq!(temperature_at(&n, None, &at(12, 0)), Some(4000));
        assert_eq!(next_change(&n, None, &at(12, 0)), None);
    }

    #[test]
    fn custom_hours_wrap_midnight() {
        let n = on(NightSchedule::Custom);
        assert_eq!(temperature_at(&n, None, &at(19, 59)), None);
        assert_eq!(temperature_at(&n, None, &at(20, 0)), Some(4000));
        assert_eq!(temperature_at(&n, None, &at(5, 59)), Some(4000));
        assert_eq!(temperature_at(&n, None, &at(6, 0)), None);
        assert_eq!(next_change(&n, None, &at(12, 0)), Some(at(20, 0)));
    }

    #[test]
    fn sun_follows_the_place_and_falls_back_to_the_hours() {
        let n = on(NightSchedule::Sun);
        let london = Location {
            name: "London".into(),
            lat: 51.5,
            lon: -0.13,
        };
        // January in London: dark by 17:00, long before the custom 20:00.
        assert_eq!(temperature_at(&n, Some(&london), &at(17, 0)), Some(4000));
        assert_eq!(temperature_at(&n, Some(&london), &at(12, 0)), None);
        assert_eq!(temperature_at(&n, None, &at(17, 0)), None);
        assert_eq!(temperature_at(&n, None, &at(21, 0)), Some(4000));
    }

    #[test]
    fn the_same_start_and_end_is_never_on() {
        let n = NightLight {
            from: "20:00".into(),
            to: "20:00".into(),
            ..on(NightSchedule::Custom)
        };
        assert_eq!(temperature_at(&n, None, &at(21, 0)), None);
        assert_eq!(next_change(&n, None, &at(21, 0)), None);
    }
}
