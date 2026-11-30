//! The virtual keyboards' keymaps.
//!
//! The main one is the plain US layout, compiled by xkbcommon exactly as for a real keyboard, so
//! its keycodes are the usual evdev ones: shortcuts bound in the compositor fire, and programs
//! that read keycodes see what they expect. Characters it lacks (accents, £, emoji) go through a
//! second keyboard whose keymap is written here, one key per character, as `wtype` does.

use std::collections::HashMap;
use xkbcommon::xkb;

/// Where a keysym is on the US layout: its evdev keycode, and whether it needs Shift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub code: u32,
    pub shift: bool,
}

pub struct UsKeymap {
    /// The keymap as text, for the compositor.
    pub text: String,
    places: HashMap<u32, Place>,
    pub shift: u32,
    pub ctrl: u32,
    pub alt: u32,
    pub logo: u32,
}

impl UsKeymap {
    /// `None` when xkbcommon can't find its layout files (xkeyboard-config missing).
    pub fn compile() -> Option<UsKeymap> {
        let ctx = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let km = xkb::Keymap::new_from_names(
            &ctx,
            "",
            "",
            "us",
            "",
            None,
            xkb::KEYMAP_COMPILE_NO_FLAGS,
        )?;
        let mut places = HashMap::new();
        // Plain keys first, then Shift's, and the first key that makes a keysym keeps it (the
        // main Return, not the keypad's; "a" plain, never Shift + something).
        for level in [0u32, 1] {
            for raw in km.min_keycode().raw()..=km.max_keycode().raw() {
                for sym in km.key_get_syms_by_level(raw.into(), 0, level) {
                    places.entry(sym.raw()).or_insert(Place {
                        code: raw - 8,
                        shift: level == 1,
                    });
                }
            }
        }
        let bit = |name: &str| {
            let i = km.mod_get_index(name);
            if i == xkb::MOD_INVALID { 0 } else { 1 << i }
        };
        Some(UsKeymap {
            text: km.get_as_string(xkb::KEYMAP_FORMAT_TEXT_V1),
            shift: bit(xkb::MOD_NAME_SHIFT),
            ctrl: bit(xkb::MOD_NAME_CTRL),
            alt: bit(xkb::MOD_NAME_ALT),
            logo: bit(xkb::MOD_NAME_LOGO),
            places,
        })
    }

    /// A key by its xkb name ("Return", "a", "BackSpace"); a single character also works ("?").
    pub fn by_name(&self, name: &str) -> Option<Place> {
        let sym = xkb::keysym_from_name(name, xkb::KEYSYM_NO_FLAGS);
        if sym.raw() != 0
            && let Some(p) = self.places.get(&sym.raw())
        {
            return Some(*p);
        }
        let mut chars = name.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => self.by_char(c),
            _ => None,
        }
    }

    pub fn by_char(&self, c: char) -> Option<Place> {
        let sym = match c {
            '\n' => xkb::keysym_from_name("Return", xkb::KEYSYM_NO_FLAGS),
            '\t' => xkb::keysym_from_name("Tab", xkb::KEYSYM_NO_FLAGS),
            _ => xkb::utf32_to_keysym(c as u32),
        };
        self.places.get(&sym.raw()).copied()
    }

    /// The modifier bit a key holds while it is down, if it is a modifier.
    pub fn modifier_of(&self, name: &str) -> u32 {
        match name {
            "Shift_L" | "Shift_R" => self.shift,
            "Control_L" | "Control_R" => self.ctrl,
            "Alt_L" | "Alt_R" => self.alt,
            "Super_L" | "Super_R" => self.logo,
            _ => 0,
        }
    }

    /// [`mods`](crate::map::mods) bits as this keymap's modifier mask.
    pub fn mask(&self, mods: u8) -> u32 {
        use crate::map::mods::{ALT, CTRL, SHIFT, SUPER};
        let pick = |bit: u8, mask: u32| if mods & bit != 0 { mask } else { 0 };
        pick(SHIFT, self.shift)
            | pick(CTRL, self.ctrl)
            | pick(ALT, self.alt)
            | pick(SUPER, self.logo)
    }
}

/// The second keyboard's characters. Its keys start at evdev code 1 and never move, so a
/// character typed before keeps its key when new ones are added.
#[derive(Debug, Default)]
pub struct ExtraKeys {
    chars: Vec<char>,
}

/// An xkb keymap can't have more than 255 keycodes; past that the oldest characters are reused.
const EXTRA_MAX: usize = 240;

impl ExtraKeys {
    /// The evdev code for `c`, and whether the keymap changed and must be sent again.
    pub fn code_for(&mut self, c: char) -> (u32, bool) {
        if let Some(i) = self.chars.iter().position(|k| *k == c) {
            return (i as u32 + 1, false);
        }
        if self.chars.len() >= EXTRA_MAX {
            self.chars.clear();
        }
        self.chars.push(c);
        (self.chars.len() as u32, true)
    }

    /// The keymap as text: key N makes character N.
    pub fn text(&self) -> String {
        let mut codes = String::new();
        let mut syms = String::new();
        for (i, c) in self.chars.iter().enumerate() {
            let cp = *c as u32;
            // Latin-1 keysyms are the code point itself; the rest are 0x01000000 + code point.
            let sym = if (0x20..=0x7e).contains(&cp) || (0xa0..=0xff).contains(&cp) {
                cp
            } else {
                0x0100_0000 | cp
            };
            codes.push_str(&format!("<K{}> = {};\n", i + 1, i + 9));
            syms.push_str(&format!("key <K{}> {{ [ {sym:#010x} ] }};\n", i + 1));
        }
        format!(
            "xkb_keymap {{\nxkb_keycodes \"uqpad\" {{\nminimum = 8;\nmaximum = 255;\n{codes}}};\n\
             xkb_types \"uqpad\" {{ include \"complete\" }};\n\
             xkb_compatibility \"uqpad\" {{ include \"complete\" }};\n\
             xkb_symbols \"uqpad\" {{\n{syms}}};\n}};\n"
        )
    }
}
