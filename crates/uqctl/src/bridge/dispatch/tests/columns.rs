//! Columns, resizing and scrolling.

use super::*;

#[test]
fn resize() {
    let w = r#""address:0x55d0c0ffee""#;
    const B: &str = "0x55d0c0ffef";
    let b = r#""address:0x55d0c0ffef""#;
    assert_eq!(
        lua(
            "resize",
            json!({"windows": [{"address": B, "w": 300, "h": 400}, {"address": A, "w": 600, "h": 400}]})
        ),
        [
            format!(
                "return hl.dispatch(hl.dsp.window.resize({{ x = 300, y = 400, window = {b} }}))"
            ),
            format!(
                "return hl.dispatch(hl.dsp.window.resize({{ x = 600, y = 400, window = {w} }}))"
            ),
        ],
        "in the order given"
    );
    for bad in [
        json!({"windows": [{"address": A, "w": 0, "h": 400}]}),
        json!({"windows": [{"address": A, "w": 600}]}),
        json!({"windows": []}),
        json!({"address": A, "w": 600, "h": 400}),
    ] {
        assert!(Action::from_call("resize", &bad).is_err(), "{bad}");
    }
}

#[test]
fn own_column() {
    let l = lua("own_column", json!({"address": A}));
    assert_eq!(l.len(), 2, "focus, then promote");
    assert!(l[0].contains("hl.dsp.focus"));
    assert!(l[1].contains("hl.dsp.layout(\"promote\")"));
    assert!(
        script(&Action::from_call("own_column", &json!({"address": A})).unwrap())
            .contains("no_warps"),
        "the pointer stays put"
    );
    assert!(Action::from_call("own_column", &json!({})).is_err());
    assert!(Action::from_call("own_column", &json!({"address": "nope"})).is_err());
}

#[test]
fn move_column() {
    let l = lua("move_column", json!({"address": A, "steps": -2}));
    assert_eq!(l.len(), 3, "focus, then one swap a step");
    assert!(l[0].contains("hl.dsp.focus"));
    assert!(l[1].contains("swapcol l") && l[2].contains("swapcol l"));
    assert!(lua("move_column", json!({"address": A, "steps": 1}))[1].contains("swapcol r"));
    assert!(
        script(&Action::from_call("move_column", &json!({"address": A, "steps": 1})).unwrap())
            .contains("no_warps"),
        "the pointer stays put"
    );
    for bad in [
        json!({"address": A, "steps": 0}),
        json!({"address": A, "steps": 99}),
        json!({"address": A}),
    ] {
        assert!(Action::from_call("move_column", &bad).is_err(), "{bad}");
    }
}

#[test]
fn scroll() {
    let s = script(&Action::from_call("scroll", &json!({"address": A, "x": 16})).unwrap());
    assert!(
        s.contains("(16 - w.at.x)") && s.contains("\"move \""),
        "{s}"
    );
    assert!(
        s.contains("back = w.address"),
        "focus goes back after the move"
    );
    assert!(s.contains("no_warps = true"), "the pointer stays put");
    for bad in [
        json!({"address": A}),
        json!({"address": A, "x": 99_999_999}),
    ] {
        assert!(Action::from_call("scroll", &bad).is_err(), "{bad}");
    }
}

#[test]
fn columns() {
    const B: &str = "0x55d0c0ffef";
    let a = Action::from_call(
        "columns",
        &json!({"windows": [{"address": A, "fraction": 0.6}, {"address": B, "fraction": 0.4}],
                "pin": {"address": A, "x": 16}}),
    )
    .unwrap();
    let lua = a.to_lua();
    assert_eq!(lua.len(), 4, "focus and colresize for each");
    assert!(lua[1].contains("colresize 0.6000"), "{}", lua[1]);
    assert!(lua[3].contains("colresize 0.4000"), "{}", lua[3]);
    let s = script(&a);
    assert!(
        s.contains("pcall(hl.get_window, \"address:0x55d0c0ffee\")") && s.contains("16 - w.at.x"),
        "{s}"
    );
    assert!(s.contains("back = w.address"), "focus goes back");
    for bad in [
        json!({"windows": [{"address": A, "fraction": 1.5}]}),
        json!({"windows": [{"address": A}]}),
        json!({"windows": []}),
        json!({"windows": [{"address": A, "fraction": 0.5}], "pin": {"address": A}}),
    ] {
        assert!(Action::from_call("columns", &bad).is_err(), "{bad}");
    }
}

