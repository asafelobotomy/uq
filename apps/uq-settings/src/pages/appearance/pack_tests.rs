//! The icon pack gallery's Install: Bindle (a fake script here) runs, the page follows its lines,
//! and the pack shows as installed once its folder is there.

use super::*;
use crate::pages::fake_uqd;
use crate::pages::runner::run;
use uq_core::state::State;

async fn wait_done(page: &AppearanceState) -> Value {
    for _ in 0..200 {
        let s = serde_json::to_value(page.run.get()).unwrap();
        if s["state"] != "running" {
            return s;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    panic!("bindle never finished");
}

#[tokio::test]
async fn install_runs_bindle_and_the_pack_appears() {
    let dir = tempfile::tempdir().unwrap();
    let icons = dir.path().join("icons");
    std::fs::create_dir_all(&icons).unwrap();
    let exe = dir.path().join("bindle");
    // Bindle "installs" Tango: its folder appears, with one icon.
    let script = format!(
        "#!/bin/sh\necho \"$*\" > {calls}\necho 'paru -S --needed tango-icon-theme'\n\
         mkdir -p {t}/scalable/places && printf '[Icon Theme]\\nDirectories=scalable/places\\n' > {t}/index.theme\n\
         echo '<svg/>' > {t}/scalable/places/folder.svg\n",
        calls = dir.path().join("calls").display(),
        t = icons.join("Tango").display()
    );
    crate::pages::restore::tests::write_exe(&exe, &script);
    let r = fake_uqd::rig(State::default()).await;
    let page = AppearanceState::with_bindle(r.client.clone(), vec![icons.clone()], Some(exe));

    let before = run(&page, Op::Refresh).await.state;
    assert_eq!(before["bindle"], true);
    let tango = |s: &Value| {
        s["iconPacks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == "tango")
            .unwrap()
            .clone()
    };
    assert_eq!(tango(&before)["variants"], json!([]));
    assert_eq!(tango(&before)["cc0"], true);

    let out = run(&page, Op::InstallPack("tango".into())).await;
    assert_eq!(out.error, None);
    let done = wait_done(&page).await;
    assert_eq!(done["state"], "done", "{done}");
    assert_eq!(done["kind"], "tango");
    assert_eq!(done["log"], json!(["paru -S --needed tango-icon-theme"]));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("calls")).unwrap(),
        "apply --only --with icons-tango --yes\n"
    );
    let after = run(&page, Op::Refresh).await.state;
    assert_eq!(tango(&after)["variants"], json!(["Tango"]));
    assert_eq!(tango(&after)["preferred"], "Tango");
    assert_eq!(tango(&after)["samples"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn unknown_packs_and_no_bindle_are_refused() {
    let r = fake_uqd::rig(State::default()).await;
    let page = AppearanceState::with_bindle(r.client.clone(), vec![], None);
    let out = run(&page, Op::InstallPack("tango".into())).await;
    assert!(out.error.unwrap().contains("Bindle isn't installed"));
    assert_eq!(out.state["bindle"], false);
    let page = AppearanceState::with_bindle(r.client.clone(), vec![], Some("/bin/true".into()));
    let out = run(&page, Op::InstallPack("../etc".into())).await;
    assert!(out.error.unwrap().contains("no such icon pack"));
}
