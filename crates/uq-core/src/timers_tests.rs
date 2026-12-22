use super::*;

fn at(s: &str) -> ZonedDateTime {
    format!("{s}[Europe/London]").parse().unwrap()
}

/// Tuesday.
fn now() -> ZonedDateTime {
    at("2026-12-22T09:00:00")
}

fn seconds(text: &str) -> Option<(i64, String)> {
    match parse(text)? {
        Ask::Timer { seconds, name } => Some((seconds, name)),
        Ask::Alarm { .. } => None,
    }
}

fn alarm(text: &str) -> Option<(String, Vec<u8>, String)> {
    match parse(text)? {
        Ask::Alarm { minute, days, name } => Some((time_text(minute), days, name)),
        Ask::Timer { .. } => None,
    }
}

#[test]
fn a_timer_is_read_as_people_write_it() {
    for (text, want, name) in [
        ("timer 10", 600, ""),
        ("timer 10 min tea", 600, "Tea"),
        ("timer 1h30m", 5400, ""),
        ("timer 1h30 for the roast", 5400, "The roast"),
        ("timer 1 hour 30 minutes", 5400, ""),
        ("timer 1 hour and 30", 5400, ""),
        ("Timer for 90s", 90, ""),
        ("timer 5:30 eggs", 330, "Eggs"),
        ("set a timer for half an hour", 1800, ""),
        ("timer 1.5 hours", 5400, ""),
        ("10 minute timer", 600, ""),
        ("25 min timer focus", 1500, "Focus"),
        ("timer an hour", 3600, ""),
    ] {
        assert_eq!(seconds(text), Some((want, name.into())), "{text}");
    }
    for text in [
        "timer",
        "timer tea",
        "timer 0",
        "timers",
        "timer 30 hours",
        "10 min",
        "timer 5:90",
    ] {
        assert_eq!(seconds(text), None, "{text}");
    }
}

#[test]
fn an_alarm_is_read_as_people_write_it() {
    let all = |t: &str, d: &[u8], n: &str| Some((t.to_string(), d.to_vec(), n.to_string()));
    for (text, want) in [
        ("alarm 7:30", all("07:30", &[], "")),
        ("alarm at 7pm dinner", all("19:00", &[], "Dinner")),
        ("alarm 7.30 am", all("07:30", &[], "")),
        ("alarm 12am", all("00:00", &[], "")),
        ("alarm 7:30 on weekdays", all("07:30", &[1, 2, 3, 4, 5], "")),
        (
            "alarm every day at 22:00 pills",
            all("22:00", &[1, 2, 3, 4, 5, 6, 7], "Pills"),
        ),
        (
            "alarm 8 mon, wed and fri gym",
            all("08:00", &[1, 3, 5], "Gym"),
        ),
        ("wake me at 6:45", all("06:45", &[], "")),
        ("wake me up at 6:45", all("06:45", &[], "")),
        ("set an alarm for noon", all("12:00", &[], "")),
        ("alarm 9 day trip", all("09:00", &[], "Day trip")),
    ] {
        assert_eq!(alarm(text), want, "{text}");
    }
    for text in [
        "alarm",
        "alarm 25:00",
        "alarm 7:5",
        "alarm soon",
        "alarm 13pm",
        "alarmed 7",
    ] {
        assert_eq!(alarm(text), None, "{text}");
    }
}

#[test]
fn an_alarm_rings_on_its_next_day() {
    let next = |m, d: &[u8]| {
        let t = next_alarm(m, d, &now()).unwrap();
        t.to_zoned_datetime(now().time_zone().clone())
            .strftime("%a %H:%M")
            .to_string()
    };
    assert_eq!(next(10 * 60, &[]), "Tue 10:00");
    assert_eq!(next(9 * 60, &[]), "Wed 09:00", "now is not next");
    assert_eq!(next(8 * 60, &[2]), "Tue 08:00", "a week from now");
    assert_eq!(next(8 * 60, &[6, 7]), "Sat 08:00");
}

#[test]
fn a_timer_pauses_rings_snoozes_and_ends() {
    let mut t = Timers::default();
    t.add(parse("timer 10 tea").unwrap(), &now()).unwrap();
    let start = now().timestamp().as_second();
    assert_eq!(t.next(), Some(start + 600));
    assert!(t.toggle("1", &at("2026-12-22T09:04:00")));
    assert_eq!((t.next(), t.all[0].paused), (None, Some(360)));
    assert!(t.toggle("1", &at("2026-12-22T09:30:00")));
    let rings = at("2026-12-22T09:36:00");
    assert_eq!(t.next(), Some(rings.timestamp().as_second()));
    assert_eq!(t.due(&at("2026-12-22T09:35:59")), (vec![], vec![]));
    assert_eq!(t.due(&rings).0[0].name, "Tea");
    assert_eq!(t.due(&rings).0.len(), 0, "rings once");
    assert!(t.stop("1", true, &rings));
    assert_eq!(t.next(), Some(rings.timestamp().as_second() + SNOOZE));
    t.due(&at("2026-12-22T09:41:00"));
    assert!(t.stop("1", false, &rings) && t.all.is_empty());
    assert!(!t.stop("1", false, &rings));
}

#[test]
fn an_alarm_that_has_rung_waits_for_its_next_day_or_turns_off() {
    let mut t = Timers::default();
    t.add(parse("alarm 9:30").unwrap(), &now()).unwrap();
    t.add(parse("alarm 9:30 weekdays").unwrap(), &now())
        .unwrap();
    let rings = at("2026-12-22T09:30:00");
    assert_eq!(t.due(&rings).0.len(), 2);
    t.stop("1", false, &rings);
    t.stop("2", false, &rings);
    assert!(t.all[0].off && !t.all[1].off);
    let next = at("2026-12-23T09:30:00").timestamp().as_second();
    assert_eq!(t.next(), Some(next));
    assert!(t.toggle("1", &rings) && !t.all[0].off);
    assert_eq!(t.all[0].at, next);
}

#[test]
fn one_missed_while_the_computer_was_off_does_not_ring_hours_late() {
    let mut t = Timers::default();
    t.add(parse("timer 10").unwrap(), &now()).unwrap();
    t.add(parse("alarm 9:30 weekdays").unwrap(), &now())
        .unwrap();
    let (rings, missed) = t.due(&at("2026-12-22T09:50:00"));
    assert_eq!((rings.len(), missed.len()), (2, 0), "still worth ringing");
    for id in ["1", "2"] {
        t.stop(id, false, &at("2026-12-22T09:50:00"));
    }
    t.add(parse("timer 10").unwrap(), &now()).unwrap();
    let (rings, missed) = t.due(&at("2026-12-22T18:00:00"));
    assert_eq!((rings.len(), missed.len()), (0, 1));
    assert_eq!(t.all.len(), 1, "the repeating alarm stays");
}

#[test]
fn the_file_round_trips_and_a_bad_one_is_none() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join(FILE);
    let mut t = Timers::default();
    t.add(parse("alarm 9:30 weekdays standup").unwrap(), &now())
        .unwrap();
    t.save(&f).unwrap();
    assert_eq!(Timers::load(&f), t);
    std::fs::write(&f, "{").unwrap();
    assert_eq!(Timers::load(&f), Timers::default());
    assert_eq!(length_text(5400), "1 hour 30 minutes");
    assert_eq!(length_text(61), "1 minute 1 second");
}
