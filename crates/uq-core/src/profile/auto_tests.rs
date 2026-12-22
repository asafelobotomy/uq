use super::*;

fn rule(v: Value) -> AutoRule {
    serde_json::from_value(v).unwrap()
}

fn work() -> AutoRule {
    rule(
        json!({"id": "work", "profile": "work", "notifications": "dnd",
                "days": [1, 2, 3, 4, 5], "time_from": "09:00", "time_to": "17:00"}),
    )
}

fn game() -> AutoRule {
    rule(json!({"id": "game", "profile": "gaming", "game": true}))
}

fn at(day: u8, h: u16, m: u16) -> Now {
    Now {
        day,
        minute: h * 60 + m,
        ..Now::default()
    }
}

#[test]
fn time_windows() {
    let w = work();
    assert!(w.holds(&at(1, 9, 0)) && w.holds(&at(5, 16, 59)));
    assert!(!w.holds(&at(1, 8, 59)) && !w.holds(&at(1, 17, 0)) && !w.holds(&at(6, 12, 0)));
    // Friday night until Saturday morning, on Friday only.
    let late = rule(
        json!({"id": "l", "profile": "p", "days": [5], "time_from": "22:00", "time_to": "02:00"}),
    );
    assert!(late.holds(&at(5, 23, 0)) && late.holds(&at(6, 1, 59)));
    assert!(!late.holds(&at(5, 1, 0)) && !late.holds(&at(6, 23, 0)) && !late.holds(&at(6, 2, 0)));
    let sunday = rule(
        json!({"id": "s", "profile": "p", "days": [7], "time_from": "22:00", "time_to": "02:00"}),
    );
    assert!(sunday.holds(&at(1, 1, 0)));
    let weekend = rule(json!({"id": "w", "profile": "p", "days": [6, 7]}));
    assert!(weekend.holds(&at(7, 0, 0)) && !weekend.holds(&at(1, 0, 0)) && weekend.timed());
}

#[test]
fn power_and_screens() {
    let on = |v: Value, n: &Now| rule(v).holds(n);
    let laptop = Now {
        battery: Some(true),
        level: Some(30),
        day: 1,
        ..Now::default()
    };
    let desktop = Now {
        day: 1,
        screens: vec!["Dell X 1".into()],
        ..Now::default()
    };
    let b = json!({"id": "a", "profile": "p", "power": "battery"});
    let p = json!({"id": "a", "profile": "p", "power": "plugged"});
    assert!(on(b.clone(), &laptop) && !on(b, &desktop));
    assert!(!on(p.clone(), &laptop) && on(p, &desktop));
    let low = json!({"id": "a", "profile": "p", "battery_below": 31});
    assert!(on(low.clone(), &laptop) && !on(low, &desktop));
    let any = json!({"id": "a", "profile": "p", "screen": "any"});
    assert!(!on(any.clone(), &laptop) && on(any, &desktop));
    assert!(on(
        json!({"id": "a", "profile": "p", "screen": "Dell X 1"}),
        &desktop
    ));
    assert!(!on(
        json!({"id": "a", "profile": "p", "screen": "Dell X 2"}),
        &desktop
    ));
    // Every condition has to hold, and one switched off never does.
    assert!(!on(
        json!({"id": "a", "profile": "p", "screen": "any", "game": true}),
        &desktop
    ));
    assert!(!on(
        json!({"id": "a", "profile": "p", "screen": "any", "off": true}),
        &desktop
    ));
}

/// Plays the machine: applies what `decide` says and keeps the state.
struct Desk {
    rules: Vec<AutoRule>,
    profile: String,
    notes: String,
    memo: Memo,
}

impl Desk {
    fn new(rules: Vec<AutoRule>) -> Desk {
        Desk {
            rules,
            profile: String::new(),
            notes: String::new(),
            memo: Memo::default(),
        }
    }
    fn look(&mut self, now: &Now) -> (&str, &str) {
        let s = decide(&self.rules, now, &self.profile, &self.notes, &mut self.memo);
        if let Some(p) = s.profile {
            self.profile = p;
        }
        if let Some(n) = s.notifications {
            self.notes = n;
        }
        // Looking again with nothing changed changes nothing.
        let again = decide(&self.rules, now, &self.profile, &self.notes, &mut self.memo);
        assert_eq!(again, Step::default());
        (&self.profile, &self.notes)
    }
}

#[test]
fn a_rule_comes_and_goes() {
    let mut d = Desk::new(vec![game(), work()]);
    let (noon, night) = (at(1, 12, 0), at(1, 20, 0));
    assert_eq!(d.look(&night), ("", ""));
    assert_eq!(d.look(&noon), ("work", "dnd"));
    // A game starts at noon: the first rule wins, then work comes back.
    let playing = Now {
        game: true,
        ..noon.clone()
    };
    assert_eq!(d.look(&playing), ("gaming", ""));
    assert_eq!(d.look(&noon), ("work", "dnd"));
    assert_eq!(d.look(&night), ("", ""));
    // What was on before comes back.
    d.profile = "travel".into();
    d.notes = "calm".into();
    assert_eq!(d.look(&noon), ("work", "dnd"));
    assert_eq!(d.look(&night), ("travel", "calm"));
}

