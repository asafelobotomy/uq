//! `desktop_action`: running one of an entry's own actions ("New Private Window").

use super::*;

const FOX: (&str, &str) = (
    "fox.desktop",
    "[Desktop Entry]\nType=Application\nName=Fox\nExec=fox %u\nActions=new-window;private;\n\
     [Desktop Action new-window]\nName=New Window\nExec=fox --new-window %u\n\
     [Desktop Action private]\nName=New Private Window\nExec=fox --private-window\n\
     [Desktop Action hidden]\nName=Not listed\nExec=evil\n",
);

fn action_plan(d: &Dirs, action: Value) -> Result<Plan, String> {
    plan(
        Some(&json!({"desktop_id": "fox", "desktop_action": action})),
        d,
        2,
        &RunState::default(),
        None,
        None,
    )
}

#[test]
fn a_listed_action_runs_its_own_exec() {
    let (_t, d) = dirs_with(&[FOX]);
    let p = action_plan(&d, json!("private")).unwrap();
    assert!(
        p.command.ends_with("-- 'fox' '--private-window'"),
        "{}",
        p.command
    );
    assert!(
        p.command.contains("--unit=app-uq-fox-00000002"),
        "{}",
        p.command
    );
    assert_eq!(p.record.as_deref(), Some("fox.desktop"));
    let p = action_plan(&d, json!("new-window")).unwrap();
    assert!(
        p.command.ends_with("-- 'fox' '--new-window'"),
        "{}",
        p.command
    );
    // No action is the entry's own Exec.
    let p = action_plan(&d, Value::Null).unwrap();
    assert!(p.command.ends_with("-- 'fox'"), "{}", p.command);
}

#[test]
fn unlisted_or_odd_actions_are_refused() {
    let (_t, d) = dirs_with(&[FOX]);
    for a in [
        json!("hidden"),
        json!("nope"),
        json!("../x"),
        json!(""),
        json!(3),
    ] {
        assert!(action_plan(&d, a.clone()).is_err(), "{a}");
    }
}
