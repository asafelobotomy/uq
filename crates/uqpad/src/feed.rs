//! `uqpad feed FIFO`: plays a script of button and stick movements into the stand-in pad, for the
//! live checks (a CI container has no /dev/uinput to make a real virtual controller with).
//!
//! One command a line on stdin:
//!   press NAME        a button down and up (south east west north l1 r1 l2 r2 select start
//!                     guide l3 r3 up down left right)
//!   down NAME / up NAME
//!   stick left|right X Y    -1..1 each
//!   sleep MS
//!   # text            ignored

use crate::pad::evdev::make_event;
use crate::pad::layout::*;
use std::io::{BufRead, Write};
use std::time::Duration;

const EV_SYN: u16 = 0;

fn code(name: &str) -> Option<u16> {
    Some(match name {
        "south" => BTN_SOUTH,
        "east" => BTN_EAST,
        "west" => BTN_WEST,
        "north" => BTN_NORTH,
        "l1" => BTN_TL,
        "r1" => BTN_TR,
        "l2" => BTN_TL2,
        "r2" => BTN_TR2,
        "select" => BTN_SELECT,
        "start" => BTN_START,
        "guide" => BTN_MODE,
        "l3" => BTN_THUMBL,
        "r3" => BTN_THUMBR,
        "up" => BTN_DPAD_UP,
        "down" => BTN_DPAD_DOWN,
        "left" => BTN_DPAD_LEFT,
        "right" => BTN_DPAD_RIGHT,
        _ => return None,
    })
}

/// The raw events one script line stands for, or how long to wait. `Err` names what is wrong.
pub fn line(l: &str) -> Result<(Vec<u8>, Duration), String> {
    let mut w = l.split_whitespace();
    let mut bytes = Vec::new();
    let mut wait = Duration::ZERO;
    let button = |name: Option<&str>, value: i32, bytes: &mut Vec<u8>| {
        let c = name
            .and_then(code)
            .ok_or_else(|| format!("no such button in: {l}"))?;
        bytes.extend(make_event(EV_KEY, c, value));
        bytes.extend(make_event(EV_SYN, 0, 0));
        Ok::<(), String>(())
    };
    match w.next() {
        None | Some("#") => {}
        Some(c) if c.starts_with('#') => {}
        Some("down") => button(w.next(), 1, &mut bytes)?,
        Some("up") => button(w.next(), 0, &mut bytes)?,
        Some("press") => {
            let name = w.next();
            button(name, 1, &mut bytes)?;
            button(name, 0, &mut bytes)?;
        }
        Some("stick") => {
            let (ax, ay) = match w.next() {
                Some("left") => (ABS_X, ABS_Y),
                Some("right") => (ABS_RX, ABS_RY),
                _ => return Err(format!("stick left or right: {l}")),
            };
            let mut axis = || -> Result<i32, String> {
                let v: f32 = w
                    .next()
                    .and_then(|v| v.parse().ok())
                    .ok_or_else(|| format!("stick needs X Y: {l}"))?;
                Ok((v.clamp(-1.0, 1.0) * 32767.0) as i32)
            };
            let (x, y) = (axis()?, axis()?);
            bytes.extend(make_event(EV_ABS, ax, x));
            bytes.extend(make_event(EV_ABS, ay, y));
            bytes.extend(make_event(EV_SYN, 0, 0));
        }
        Some("sleep") => {
            let ms = w
                .next()
                .and_then(|v| v.parse().ok())
                .ok_or_else(|| format!("sleep needs MS: {l}"))?;
            wait = Duration::from_millis(ms);
        }
        Some(other) => return Err(format!("unknown command: {other}")),
    }
    Ok((bytes, wait))
}

/// Run a script from stdin into `fifo`. A button press gets a short hold so it is seen as one.
pub fn run(fifo: &std::path::Path) -> Result<(), String> {
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .open(fifo)
        .map_err(|e| format!("{}: {e}", fifo.display()))?;
    for l in std::io::stdin().lock().lines() {
        let l = l.map_err(|e| e.to_string())?;
        let (bytes, wait) = line(&l)?;
        // A press is down and up in one line: split it so the hold lasts a moment.
        let half = bytes.len() / 2;
        if l.trim_start().starts_with("press") {
            out.write_all(&bytes[..half]).map_err(|e| e.to_string())?;
            std::thread::sleep(Duration::from_millis(40));
            out.write_all(&bytes[half..]).map_err(|e| e.to_string())?;
        } else {
            out.write_all(&bytes).map_err(|e| e.to_string())?;
        }
        std::thread::sleep(wait);
    }
    Ok(())
}
