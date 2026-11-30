//! The night light: when uqd tells the driver, and what.

use super::*;
use crate::night::NightDriver;
use serde_json::json;
use std::sync::Mutex;

#[derive(Default)]
struct FakeNight {
    calls: Mutex<Vec<Option<u16>>>,
    fail: Mutex<bool>,
}

#[async_trait::async_trait]
impl NightDriver for FakeNight {
    async fn set(&self, kelvin: Option<u16>) -> Result<(), String> {
        if *self.fail.lock().unwrap() {
            return Err("no hyprsunset".into());
        }
        self.calls.lock().unwrap().push(kelvin);
        Ok(())
    }
}

fn night_rig() -> (Rig, Arc<FakeNight>) {
    let mut r = rig();
    let fake = Arc::new(FakeNight::default());
    r.desktop = r.desktop.with_night_driver(fake.clone());
    (r, fake)
}

fn at(h: u32, m: u32) -> chrono::DateTime<chrono::Local> {
    chrono::Local::now()
        .date_naive()
        .and_hms_opt(h, m, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .earliest()
        .unwrap()
}

async fn set(r: &mut Rig, key: &str, v: serde_json::Value) {
    r.desktop
        .set_setting(key, v, Origin::Settings)
        .await
        .unwrap();
}

#[tokio::test]
async fn off_by_default_and_the_driver_is_never_called() {
    let (mut r, fake) = night_rig();
    assert!(!r.desktop.tick_night_at(at(23, 0)).await);
    assert!(fake.calls.lock().unwrap().is_empty());
    assert_eq!(r.desktop.next_night_event(at(23, 0)), None);
}

#[tokio::test]
async fn custom_hours_warm_the_screen_and_put_it_back() {
    let (mut r, fake) = night_rig();
    set(&mut r, "night.schedule", json!("custom")).await;
    set(&mut r, "night.temperature", json!(3400)).await;
    set(&mut r, "night.enabled", json!(true)).await;
    assert!(!r.desktop.tick_night_at(at(12, 0)).await, "daytime");
    assert_eq!(
        r.desktop.next_night_event(at(12, 0)),
        Some(at(20, 0).with_timezone(&chrono::Utc))
    );
    assert!(r.desktop.tick_night_at(at(20, 0)).await);
    assert!(!r.desktop.tick_night_at(at(21, 0)).await, "told once");
    assert!(r.desktop.tick_night_at(at(6, 0)).await);
    assert_eq!(*fake.calls.lock().unwrap(), [Some(3400), None]);
}

#[tokio::test]
async fn a_new_warmth_or_turning_it_off_reaches_the_driver_at_the_next_tick() {
    let (mut r, fake) = night_rig();
    set(&mut r, "night.schedule", json!("always")).await;
    set(&mut r, "night.enabled", json!(true)).await;
    r.desktop.tick_night_at(at(12, 0)).await;
    set(&mut r, "night.temperature", json!(2500)).await;
    r.desktop.tick_night_at(at(12, 1)).await;
    set(&mut r, "night.enabled", json!(false)).await;
    r.desktop.tick_night_at(at(12, 2)).await;
    assert_eq!(*fake.calls.lock().unwrap(), [Some(4000), Some(2500), None]);
}

#[tokio::test]
async fn a_failure_is_tried_again() {
    let (mut r, fake) = night_rig();
    set(&mut r, "night.schedule", json!("always")).await;
    set(&mut r, "night.enabled", json!(true)).await;
    *fake.fail.lock().unwrap() = true;
    assert!(r.desktop.tick_night_at(at(12, 0)).await);
    *fake.fail.lock().unwrap() = false;
    assert!(r.desktop.tick_night_at(at(12, 1)).await);
    assert_eq!(*fake.calls.lock().unwrap(), [Some(4000)]);
}

#[tokio::test]
async fn night_light_settings_take_the_light_path() {
    let (mut r, _fake) = night_rig();
    let before = r.comp.calls().len();
    set(&mut r, "night.enabled", json!(true)).await;
    assert_eq!(r.comp.calls().len(), before, "no render, verify or reload");
    assert!(
        drain(&mut r.events)
            .iter()
            .any(|e| matches!(e, Event::SettingsChanged(s) if s.night.enabled))
    );
}

#[tokio::test]
async fn a_colour_filter_writes_its_shader_and_names_it_in_the_config() {
    let mut r = rig();
    set(&mut r, "a11y.color_filter", json!("greyscale")).await;
    let paths = r.desktop.paths().clone();
    let shader = paths
        .generated_lua
        .with_file_name("shaders")
        .join("greyscale.frag");
    assert!(fs::read_to_string(&shader).unwrap().contains("fragColor"));
    let generated = fs::read_to_string(&paths.generated_lua).unwrap();
    assert!(
        generated.contains(&format!("screen_shader = \"{}\"", shader.display())),
        "{generated}"
    );
    set(&mut r, "a11y.color_filter", json!("off")).await;
    let generated = fs::read_to_string(&paths.generated_lua).unwrap();
    assert!(!generated.contains("screen_shader"), "{generated}");
}

#[tokio::test]
async fn zoom_and_pointer_settings_are_rendered_and_reloaded() {
    let mut r = rig();
    set(&mut r, "a11y.zoom", json!(2)).await;
    set(&mut r, "pointer.focus_follows", json!(true)).await;
    let generated = fs::read_to_string(&r.desktop.paths().generated_lua).unwrap();
    assert!(generated.contains("zoom_factor = 2.0"), "{generated}");
    assert!(generated.contains("follow_mouse = 1"), "{generated}");
    assert!(
        r.comp.calls().iter().any(|c| c == "reload"),
        "{:?}",
        r.comp.calls()
    );
}
