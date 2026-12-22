use super::*;
use crate::diag::Registry;

fn remedy(toml: &str) -> Remedy {
    toml::from_str(toml).unwrap()
}

#[test]
fn a_list_may_only_say_what_a_button_can_safely_do() {
    for good in [
        "",
        "command = 'sudo pacman -S wine'",
        "restart = 'uq-shell.service'\nbutton = 'Restart the bar'\nauto = true",
        "run = ['hyprctl', 'reload']\nbutton = 'Reload it'\nask = 'Sure?'",
    ] {
        assert_eq!(remedy(good).check(), Ok(()), "{good}");
    }
    for (bad, why) in [
        ("run = ['x']", "button"),
        ("button = 'Fix it'", "need"),
        ("restart = 'x.service'\nrun = ['x']\nbutton = 'Go'", "both"),
        ("restart = 'home.mount'\nbutton = 'Go'", "service"),
        ("run = ['sh', '-c', 'x']\nbutton = 'Go'", "copied"),
        ("run = ['sudo', 'x']\nbutton = 'Go'", "copied"),
        ("run = ['/tmp/x']\nbutton = 'Go'", "name"),
        (
            "run = ['x']\nbutton = 'Go'\nask = 'Sure?'\nauto = true",
            "asked",
        ),
        (
            "run = ['x']\nbutton = 'A button with far too much to say'",
            "letters",
        ),
        ("command = \"a\\nb\"", "one line"),
    ] {
        let e = remedy(bad).check().unwrap_err();
        assert!(e.contains(why), "{bad}: {e}");
    }
}

#[test]
fn an_apps_list_is_checked_for_it() {
    let list = |x: &str| {
        format!(
            "app = 'X'\n[[code]]\nid = 'XX-001'\nseverity = 'warn'\ntitle = 't'\nmeans = 'm'\nfix = 'Nothing.'\n{x}\n"
        )
    };
    assert_eq!(Registry::check_app(&list("notify = true")), Ok(1));
    let e = Registry::check_app(&list("run = ['rm', '-r', 'x']\nbutton = 'Go'")).unwrap_err();
    assert!(e.starts_with("XX-001: run: rm"), "{e}");
}

#[test]
fn a_fix_runs_and_says_why_it_failed() {
    assert_eq!(remedy("run = ['true']\nbutton = 'Go'").apply(), Ok(()));
    let e = remedy("run = ['ls', '/not/there']\nbutton = 'Go'")
        .apply()
        .unwrap_err();
    assert!(e.contains("/not/there"), "{e}");
    let e = remedy("run = ['no-such-program']\nbutton = 'Go'")
        .apply()
        .unwrap_err();
    assert_eq!(e, "no-such-program isn't installed");
    assert!(remedy("").apply().is_err());
    let slow = run("sleep", &["9".into()], Duration::from_millis(80));
    assert!(slow.unwrap_err().contains("too long"));
}

#[test]
fn a_fixed_problem_is_over_until_it_is_logged_again() {
    let d = tempfile::tempdir().unwrap();
    assert!(!Fixed::load(d.path()).since("A-001", 5));
    Fixed::set(d.path(), "A-001", 100).unwrap();
    let f = Fixed::load(d.path());
    assert!(f.since("A-001", 100) && f.since("A-001", 5));
    assert!(!f.since("A-001", 101) && !f.since("B-001", 5));
}

/// Every problem worth a warning leads somewhere, uQ's and (`check_app`) apps'.
#[test]
fn every_code_leads_somewhere() {
    let mut without = Vec::new();
    for c in Registry::builtin().all() {
        c.remedy.check().unwrap_or_else(|e| panic!("{}: {e}", c.id));
        if !leads_somewhere(c) {
            without.push(c.id.as_str());
        }
    }
    assert!(without.is_empty(), "nothing to do about {without:?}");
    let app = "app = 'X'\n[[code]]\nid = 'XX-001'\nseverity = 'warn'\ntitle = 't'\nmeans = 'm'\nfix = 'Try again.'\n";
    assert!(Registry::check_app(app).unwrap_err().contains("words only"));
    assert_eq!(Registry::check_app(&format!("{app}page = 'x'")), Ok(1));
}
