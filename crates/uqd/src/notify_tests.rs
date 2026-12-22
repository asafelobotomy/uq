use super::*;
use uq_core::diag::Registry;

#[test]
fn a_note_offers_its_view_first_and_each_button_a_key() {
    let n = Note::problem("s", "b").button("Restart it", Act::Fix("CLIP-002".into()));
    let (wire, acts) = n.actions();
    assert_eq!(wire, ["default", "View", "do-0", "Restart it"]);
    assert_eq!(acts[0].1, Act::Page("problems".into()));
    assert_eq!(acts[1], ("do-0".into(), Act::Fix("CLIP-002".into())));
    assert_eq!(Note::new("s", "b").actions(), (vec![], vec![]));
}

/// What a problem's notification offers is what its code has.
#[test]
fn a_codes_note_has_its_fix() {
    let reg = Registry::builtin();
    let labels = |id: &str| -> Vec<String> {
        let n = acts::note_for(reg.get(id).unwrap());
        assert!(!n.body.contains('`'), "{}", n.body);
        n.buttons.into_iter().map(|b| b.0).collect()
    };
    assert_eq!(labels("CLIP-002"), ["Restart the clipboard"]);
    assert_eq!(labels("LOCK-001"), ["Lock now", "Copy command"]);
    assert_eq!(labels("SYS-007"), ["Open settings"]);
}
