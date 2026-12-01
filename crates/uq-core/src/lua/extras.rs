//! The pointer and accessibility parts of `generated.lua`: the `cursor` table's extra fields
//! and the colour filter's screen shader.

use super::{StartupRender, lua_string};
use crate::settings::{A11y, ColorFilter, PointerSettings};
use std::fmt::Write as _;

/// The filters' shaders, by [`ColorFilter::shader`] name. uqd writes them beside
/// `generated.lua`, which names the one in use by its full path.
pub const SHADERS: [(&str, &str); 5] = [
    ("greyscale", include_str!("shaders/greyscale.frag")),
    ("inverted", include_str!("shaders/inverted.frag")),
    ("protanopia", include_str!("shaders/protanopia.frag")),
    ("deuteranopia", include_str!("shaders/deuteranopia.frag")),
    ("tritanopia", include_str!("shaders/tritanopia.frag")),
];

/// The source of `filter`'s shader; `None` for no filter.
pub fn shader_source(filter: ColorFilter) -> Option<(&'static str, &'static str)> {
    let name = filter.shader()?;
    SHADERS.iter().copied().find(|(n, _)| *n == name)
}

/// Fields for the `cursor` table, each only when it differs from Hyprland's default.
pub(super) fn cursor_fields(p: &PointerSettings, a: &A11y) -> Vec<String> {
    let mut f = Vec::new();
    if p.hide_while_typing {
        f.push("hide_on_key_press = true".to_string());
    }
    if let Some(s) = p.hide_after {
        f.push(format!("inactive_timeout = {s}"));
    }
    if a.zoom > 1.0 {
        f.push(format!("zoom_factor = {:?}", a.zoom));
    }
    f
}

/// Inside `decoration = { … }`.
pub(super) fn emit_screen_shader(out: &mut String, r: &StartupRender) {
    if let Some(path) = &r.screen_shader {
        let _ = writeln!(
            out,
            "        screen_shader = {},",
            lua_string(&path.to_string_lossy())
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::{StartupRender, emit_generated};
    use super::*;
    use crate::settings::Settings;
    use crate::theme::{Theme, Variant, tests::FIXTURE};
    use std::collections::BTreeMap;

    fn render(s: &Settings, startup: &StartupRender) -> String {
        let t = Theme::from_toml(FIXTURE, "fixture", Variant::Dark).unwrap();
        emit_generated(
            &t,
            &BTreeMap::new(),
            &crate::rules::Rules::default(),
            &crate::keybinds::Keybinds::default(),
            s,
            startup,
        )
    }

    #[test]
    fn defaults_add_nothing() {
        let out = render(&Settings::default(), &StartupRender::default());
        for word in ["cursor =", "screen_shader", "follow_mouse", "zoom_factor"] {
            assert!(!out.contains(word), "{word} in {out}");
        }
    }

    #[test]
    fn pointer_zoom_and_filter_are_rendered() {
        let mut s = Settings::default();
        s.pointer.focus_follows = true;
        s.pointer.hide_while_typing = true;
        s.pointer.hide_after = Some(5);
        s.a11y.zoom = 2.5;
        let startup = StartupRender {
            screen_shader: Some("/home/a b/uq/shaders/greyscale.frag".into()),
            ..StartupRender::default()
        };
        let out = render(&s, &startup);
        assert!(out.contains("        follow_mouse = 1,\n"), "{out}");
        assert!(
            out.contains(
                "    cursor = { hide_on_key_press = true, inactive_timeout = 5, zoom_factor = 2.5 },\n"
            ),
            "{out}"
        );
        assert!(
            out.contains("        screen_shader = \"/home/a b/uq/shaders/greyscale.frag\",\n"),
            "{out}"
        );
    }

    #[test]
    fn every_filter_has_a_shader() {
        use ColorFilter::*;
        assert!(shader_source(Off).is_none());
        for f in [Greyscale, Inverted, Protanopia, Deuteranopia, Tritanopia] {
            let (name, src) = shader_source(f).expect("a shader");
            assert_eq!(Some(name), f.shader());
            assert!(src.starts_with("#version 300 es"), "{name}");
            assert!(src.contains("fragColor"), "{name}");
        }
    }
}
