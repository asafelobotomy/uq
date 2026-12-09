//! uQ core library: theme model, renderers, Lua emitter, state and schedule.
pub mod atomic;
pub mod autostart;
pub mod backlight;
pub mod client;
pub mod clock;
pub mod compat;
pub mod contrast;
pub mod daemon_args;
pub mod default_apps;
pub mod desktop_entry;
pub mod diag;
pub mod dolphin;
pub mod dolphin_defaults;
pub mod dolphin_places;
pub mod env;
pub mod flatpak;
pub mod fuzzy;
pub mod gestures;
pub mod history;
pub mod icon_follow;
pub mod integration;
pub mod kdeglobals;
pub mod keybinds;
pub mod kwalletrc;
pub mod launcher_providers;
pub mod lua;
pub mod mimeapps;
pub mod night;
pub mod paths;
pub mod portals_conf;
pub mod profile;
pub mod qt6ct;
pub mod qtstyle;
pub mod reclaim;
pub mod render;
pub mod rules;
pub mod schedule;
pub mod servicemenus;
pub mod settings;
pub mod sound;
pub mod startup_explain;
pub mod state;
pub mod stub;
pub mod sun;
pub mod terminal_pref;
pub mod terminals;
#[cfg(feature = "test-bus")]
pub mod test_bus;
pub mod theme;
pub mod wallpaper_pack;
pub mod welcome;

/// uq-consts, the values uQ shares with Bindle and its apps (`native/uq-consts`). uQ compiles the
/// same generated file the apps vendor, so its constants can't drift from theirs.
#[path = "../../../native/uq-consts/uq_consts.rs"]
#[rustfmt::skip]
pub mod uq_consts;
