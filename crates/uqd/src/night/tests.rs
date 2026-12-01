use super::*;
use crate::test_util::write_script;

/// A hyprctl that answers "ok" once `up` exists and logs its arguments, and a hyprsunset that
/// makes `up` and logs how it was started.
fn rig(dir: &std::path::Path) -> Hyprsunset {
    let (log, up) = (dir.join("log"), dir.join("up"));
    let hyprctl = dir.join("hyprctl");
    write_script(
        &hyprctl,
        &format!(
            "#!/bin/sh\necho \"ctl $*\" >> {log:?}\n[ -e {up:?} ] && echo ok || echo \"couldn't connect\"\n"
        ),
    );
    let sunset = dir.join("hyprsunset");
    write_script(
        &sunset,
        &format!("#!/bin/sh\necho \"start $*\" >> {log:?}\ntouch {up:?}\n"),
    );
    Hyprsunset {
        hyprctl: hyprctl.to_string_lossy().into(),
        hyprsunset: sunset.to_string_lossy().into(),
    }
}

fn log(dir: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(dir.join("log"))
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

#[tokio::test]
async fn warmth_starts_hyprsunset_once_then_talks_to_it() {
    let dir = tempfile::tempdir().unwrap();
    let d = rig(dir.path());
    d.set(Some(3500)).await.unwrap();
    let first = log(dir.path());
    assert_eq!(first[0], "ctl hyprsunset temperature 3500");
    assert_eq!(first[1], "start --temperature 3500");
    assert_eq!(first.last().unwrap(), "ctl hyprsunset temperature 3500");
    d.set(Some(3000)).await.unwrap();
    d.set(None).await.unwrap();
    let all = log(dir.path());
    assert_eq!(all.iter().filter(|l| l.starts_with("start")).count(), 1);
    assert_eq!(
        &all[all.len() - 2..],
        ["ctl hyprsunset temperature 3000", "ctl hyprsunset identity"]
    );
}

#[tokio::test]
async fn turning_it_off_never_starts_hyprsunset() {
    let dir = tempfile::tempdir().unwrap();
    let d = rig(dir.path());
    // A script written a moment ago can be "text file busy" while another test forks; the call
    // is best effort, so ask again until it ran.
    for _ in 0..40 {
        d.set(None).await.unwrap();
        if !log(dir.path()).is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let lines = log(dir.path());
    assert!(!lines.is_empty());
    assert!(
        lines.iter().all(|l| l == "ctl hyprsunset identity"),
        "{lines:?}"
    );
}

#[tokio::test]
async fn a_missing_hyprsunset_is_an_error_not_a_hang() {
    let dir = tempfile::tempdir().unwrap();
    let mut d = rig(dir.path());
    d.hyprsunset = dir.path().join("nowhere").to_string_lossy().into();
    let e = d.set(Some(4000)).await.unwrap_err();
    assert!(e.contains("nowhere"), "{e}");
}
