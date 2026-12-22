use super::*;
use jiff::civil::date;

fn london() -> TimeZone {
    TimeZone::get("Europe/London").unwrap()
}

fn cal(body: &str) -> String {
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{body}END:VCALENDAR\r\n").replace("\r\n", "\n")
}

fn event(body: &str) -> String {
    cal(&format!(
        "BEGIN:VEVENT\nUID:a\nSUMMARY:X\n{body}\nEND:VEVENT\n"
    ))
}

/// The first days of the events in 2026.
fn days(text: &str) -> Vec<String> {
    let c = read(text, date(2026, 1, 1), date(2026, 12, 31), &london()).unwrap();
    c.events
        .into_iter()
        .map(|e| e.from[5..].to_string())
        .collect()
}

fn repeats(start: &str, rule: &str) -> Vec<String> {
    days(&event(&format!("DTSTART;VALUE=DATE:{start}\nRRULE:{rule}")))
}

#[test]
fn reads_a_timed_event_in_its_zone() {
    let text = cal(
        "X-WR-CALNAME:Work\nBEGIN:VEVENT\nUID:1\nSUMMARY:Stand-up\\, the\n  long one\n\
         LOCATION:Room 2\nDTSTART;TZID=\"America/New_York\":20260702T090000\n\
         DTEND;TZID=America/New_York:20260702T093000\nBEGIN:VALARM\nTRIGGER:-PT15M\n\
         SUMMARY:not this\nEND:VALARM\nEND:VEVENT\n",
    );
    let c = read(&text, date(2026, 7, 1), date(2026, 7, 31), &london()).unwrap();
    assert_eq!(c.name.as_deref(), Some("Work"));
    let e = &c.events[0];
    assert_eq!(
        (e.title.as_str(), e.place.as_str()),
        ("Stand-up, the long one", "Room 2")
    );
    assert_eq!(
        (e.from.as_str(), e.to.as_str()),
        ("2026-07-02", "2026-07-02")
    );
    // 09:00 in New York is 13:00 UTC in July.
    assert_eq!(e.start, 1_782_997_200);
    assert_eq!(e.end - e.start, 1800);
    assert!(!e.all_day);
    assert_eq!(
        read("<html>", date(2026, 7, 1), date(2026, 7, 2), &london()),
        None
    );
}

#[test]
fn all_day_events_end_the_day_before_their_end() {
    let text = event("DTSTART;VALUE=DATE:20261224\nDTEND;VALUE=DATE:20261227");
    let c = read(&text, date(2026, 12, 26), date(2026, 12, 31), &london()).unwrap();
    assert_eq!(c.events[0].from, "2026-12-24");
    assert_eq!(c.events[0].to, "2026-12-26");
    assert!(c.events[0].all_day);
    let none = read(&text, date(2026, 12, 27), date(2026, 12, 31), &london()).unwrap();
    assert!(none.events.is_empty());
}

#[test]
fn zones_by_windows_name_prefix_or_none() {
    let at = |zone: &str| {
        let text = event(&format!("DTSTART{zone}:20260702T120000"));
        read(&text, date(2026, 7, 1), date(2026, 7, 3), &london())
            .unwrap()
            .events[0]
            .start
    };
    let noon_utc = 1_782_993_600;
    assert_eq!(at(";TZID=Eastern Standard Time"), noon_utc + 4 * 3600);
    assert_eq!(
        at(";TZID=/x.org/20200101/Europe/Paris"),
        noon_utc - 2 * 3600
    );
    assert_eq!(at(";TZID=Nowhere"), noon_utc - 3600);
    assert_eq!(at(""), noon_utc - 3600);
}

#[test]
fn repeats_by_day_week_month_and_year() {
    assert_eq!(
        repeats("20261220", "FREQ=DAILY;INTERVAL=5"),
        ["12-20", "12-25", "12-30"]
    );
    assert_eq!(
        repeats("20261201", "FREQ=DAILY;COUNT=2"),
        ["12-01", "12-02"]
    );
    // A Tuesday; Mondays and Thursdays every other week.
    assert_eq!(
        repeats("20261201", "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,TH;COUNT=4"),
        ["12-01", "12-03", "12-14", "12-17"]
    );
    assert_eq!(
        repeats("20260131", "FREQ=MONTHLY;UNTIL=20260601"),
        ["01-31", "03-31", "05-31"]
    );
    assert_eq!(
        repeats("20261012", "FREQ=MONTHLY;BYDAY=2MO"),
        ["10-12", "11-09", "12-14"]
    );
    assert_eq!(
        repeats("20261030", "FREQ=MONTHLY;BYDAY=-1FR"),
        ["10-30", "11-27", "12-25"]
    );
    assert_eq!(
        repeats("20261130", "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1"),
        ["11-30", "12-31"]
    );
    assert_eq!(repeats("19480704", "FREQ=YEARLY"), ["07-04"]);
    // Thanksgiving.
    assert_eq!(
        repeats("20201126", "FREQ=YEARLY;BYMONTH=11;BYDAY=4TH"),
        ["11-26"]
    );
    assert_eq!(repeats("20240229", "FREQ=YEARLY"), Vec::<String>::new());
    assert_eq!(repeats("20261201", "FREQ=SECONDLY"), ["12-01"]);
}

#[test]
fn an_old_daily_event_still_shows() {
    assert_eq!(repeats("20000101", "FREQ=DAILY").len(), 365);
}

#[test]
fn a_repeating_time_keeps_to_the_clock_through_summer_time() {
    let text = event("DTSTART;TZID=Europe/London:20260326T090000\nRRULE:FREQ=DAILY;COUNT=5");
    let c = read(&text, date(2026, 3, 1), date(2026, 4, 30), &london()).unwrap();
    let gaps: Vec<i64> = c
        .events
        .windows(2)
        .map(|w| w[1].start - w[0].start)
        .collect();
    assert_eq!(gaps, [86400, 86400, 86400 - 3600, 86400]);
}

#[test]
fn single_occurrences_are_dropped_moved_and_cancelled() {
    let text = cal(
        "BEGIN:VEVENT\nUID:a\nSUMMARY:Class\nDTSTART;TZID=Europe/London:20261201T180000\n\
         RRULE:FREQ=DAILY;UNTIL=20261205T180000Z\n\
         EXDATE;TZID=Europe/London:20261202T180000\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:a\nSUMMARY:Class (moved)\nRECURRENCE-ID:20261203T180000Z\n\
         DTSTART:20261210T190000Z\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:a\nSUMMARY:Class\nRECURRENCE-ID:20261204T180000Z\n\
         DTSTART:20261204T180000Z\nSTATUS:CANCELLED\nEND:VEVENT\n",
    );
    assert_eq!(days(&text), ["12-01", "12-05", "12-10"]);
}

#[test]
fn nonsense_never_panics() {
    for body in [
        "DTSTART:2026",
        "DTSTART:99999999T999999",
        "DTSTART:20261201\nDURATION:P99999999999999999999D",
        "DTSTART:20261201\nDTEND:19000101",
        "DTSTART:20261201\nRRULE:FREQ=DAILY;INTERVAL=0;COUNT=0",
        "DTSTART:20261201\nRRULE:FREQ=MONTHLY;BYDAY=9XX,é;BYMONTHDAY=99,-99",
        "DTSTART:é0261201",
        "RRULE",
    ] {
        days(&event(body));
    }
}
