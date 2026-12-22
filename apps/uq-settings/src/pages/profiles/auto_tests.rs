//! The Automatic tab against the fake uqd.

use super::auto::{Edit, Sources};
use super::*;
use crate::pages::fake_uqd::{self, Rig};
use crate::pages::runner::run;
use uq_core::profile::auto::AutoRule;
use uq_core::state::State;

const GAMING: &str = "format = 1\nid = \"gaming\"\nname = \"Gaming\"\n[look]\ngaps_in = 0\n";

struct Tab {
    r: Rig,
    page: ProfilesState,
    dir: tempfile::TempDir,
}

async fn tab() -> Tab {
    let r = fake_uqd::rig(State::default()).await;
    let gaming = Profile::parse(GAMING).unwrap();
    let mut store = r.profiles.store.lock().unwrap();
    store.insert(gaming.id.clone(), gaming);
    drop(store);
    let dir = tempfile::tempdir().unwrap();
    let mut page = ProfilesState::new(r.client.clone());
    page.auto = Sources {
        memo: dir.path().join("memo.json"),
        notify: "/nonexistent/notify".into(),
        power: dir.path().join("power"),
    };
    Tab { r, page, dir }
}

fn rule(v: Value) -> Edit {
    Edit::Save(Box::new(serde_json::from_value::<AutoRule>(v).unwrap()))
}

impl Tab {
    async fn apply(&self, edit: Edit) -> Value {
        let out = run(&self.page, Op::Auto(edit)).await;
        assert_eq!(out.error, None);
        out.state["auto"].clone()
    }
    fn ids(auto: &Value) -> Vec<String> {
        let rules = auto["rules"].as_array().unwrap().iter();
        rules
            .map(|r| r["id"].as_str().unwrap().to_string())
            .collect()
    }
}

#[tokio::test]
async fn rules_are_added_changed_moved_and_deleted() {
    let t = tab().await;
    t.apply(rule(json!({"game": true, "profile": "gaming"})))
        .await;
    let auto = t
        .apply(rule(json!({"power": "battery", "notifications": "dnd"})))
        .await;
    assert_eq!(Tab::ids(&auto), ["rule-1", "rule-2"]);
    assert_eq!(auto["rules"][0]["when"], "A game is open");
    assert_eq!(auto["rules"][0]["does"], "Gaming");
    assert_eq!(auto["rules"][1]["when"], "It runs on the battery");
    assert_eq!(auto["rules"][1]["does"], "Do not disturb");

    let auto = t.apply(Edit::Up("rule-2".into())).await;
    assert_eq!(Tab::ids(&auto), ["rule-2", "rule-1"]);
    let auto = t.apply(Edit::Up("rule-2".into())).await;
    assert_eq!(Tab::ids(&auto), ["rule-2", "rule-1"], "already first");
    let auto = t.apply(Edit::Off("rule-1".into(), true)).await;
    assert_eq!(auto["rules"][1]["off"], true);
    let auto = t
        .apply(rule(
            json!({"id": "rule-2", "battery_below": 20, "profile": "gone"}),
        ))
        .await;
    assert_eq!(auto["rules"][0]["when"], "The battery is below 20%");
    assert_eq!(auto["rules"][0]["does"], "gone (not there any more)");
    let auto = t.apply(Edit::Remove("rule-2".into())).await;
    assert_eq!(Tab::ids(&auto), ["rule-1"]);
    let stored = t.r.state.lock().unwrap().section("auto_profiles").unwrap();
    assert_eq!(stored["rules"][0]["profile"], "gaming");
}

#[tokio::test]
async fn a_rule_without_a_condition_is_refused_in_words() {
    let t = tab().await;
    let out = run(&t.page, Op::Auto(rule(json!({"profile": "gaming"})))).await;
    assert!(out.error.unwrap().contains("choose when it applies"));
}

#[tokio::test]
async fn days_and_times_read_as_a_sentence() {
    let t = tab().await;
    for (days, says) in [
        (
            json!([1, 2, 3, 4, 5]),
            "It is Monday to Friday, 09:00 to 17:00",
        ),
        (json!([7, 6]), "It is Saturday and Sunday, 09:00 to 17:00"),
        (
            json!([1, 3, 5]),
            "It is Monday, Wednesday and Friday, 09:00 to 17:00",
        ),
        (json!([2]), "It is Tuesday, 09:00 to 17:00"),
        (json!([]), "It is 09:00 to 17:00"),
    ] {
        let auto = t
            .apply(rule(
                json!({"id": "rule-1", "days": days, "profile": "gaming",
                "time_from": "09:00", "time_to": "17:00"}),
            ))
            .await;
        assert_eq!(auto["rules"][0]["when"], says);
    }
}

#[tokio::test]
async fn it_shows_the_rule_in_force_the_modes_and_a_laptops_battery() {
    let t = tab().await;
    let auto = t
        .apply(rule(
            json!({"game": true, "notifications": "work", "screen": "Dell X"}),
        ))
        .await;
    assert_eq!(auto["modes"], Value::Null);
    assert_eq!(auto["battery"], false);
    assert_eq!(auto["rules"][0]["on"], false);
    assert_eq!(auto["rules"][0]["does"], "work focus");
    let screens = auto["screens"].as_array().unwrap();
    assert!(screens.contains(&json!("Dell X")), "a screen that is away");

    std::fs::write(&t.page.auto.memo, r#"{"on":{"rule":"rule-1"},"skip":[]}"#).unwrap();
    let supply = |name: &str, scope: &str| {
        let d = t.dir.path().join("power").join(name);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("type"), "Battery\n").unwrap();
        std::fs::write(d.join("scope"), scope).unwrap();
    };
    supply("hidpp_battery_0", "Device\n");
    let auto = run(&t.page, Op::Refresh).await.state["auto"].clone();
    assert_eq!(auto["rules"][0]["on"], true);
    assert_eq!(
        auto["battery"], false,
        "a mouse's battery isn't the computer's"
    );
    supply("BAT0", "");
    let auto = run(&t.page, Op::Refresh).await.state["auto"].clone();
    assert_eq!(auto["battery"], true);
}
