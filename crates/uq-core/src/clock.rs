//! Wall-clock helpers on jiff (uQ's one date and time library; chrono is unmaintained).

use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

/// Seconds since the Unix epoch, now.
pub fn now_secs() -> i64 {
    Timestamp::now().as_second()
}

/// Now, in the system's time zone (`/etc/localtime`, or `TZ`).
pub fn local_now() -> ZonedDateTime {
    ZonedDateTime::now()
}

/// `secs` since the epoch in the system's time zone; `None` when out of range.
pub fn local(secs: i64) -> Option<ZonedDateTime> {
    Some(
        Timestamp::from_second(secs)
            .ok()?
            .to_zoned_datetime(TimeZone::system()),
    )
}

/// `secs` formatted with `fmt` (strftime) in local time, or the plain number when out of range.
pub fn local_fmt(secs: i64, fmt: &str) -> String {
    local(secs).map_or_else(|| secs.to_string(), |z| z.strftime(fmt).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_in_local_time_and_falls_back_to_the_number() {
        let z = local(0).unwrap();
        assert_eq!(z.timestamp().as_second(), 0);
        assert_eq!(local_fmt(i64::MAX, "%Y"), i64::MAX.to_string());
        assert!(now_secs() > 1_700_000_000);
    }
}
