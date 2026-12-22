//! The brightness of desktop monitors, which take commands over their video cable (DDC/CI).
//! ddcutil (an optional package, which also gives the person at the computer access to the i2c
//! devices) does the talking; this is what it says, read. Pure: `uqctl`'s `brightness_screens.rs`
//! runs it.
//!
//! A monitor is known by what ddcutil calls it (`DEL:DELL U2723QE:ABC123`: maker, model and
//! serial), so a choice about it survives another port. uQ only ever writes to a monitor the
//! person turned this on for: some monitors handle these commands badly.

use serde::{Deserialize, Serialize};

/// The brightness control in the monitors' own numbering (MCCS).
pub const BRIGHTNESS: &str = "10";

/// A monitor that answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Screen {
    /// ddcutil's `maker:model:serial`.
    pub id: String,
    /// The number of its `/dev/i2c-N`.
    pub bus: u32,
    /// The connector as Hyprland names it (`DP-1`), when ddcutil knows it.
    pub output: Option<String>,
}

impl Screen {
    /// The model, which is what people call it.
    pub fn label(&self) -> &str {
        let model = self.id.split(':').nth(1).unwrap_or_default().trim();
        if model.is_empty() {
            self.output.as_deref().unwrap_or(&self.id)
        } else {
            model
        }
    }
}

/// `/dev/i2c-5` or `5`.
fn bus_of(s: &str) -> Option<u32> {
    s.rsplit('-').next()?.trim().parse().ok()
}

/// `card1-DP-1` as `DP-1`.
fn output_of(s: &str) -> Option<String> {
    let name = s
        .strip_prefix("card")
        .and_then(|r| r.split_once('-'))
        .map_or(s, |(_, name)| name);
    crate::settings::valid_output_name(name).then(|| name.to_string())
}

/// `ddcutil detect --terse`: blocks that start with `Display N`; one that starts with anything
/// else (`Invalid display`, `Phantom display`) is a screen that doesn't answer.
pub fn parse_detect(text: &str) -> Vec<Screen> {
    let mut out = Vec::new();
    let mut block: Option<(String, Option<u32>, Option<String>)> = None;
    let mut done = |b: Option<(String, Option<u32>, Option<String>)>| {
        if let Some((id, Some(bus), output)) = b
            && !id.is_empty()
        {
            out.push(Screen { id, bus, output });
        }
    };
    for line in text.lines() {
        if !line.starts_with(char::is_whitespace) {
            done(block.take());
            let number = line.strip_prefix("Display ");
            if number.is_some_and(|n| n.trim().parse::<u32>().is_ok()) {
                block = Some((String::new(), None, None));
            }
            continue;
        }
        let (Some(b), Some((key, value))) = (block.as_mut(), line.split_once(':')) else {
            continue;
        };
        let value = value.trim();
        // "DRM connector" in some versions, "DRM_connector" in others.
        match key.trim().to_ascii_lowercase().replace('_', " ").as_str() {
            "i2c bus" => b.1 = bus_of(value),
            "drm connector" => b.2 = output_of(value),
            "monitor" => b.0 = crate::settings::clean_text(value, 128),
            _ => {}
        }
    }
    done(block);
    out
}

/// `ddcutil getvcp 10 --terse`: `VCP 10 C 75 100` as `(current, max)`. None when the monitor has
/// no such control (`VCP 10 ERR`) or says nonsense.
pub fn parse_level(text: &str) -> Option<(u32, u32)> {
    text.lines().find_map(|l| {
        let mut words = l.split_whitespace();
        let head = [words.next()?, words.next()?, words.next()?];
        if head != ["VCP", BRIGHTNESS, "C"] {
            return None;
        }
        let current: u32 = words.next()?.parse().ok()?;
        let max: u32 = words.next()?.parse().ok()?;
        (max > 0 && current <= max).then_some((current, max))
    })
}

/// A monitor's own scale is even to the eye already, so a percent is just that.
pub fn percent(current: u32, max: u32) -> u32 {
    (f64::from(current) * 100.0 / f64::from(max.max(1))).round() as u32
}

pub fn raw(percent: u32, max: u32) -> u32 {
    (f64::from(percent.min(100)) * f64::from(max) / 100.0).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    const DETECT: &str = "\
Display 1
   I2C bus:          /dev/i2c-5
   DRM_connector:    card1-DP-1
   Monitor:          DEL:DELL U2723QE:ABC123

Invalid display
   I2C bus:          /dev/i2c-4
   DRM connector:    card1-eDP-1
   Monitor:          BOE::

Display 2
   I2C bus:          /dev/i2c-7
   DRM connector:    card1-HDMI-A-1
   Monitor:          GSM:LG ULTRAGEAR:
";

    #[test]
    fn detect_lists_only_the_monitors_that_answer() {
        let s = parse_detect(DETECT);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].bus, 5);
        assert_eq!(s[0].output.as_deref(), Some("DP-1"));
        assert_eq!(
            (s[0].id.as_str(), s[0].label()),
            ("DEL:DELL U2723QE:ABC123", "DELL U2723QE")
        );
        assert_eq!((s[1].bus, s[1].output.as_deref()), (7, Some("HDMI-A-1")));
        assert_eq!(s[1].label(), "LG ULTRAGEAR");
        assert!(parse_detect("No displays found.\n").is_empty());
        assert!(
            parse_detect("Display 1\n   Monitor: A:B:C\n").is_empty(),
            "no bus"
        );
    }

    #[test]
    fn levels_and_percents() {
        assert_eq!(parse_level("VCP 10 C 75 100\n"), Some((75, 100)));
        assert_eq!(parse_level("VCP 10 ERR\n"), None);
        assert_eq!(parse_level("VCP 10 C 300 100\n"), None);
        assert_eq!(parse_level("VCP 10 C 0 0\n"), None);
        assert_eq!((percent(128, 255), raw(50, 255)), (50, 128));
        assert_eq!((percent(100, 100), raw(130, 100)), (100, 100));
    }
}
