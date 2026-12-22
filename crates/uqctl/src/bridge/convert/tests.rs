use super::*;

/// 21 December 2026, 14:30 in London.
fn place(region: &str) -> Place {
    Place {
        region: region.into(),
        zone: jiff::tz::db().get("Europe/London").unwrap(),
        now: "2026-12-21T14:30:00Z".parse().unwrap(),
        twelve: false,
    }
}

fn titles(q: &str) -> Vec<String> {
    answer(q, &place("GB"))
        .map(|a| a.rows.into_iter().map(|r| r.title).collect())
        .unwrap_or_default()
}

fn asked(q: &str) -> String {
    let a = answer(q, &place("GB")).unwrap_or_else(|| panic!("{q}: no answer"));
    assert!(a.asked, "{q}: only offered");
    a.rows[0].title.clone()
}

#[test]
fn the_unit_table_is_sound() {
    units::check_table();
}

#[test]
fn units_convert() {
    for (q, want) in [
        ("5 miles in km", "8.04672 km"),
        ("5mi to km", "8.04672 km"),
        ("convert 1,250 g into kg", "1.25 kg"),
        ("100 f to c", "37.78 °C"),
        ("0 °C in °F", "32 °F"),
        ("-40 c in f", "-40 °F"),
        ("6 ft 1 in to cm", "185.42 cm"),
        ("6'1\" in cm", "185.42 cm"),
        ("5 in in cm", "12.7 cm"),
        ("12 stone in kg", "76.2035 kg"),
        ("500 MB to Mb", "4,000 Mbit"),
        ("1 TB in GiB", "931.323 GiB"),
        ("20 m2 in sq ft", "215.278 sq ft"),
        ("how many km in 5 miles", "8.04672 km"),
        ("how many ounces are in a pound", "16 oz"),
        ("60 mph in km/h?", "96.5606 km/h"),
        ("2 weeks in hours", "336 hours"),
        ("1 million", ""),
    ] {
        if want.is_empty() {
            assert!(titles(q).is_empty(), "{q}");
        } else {
            assert_eq!(asked(q), want, "{q}");
        }
    }
}

#[test]
fn pints_and_gallons_follow_the_country() {
    let first = |r: &str| {
        answer("1 pint in ml", &place(r)).unwrap().rows[0]
            .title
            .clone()
    };
    assert_eq!(first("GB"), "568.261 ml");
    assert_eq!(first("US"), "473.176 ml");
    assert_eq!(asked("1 us pint in ml"), "473.176 ml");
}

#[test]
fn a_lone_amount_only_offers() {
    let a = answer("5 miles", &place("GB")).unwrap();
    assert!(!a.asked);
    assert_eq!(a.rows[0].title, "8.04672 km");
    let rows = items(&a);
    assert!(rows.iter().all(|r| r.score < 0.5));
    // The clipboard gets the bare number.
    assert_eq!(copy_of(&a.rows, "1").as_deref(), Some("8046.72"));
    assert_eq!(copy_of(&a.rows, "2"), None);
    assert_eq!(copy_of(&a.rows, "x"), None);
}

#[test]
fn searches_are_left_alone() {
    for q in [
        "",
        "5",
        "miles",
        "5 m",
        "5 in",
        "firefox",
        "7 zip",
        "7-zip",
        "how to in",
        "to do list",
        "5 miles in kg",
        "3 of 5",
        "log in to",
        "10 downing street",
        "time",
        "2 in 1",
        "-5 km in m",
        "in",
        " in ",
        "1,5 km in m",
        "1..5 km in m",
        "é in ü",
        "5 é in ü",
        "20 usd in gbp",
    ] {
        assert!(titles(q).is_empty(), "{q}: {:?}", titles(q));
    }
}

#[test]
fn times_elsewhere() {
    for (q, want) in [
        ("3pm London in Tokyo", "12 am in Tokyo, the next day"),
        ("15:00 in London to Tokyo", "00:00 in Tokyo, the next day"),
        ("3:30 pm to new york", "10:30 am in New York"),
        ("9am PST", "5 pm here"),
        ("noon in paris to utc", "11:00 in UTC"),
        ("time in Tokyo", "23:30 in Tokyo"),
        (
            "what time is it in san francisco?",
            "06:30 in San Francisco",
        ),
        ("tokyo time", "23:30 in Tokyo"),
        (
            "01:00 utc to los angeles",
            "17:00 in Los Angeles, the day before",
        ),
    ] {
        assert_eq!(asked(q), want, "{q}");
    }
    // `3pm in Tokyo` can be meant either way round.
    assert_eq!(
        titles("3pm in tokyo"),
        ["6 am here", "12 am in Tokyo, the next day"]
    );
    for q in [
        "25:00 utc",
        "3pm",
        "3pm nowhere",
        "13pm utc",
        "3:5 utc",
        "time in space",
        "screen time",
    ] {
        assert!(titles(q).is_empty(), "{q}");
    }
}