#[test]
fn column_width() {
    let w = r#""address:0x55d0c0ffee""#;
    assert_eq!(
        lua("column_width", json!({"address": A, "width": "full"})),
        [format!(
            "return hl.dispatch(hl.dsp.focus({{ window = {w} }}))"
        )]
    );
    let max = format!(
        "return hl.dispatch(hl.dsp.window.fullscreen({{ mode = \"maximized\", window = {w} }}))"
    );
    let half = "return hl.dispatch(hl.dsp.layout(\"colresize 0.5\"))".to_string();
    assert_eq!(
        column_lua(A, true, 0),
        std::slice::from_ref(&max),
        "Full: maximize"
    );
    assert!(column_lua(A, true, 1).is_empty(), "already Full");
    assert_eq!(
        column_lua(A, false, 1),
        [max, half.clone()],
        "Half: un-maximize, then half"
    );
    assert_eq!(column_lua(A, false, 0), [half]);
    assert!(
        column_lua(A, true, 2).is_empty() && column_lua(A, false, 2).is_empty(),
        "fullscreen left alone"
    );
    let a = Action::from_call(
        "column_width",
        &json!({"address": A, "width": "full", "keep_focus": true}),
    )
    .unwrap();
    assert!(matches!(
        a,
        Action::ColumnWidth {
            keep_focus: true,
            ..
        }
    ));
    assert!(Action::from_call("column_width", &json!({"address": A, "width": 1})).is_err());
    assert!(Action::from_call("column_width", &json!({"address": A})).is_err());
    assert!(
        Action::from_call(
            "column_width",
            &json!({"address": A, "width": "full", "keep_focus": "yes"})
        )
        .is_err()
    );
}

#[test]
fn arrange() {
    const B: &str = "0x55d0c0ffef";
    let a = Action::from_call(
        "arrange",
        &json!({"move": {"address": B, "steps": -1},
                "widths": [{"address": A, "width": "half"}, {"address": B, "width": "half"}],
                "focus": B, "scroll": {"address": A, "x": 16}}),
    )
    .unwrap();
    let s = script(&a);
    // One script, in order: the move, each width, focus, then the scroll.
    let at = |needle: &str| {
        s.find(needle)
            .unwrap_or_else(|| panic!("{needle} not in {s}"))
    };
    assert!(
        at("colresize 0.5") < at("swapcol l"),
        "widths, then the move: {s}"
    );
    assert!(
        at("action = \"unset\"") < at("colresize 0.5"),
        "a maximized one is un-maximized before it is focused: {s}"
    );
    assert_eq!(
        s.matches("colresize 0.5").count(),
        2,
        "one colresize a window"
    );
    assert!(at("colresize 0.5") < at("back = \"0x55d0c0ffef\""), "{s}");
    assert!(at("back = \"0x55d0c0ffef\"") < at("16 - w.at.x"), "{s}");
    assert!(s.contains("no_warps = true"), "the pointer stays put");
    assert!(
        s.contains("focus_fit_method = 1") && s.contains("focus_fit_method = fitm"),
        "focus leaves the view alone meanwhile, and the setting is put back"
    );
    assert!(a.to_lua().is_empty(), "all in the script");
    // The least: just focus.
    let s = script(&Action::from_call("arrange", &json!({"focus": A})).unwrap());
    assert!(!s.contains("swapcol") && !s.contains("w.at.x"), "{s}");
    for bad in [
        json!({}),
        json!({"focus": "nope"}),
        json!({"focus": A, "widths": [{"address": A, "width": "wide"}]}),
        json!({"focus": A, "move": {"address": A, "steps": 99}}),
        json!({"focus": A, "scroll": {"address": A}}),
    ] {
        assert!(Action::from_call("arrange", &bad).is_err(), "{bad}");
    }
}

#[test]
fn arrange_to_index() {
    let a = Action::from_call(
        "arrange",
        &json!({"move": {"address": A, "index": 2, "promote": true}, "focus": A, "workspace": 3,
                "widths": [{"address": A, "width": "full"}], "scroll": {"address": A, "x": 16}}),
    )
    .unwrap();
    let s = script(&a);
    let at = |needle: &str| {
        s.find(needle)
            .unwrap_or_else(|| panic!("{needle} not in {s}"))
    };
    assert!(
        at("\"promote\"") < at("2 - c.index"),
        "promote first, then measure: {s}"
    );
    assert!(s.contains("#c.windows > 1"), "promote only a shared column");
    assert!(
        at("w.workspace.id == 3") < at("\"promote\""),
        "nothing unless it is still on that workspace"
    );
    if let Ok(dir) = std::env::var("UQ_DUMP_LUA") {
        std::fs::write(format!("{dir}/arrange.lua"), &s).unwrap();
    }
    assert!(
        Action::from_call(
            "arrange",
            &json!({"focus": A, "move": {"address": A, "index": -1}})
        )
        .is_err()
    );
}

#[test]
fn new_column_width() {
    assert!(lua("new_column_width", json!({"width": "full"}))[0].contains("column_width = 1.0"));
    assert!(lua("new_column_width", json!({"width": "half"}))[0].contains("column_width = 0.5"));
    assert!(Action::from_call("new_column_width", &json!({"width": 1})).is_err());
}
