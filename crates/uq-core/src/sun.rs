//! Sunrise and sunset for a place and day: the NOAA sunrise equation, as the `sunrise` crate
//! (MIT, Copyright (c) 2018 Nathan Osman) computes it, at sea level. Kept here so uQ doesn't
//! pull chrono in for it.

use jiff::Timestamp;
use jiff::civil::Date;
use std::f64::consts::PI;

const J2000: f64 = 2_451_545.0;
const UNIX_EPOCH_JULIAN_DAY: f64 = 2_440_587.5;
const SECONDS_IN_A_DAY: f64 = 86_400.0;

/// A valid latitude and longitude, in degrees.
pub fn valid(lat: f64, lon: f64) -> bool {
    (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)
}

/// Sunrise (`morning`) or sunset on `date` at `lat`, `lon`; `None` on a polar day or night,
/// or for coordinates out of range.
pub fn event(lat: f64, lon: f64, date: Date, morning: bool) -> Option<Timestamp> {
    if !valid(lat, lon) {
        return None;
    }
    let noon = date
        .at(12, 0, 0, 0)
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .ok()?;
    let day = noon.timestamp().as_second() as f64 / SECONDS_IN_A_DAY + UNIX_EPOCH_JULIAN_DAY
        - lon / 360.0;
    let anomaly = (357.5291 + 0.985_600_28 * (day - J2000))
        .to_radians()
        .rem_euclid(2.0 * PI);
    let center =
        (1.9148 * anomaly.sin() + 0.02 * (2.0 * anomaly).sin() + 0.0003 * (3.0 * anomaly).sin())
            .to_radians();
    let perihelion = (102.930_05 + 0.317_952_6 * (day - J2000) / 36_525.0).to_radians();
    let longitude = (anomaly + center + perihelion % (2.0 * PI) + 3.0 * PI) % (2.0 * PI);
    let transit = day + (0.0053 * anomaly.sin() - 0.0069 * (2.0 * longitude).sin());
    let declination = (longitude.sin() * 0.39779).asin();
    let latitude = lat.to_radians();
    // The sun's centre 50 arc minutes below the horizon: refraction and its radius.
    let numerator = -(5f64.to_radians() / 6.0).sin() - latitude.sin() * declination.sin();
    let hour_angle = (numerator / (latitude.cos() * declination.cos())).acos();
    if hour_angle.is_nan() {
        return None;
    }
    let frac = if morning { -hour_angle } else { hour_angle } / (2.0 * PI);
    let secs = ((transit + frac - UNIX_EPOCH_JULIAN_DAY) * SECONDS_IN_A_DAY) as i64;
    Timestamp::from_second(secs).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn london_midsummer_matches_the_almanac() {
        // HM Nautical Almanac Office: 2027-06-21 London sunrise 03:43 UTC, sunset 20:21 UTC.
        let rise = event(51.5, -0.13, date(2027, 6, 21), true).unwrap();
        let set = event(51.5, -0.13, date(2027, 6, 21), false).unwrap();
        let at = |h: i64, m: i64| {
            date(2027, 6, 21)
                .at(h as i8, m as i8, 0, 0)
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .unwrap()
        };
        assert!(
            (rise.as_second() - at(3, 43).timestamp().as_second()).abs() <= 180,
            "{rise}"
        );
        assert!(
            (set.as_second() - at(20, 21).timestamp().as_second()).abs() <= 180,
            "{set}"
        );
    }

    #[test]
    fn polar_day_and_bad_coordinates_have_none() {
        assert_eq!(event(78.2, 15.6, date(2027, 6, 21), false), None);
        assert_eq!(event(91.0, 0.0, date(2027, 6, 21), true), None);
        assert!(!valid(f64::NAN, 0.0));
    }
}