const ECB: &str = "<gesmes:Envelope><Cube>\n<Cube time='2026-12-21'>\n<Cube currency='USD' rate='1.0707'/>\n<Cube currency='JPY' rate='173.05'/><Cube currency='GBP' rate='0.83743'/><Cube currency='bad' rate='1'/><Cube currency='XXX' rate='nan'/></Cube></Cube></gesmes:Envelope>";

#[test]
fn money_converts() {
    let t = money::parse_ecb(ECB, 5).unwrap();
    assert_eq!(t.rates.len(), 3);
    let say = |q: &str| {
        let a = money::answer(&money::parse(q)?, &t, "GB")?;
        Some((
            a.asked,
            a.rows.iter().map(|r| r.title.clone()).collect::<Vec<_>>(),
        ))
    };
    let one = |s: &str| Some((true, vec![s.to_string()]));
    assert_eq!(say("20 usd in gbp"), one("£15.64"));
    assert_eq!(say("$20 to £"), one("£15.64"));
    assert_eq!(say("20 pounds to euros"), one("€23.88"));
    assert_eq!(say("1,500 euros in yen"), one("¥259,575"));
    assert_eq!(
        say("$20"),
        Some((false, vec!["£15.64".into(), "€18.68".into()]))
    );
    // A currency the bank left out today.
    assert_eq!(say("20 usd in chf"), None);
    for q in ["20", "usd", "20 cats", "$", "-20 usd", "$20x", "5 miles"] {
        assert_eq!(money::parse(q), None, "{q}");
    }
}

#[test]
fn a_broken_rate_file_is_refused() {
    for bad in [
        "",
        "<html>",
        "<Cube time='soon'><Cube currency='USD' rate='1'/>",
        "<Cube time='2026-12-21'>",
    ] {
        assert!(money::parse_ecb(bad, 0).is_err(), "{bad}");
    }
}

#[tokio::test]
async fn rates_are_fetched_once_a_day_and_kept() {
    use crate::bridge::feeds::test_http::{Reply, serve};
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("rates.json");
    let routes = [("*".to_string(), Reply::ok(ECB))].into();
    let (base, seen) = serve(routes, |n| (n == 1).then(|| Reply::status("500 Oops"))).await;
    let rates = money::Rates::build(&base, Some(file.clone()));
    let now = 1_000_000;
    assert_eq!(rates.at_hand(now), (None, true));
    // Being fetched: nobody else asks. After a failure it rests, then tries again.
    assert_eq!(rates.at_hand(now), (None, false));
    assert!(rates.fetch(now).await.is_err());
    assert_eq!(rates.at_hand(now + 299), (None, false));
    assert_eq!(rates.at_hand(now + 300), (None, true));
    rates.fetch(now + 300).await.unwrap();
    let (t, fetch) = rates.at_hand(now + 1000);
    assert!(t.is_some() && !fetch);
    assert_eq!(seen.lock().unwrap().len(), 2);
    // Another start of the bridge reads them back, and a day later still has them while it asks.
    let again = money::Rates::build(&base, Some(file));
    let (t, fetch) = again.at_hand(now + 1000);
    assert!(t.is_some() && !fetch);
    let (t, fetch) = again.at_hand(now + 300 + 24 * 3600);
    assert!(t.is_some() && fetch);
}

#[test]
fn a_timer_or_an_alarm_is_offered_as_a_row() {
    let title = |q: &str| timer_row(q, false).map(|r| (r.title, r.subtitle));
    let two = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
    assert_eq!(
        title("timer 10 min tea"),
        two("Start a timer for 10 minutes", "Tea")
    );
    assert_eq!(
        title("alarm 7:30 weekdays"),
        two("Set an alarm for 07:30 on weekdays", "")
    );
    assert_eq!(
        timer_row("alarm 19:05", true).unwrap().title,
        "Set an alarm for 7:05 pm"
    );
    assert_eq!(title("timer"), None);
    assert_eq!(title("firefox"), None);
}
