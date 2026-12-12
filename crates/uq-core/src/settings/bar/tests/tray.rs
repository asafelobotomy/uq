//! `shell.bar.options.tray.order`: the dragged order of other apps' icons.

use super::*;

#[test]
fn tray_keys() {
    for ok in [
        "w:scdr",
        "w:scale-tail",
        "t:hauler",
        "t:chrome_status_icon_1",
        "t:Ünïcode app",
    ] {
        assert!(valid_tray_key(ok), "{ok}");
    }
    for bad in [
        "", "scdr", "w:", "t:", "w:Scdr", "w:a b", "x:scdr", "t:a\nb",
    ] {
        assert!(!valid_tray_key(bad), "{bad:?}");
    }
    assert!(!valid_tray_key(&format!("t:{}", "a".repeat(121))));
}

#[test]
fn tray_order_strict_lenient_and_edit() {
    assert!(BarOptions::default().tray.order.is_empty());
    let b = BarLayout::from_value(&json!({"options": {"tray": {"order": ["w:scdr", "t:hauler"]}}}))
        .unwrap();
    assert_eq!(b.options.tray.order, ["w:scdr", "t:hauler"]);
    let many: Vec<String> = (0..=MAX_TRAY_ORDER).map(|i| format!("t:a{i}")).collect();
    for bad in [
        json!({"options": {"tray": {"order": ["scdr"]}}}),
        json!({"options": {"tray": {"order": ["w:scdr", "w:scdr"]}}}),
        json!({"options": {"tray": {"order": many}}}),
        json!({"options": {"tray": {"hide": []}}}),
    ] {
        assert!(BarLayout::from_value(&bad).is_err(), "{bad}");
    }

    #[derive(Deserialize)]
    struct W {
        #[serde(deserialize_with = "lenient_bar")]
        bar: Option<BarLayout>,
    }
    let w: W = serde_json::from_value(json!({"bar": {
        "options": {"tray": {"order": ["w:scdr", 3, "bad", "w:scdr", "t:hauler"]}}
    }}))
    .unwrap();
    assert_eq!(w.bar.unwrap().options.tray.order, ["w:scdr", "t:hauler"]);

    let mut b = BarLayout::default();
    b.apply(&BarEdit::Options {
        island: "tray".into(),
        value: json!({"order": ["t:hauler", "w:scdr"]}),
    })
    .unwrap();
    assert_eq!(b.options.tray.order, ["t:hauler", "w:scdr"]);
    assert!(
        b.apply(&BarEdit::Options {
            island: "tray".into(),
            value: json!({"order": ["nope"]}),
        })
        .is_err()
    );
}