#[test]
fn a_change_by_hand_wins_until_the_rule_ends() {
    let mut d = Desk::new(vec![work()]);
    let (noon, night) = (at(1, 12, 0), at(1, 20, 0));
    d.look(&noon);
    d.profile = "movie".into();
    // The rule lets go; the hold it had put on the notifications goes with it.
    assert_eq!(d.look(&noon), ("movie", ""));
    assert_eq!(d.look(&at(1, 13, 0)), ("movie", ""));
    assert_eq!(d.look(&night), ("movie", ""));
    assert_eq!(d.look(&at(2, 9, 0)), ("work", "dnd"));
    // The same when it is switched off by hand.
    d.profile.clear();
    assert_eq!(d.look(&at(2, 9, 1)), ("", ""));
    assert_eq!(d.look(&at(2, 18, 0)), ("", ""));
    assert_eq!(d.look(&at(3, 9, 0)), ("work", "dnd"));
}

#[test]
fn an_edited_or_deleted_rule_is_followed() {
    let mut d = Desk::new(vec![work()]);
    let noon = at(1, 12, 0);
    d.look(&noon);
    d.rules[0].profile = Some("study".into());
    assert_eq!(d.look(&noon), ("study", "dnd"));
    d.rules.clear();
    assert_eq!(d.look(&noon), ("", ""));
    assert_eq!(d.memo, Memo::default());
}

#[test]
fn sections_are_checked() {
    let ok = json!({"rules": [work(), game()]});
    let a = AutoProfiles::from_section(&ok).unwrap();
    assert_eq!(a.section(), ok);
    for bad in [
        json!({"rules": 3}),
        json!({"rules": [], "x": 1}),
        json!({"rules": [work(), work()]}),
        json!({"rules": [{"id": "a", "profile": "p"}]}),
        json!({"rules": [{"id": "a", "game": true}]}),
        json!({"rules": [{"id": "A b", "profile": "p", "game": true}]}),
        json!({"rules": [{"id": "a", "profile": "../p", "game": true}]}),
        json!({"rules": [{"id": "a", "notifications": "--x", "game": true}]}),
        json!({"rules": [{"id": "a", "profile": "p", "days": [0]}]}),
        json!({"rules": [{"id": "a", "profile": "p", "days": [1, 1]}]}),
        json!({"rules": [{"id": "a", "profile": "p", "battery_below": 0}]}),
        json!({"rules": [{"id": "a", "profile": "p", "time_from": "09:00"}]}),
        json!({"rules": [{"id": "a", "profile": "p", "time_from": "09:00", "time_to": "09:00"}]}),
        json!({"rules": [{"id": "a", "profile": "p", "time_from": "9", "time_to": "10:00"}]}),
        json!({"rules": [{"id": "a", "profile": "p", "game": true, "sun": 1}]}),
    ] {
        assert!(AutoProfiles::from_section(&bad).is_err(), "{bad}");
    }
    // Loading keeps the good ones.
    let some: AutoProfiles =
        serde_json::from_value(json!({"rules": [work(), 4, {"id": "a"}, work(), game()]})).unwrap();
    assert_eq!(some.rules, [work(), game()]);
    assert!(
        serde_json::from_value::<AutoProfiles>(json!(5))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn the_next_change_by_the_clock_is_the_nearest_time_or_midnight() {
    let with = |r: AutoRule| AutoProfiles { rules: vec![r] };
    let work = AutoRule {
        id: "work".into(),
        profile: Some("work".into()),
        time_from: Some("09:00".into()),
        time_to: Some("17:00".into()),
        ..AutoRule::default()
    };
    assert_eq!(with(work.clone()).next_change(8 * 60), Some(60));
    assert_eq!(with(work.clone()).next_change(9 * 60), Some(8 * 60));
    assert_eq!(with(work.clone()).next_change(17 * 60), Some(7 * 60));
    let off = AutoRule { off: true, ..work };
    assert_eq!(with(off).next_change(0), None);
    let game = AutoRule {
        game: true,
        ..AutoRule::default()
    };
    assert_eq!(with(game.clone()).next_change(0), None);
    assert!(with(game.clone()).needs_windows() && !with(game).needs_battery());
}

#[test]
fn a_laptops_own_screen_is_not_a_connected_one() {
    let all = json!([{"name": "eDP-1", "description": "BOE 0x1"},
        {"name": "DP-1", "description": "Dell Inc. DELL U2723QE ABC"}]);
    assert_eq!(other_screens(&all), ["Dell Inc. DELL U2723QE ABC"]);
    assert!(other_screens(&Value::Null).is_empty());
}
