//! uqpad: game controller support for the uQ desktop, and the typing side of its on-screen
//! keyboard.
//!
//! A gamepad is read straight from its evdev node (logind gives the seat's user access to
//! joysticks), and what it does is sent to the compositor through the virtual-keyboard and
//! virtual-pointer protocols, so every window, layout and shell surface sees ordinary keys and
//! clicks. Window management goes to Hyprland as the same `uq.*` Lua helpers the shortcuts call.
//! The shell connects to the socket for the on-screen keyboard and the bar walk.

pub mod clients;
pub mod config;
pub mod feed;
pub mod focus;
/// uq-core's list of game windows; uqpad stays without the rest of uq-core.
#[path = "../../uq-core/src/games.rs"]
pub mod games;
pub mod hypr;
pub mod im;
pub mod ipc;
pub mod keymap;
pub mod map;
pub mod pad;
pub mod radial;
pub mod server;
pub mod wl;
