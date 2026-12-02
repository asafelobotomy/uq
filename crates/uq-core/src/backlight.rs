//! The screen backlight, without brightnessctl: which `/sys/class/backlight` device to use, the
//! perceptual percent scale the shell shows, and the line `uqctl brightness` prints. Pure: the
//! sysfs reads and logind's `SetBrightness` call are `uqctl`'s (`brightness_cmd.rs`).
//!
//! The scale is brightnessctl's `-e4` (what uQ used before 0.3.55): percent = (raw / max)^(1/4),
//! so the low end, where eyes notice small changes, gets most of the steps. Raw values never go
//! below `MIN_RAW`, so the lowest step keeps the panel lit.

/// One step of the brightness keys, in percent.
pub const STEP: f64 = 5.0;
/// brightnessctl's `-n2`: the panel stays lit at "0%".
pub const MIN_RAW: u64 = 2;
const EXPONENT: f64 = 4.0;

/// A backlight device as sysfs shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub name: String,
    /// `firmware`, `platform` or `raw` (the `type` file).
    pub kind: String,
    pub current: u64,
    pub max: u64,
}

/// What a `brightness` command asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Change {
    /// Absolute percent, clamped to 0..=100.
    Set(f64),
    /// One `STEP` up (`1`) or down (`-1`).
    Step(i8),
}

/// The device to use: firmware first (ACPI, what the vendor wires to the keys), then platform,
/// then raw (the GPU's own), each by name, so the pick is the same on every call. Devices with
/// a zero max are left out.
pub fn pick(devices: &[Device]) -> Option<&Device> {
    let rank = |k: &str| match k {
        "firmware" => 0,
        "platform" => 1,
        _ => 2,
    };
    devices
        .iter()
        .filter(|d| d.max > 0 && !d.name.is_empty())
        .min_by(|a, b| {
            rank(&a.kind)
                .cmp(&rank(&b.kind))
                .then_with(|| a.name.cmp(&b.name))
        })
}

fn fraction_to_percent(current: u64, max: u64) -> f64 {
    if max == 0 {
        return 0.0;
    }
    let f = (current.min(max) as f64) / (max as f64);
    f.powf(1.0 / EXPONENT) * 100.0
}

/// The percent the shell shows for a raw value, rounded.
pub fn percent(current: u64, max: u64) -> u32 {
    fraction_to_percent(current, max).round() as u32
}

/// The raw value for `change` from `current`, clamped to `MIN_RAW..=max` (or `0..=max` when
/// `max` is below `MIN_RAW`). A non-finite percent gives `None`.
pub fn target(current: u64, max: u64, change: Change) -> Option<u64> {
    let p = match change {
        Change::Set(p) => p,
        Change::Step(dir) => fraction_to_percent(current, max) + if dir < 0 { -STEP } else { STEP },
    };
    if !p.is_finite() {
        return None;
    }
    let p = p.clamp(0.0, 100.0);
    let raw = ((p / 100.0).powf(EXPONENT) * max as f64).round() as u64;
    Some(raw.clamp(MIN_RAW.min(max), max))
}

/// Parse a `brightness` argument: `up`, `down`, or a percent (`40`, `40%`).
pub fn parse_change(arg: &str) -> Option<Change> {
    match arg.trim() {
        "up" | "+" => Some(Change::Step(1)),
        "down" | "-" => Some(Change::Step(-1)),
        s => {
            let n: f64 = s.strip_suffix('%').unwrap_or(s).trim().parse().ok()?;
            n.is_finite().then_some(Change::Set(n))
        }
    }
}

/// The machine-readable line the shell parses, brightnessctl's `-m` shape:
/// `device,backlight,current,percent%,max`.
pub fn line(name: &str, current: u64, max: u64) -> String {
    format!(
        "{name},backlight,{current},{}%,{max}",
        percent(current, max)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(name: &str, kind: &str, max: u64) -> Device {
        Device {
            name: name.into(),
            kind: kind.into(),
            current: max / 2,
            max,
        }
    }

    #[test]
    fn firmware_beats_platform_beats_raw_then_by_name() {
        let ds = [
            dev("nvidia_0", "raw", 100),
            dev("intel_backlight", "raw", 100),
            dev("acpi_video0", "firmware", 100),
        ];
        assert_eq!(pick(&ds).unwrap().name, "acpi_video0");
        assert_eq!(pick(&ds[..2]).unwrap().name, "intel_backlight");
        assert_eq!(pick(&[dev("x", "raw", 0)]), None);
        assert_eq!(pick(&[]), None);
    }

    #[test]
    fn percent_is_brightnessctl_e4() {
        assert_eq!(percent(0, 255), 0);
        assert_eq!(percent(255, 255), 100);
        // (16/256)^(1/4) = 0.5
        assert_eq!(percent(16, 256), 50);
        assert_eq!(percent(999, 100), 100);
        assert_eq!(percent(5, 0), 0);
    }

    #[test]
    fn set_and_step_map_back_to_raw() {
        assert_eq!(target(0, 256, Change::Set(50.0)), Some(16));
        assert_eq!(target(0, 256, Change::Set(100.0)), Some(256));
        assert_eq!(target(0, 256, Change::Set(140.0)), Some(256));
        // Never dark: 0% is MIN_RAW.
        assert_eq!(target(100, 256, Change::Set(0.0)), Some(MIN_RAW));
        assert_eq!(target(1, 1, Change::Set(0.0)), Some(1));
        assert_eq!(target(0, 256, Change::Set(f64::NAN)), None);
        // 50% + 5 = 55%: 0.55^4 * 256 = 23.4
        assert_eq!(target(16, 256, Change::Step(1)), Some(23));
        assert_eq!(target(16, 256, Change::Step(-1)), Some(10));
        assert_eq!(target(256, 256, Change::Step(1)), Some(256));
    }

    #[test]
    fn steps_never_stick_at_the_low_end() {
        let max = 255;
        let mut raw = MIN_RAW;
        for _ in 0..30 {
            let next = target(raw, max, Change::Step(1)).unwrap();
            assert!(next > raw || next == max, "stuck at {raw}");
            raw = next;
        }
        assert_eq!(raw, max);
    }

    #[test]
    fn arguments() {
        assert_eq!(parse_change("up"), Some(Change::Step(1)));
        assert_eq!(parse_change("down"), Some(Change::Step(-1)));
        assert_eq!(parse_change("40%"), Some(Change::Set(40.0)));
        assert_eq!(parse_change("41"), Some(Change::Set(41.0)));
        assert_eq!(parse_change("nan"), None);
        assert_eq!(parse_change("x%"), None);
    }

    #[test]
    fn line_has_brightnessctls_shape() {
        assert_eq!(
            line("intel_backlight", 16, 256),
            "intel_backlight,backlight,16,50%,256"
        );
    }
}
