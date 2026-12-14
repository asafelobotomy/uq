//! The look, layout-option and animation parts of `generated.lua`. Every `None` is left out so
//! base.lua's (or Hyprland's) default applies.

use super::lua_string;
use crate::settings::{LayoutOptions, Look, round2};
use crate::theme::{Theme, Variant};
use std::fmt::Write as _;

/// The bezier curves base.lua used to define: name and the two control points.
pub const CURVES: [(&str, [f64; 4]); 4] = [
    ("easeOutQuint", [0.23, 1.0, 0.32, 1.0]),
    ("linear", [0.0, 0.0, 1.0, 1.0]),
    ("almostLinear", [0.5, 0.5, 0.75, 1.0]),
    ("quick", [0.15, 0.0, 0.1, 1.0]),
];

/// The animation leaves: leaf, speed at animation_speed 1.0, bezier, style. `windows` is what
/// moves and resizes use (`windowsMove` inherits it): without it they would take `global`'s
/// whole second. `look.window_animation` and `look.workspace_animation` replace the styles of
/// `windowsIn`/`windowsOut` and `workspaces`; the special workspace always drops in from above.
pub const ANIMATION_LEAVES: [(&str, f64, &str, Option<&str>); 9] = [
    ("global", 10.0, "default", None),
    ("border", 5.39, "easeOutQuint", None),
    ("windows", 4.79, "easeOutQuint", None),
    ("windowsIn", 4.1, "easeOutQuint", Some("popin 87%")),
    ("windowsOut", 1.49, "linear", Some("popin 87%")),
    ("fade", 3.03, "quick", None),
    ("layers", 3.81, "easeOutQuint", None),
    ("workspaces", 1.94, "almostLinear", Some("slide")),
    (
        "specialWorkspace",
        1.94,
        "almostLinear",
        Some("slidefadevert 20%"),
    ),
];

/// The spring `look.bounce` moves windows on: Hyprland's own example spring, which settles
/// with a slight overshoot.
pub const SPRING: (&str, f64, f64, f64) = ("uqSpring", 1.0, 238.12, 24.21);
/// The leaves `look.bounce` puts on the spring.
const SPRING_LEAVES: [&str; 2] = ["windows", "windowsIn"];

/// Whole numbers without a `.0`, so the default output matches the old hand-written lines.
fn num(x: f64) -> String {
    format!("{x}")
}

/// Shadow colour for `decoration.shadow`: soft on light themes, the usual near-black on dark
/// (base.lua's fixed `0xee1a1a1a` is heavy on a light desktop).
fn shadow_rgba(variant: Variant) -> String {
    match variant {
        Variant::Light => "rgba(00000066)".into(),
        Variant::Dark => "rgba(1a1a1aee)".into(),
    }
}

/// `decoration` keys that follow `rounding` (blur and shadow). The shadow colour always comes
/// from the theme variant; `enabled` only when `look.shadow` is set.
pub(super) fn emit_decoration_extras(out: &mut String, look: &Look, theme: &Theme) {
    let mut blur = Vec::new();
    if let Some(b) = look.blur {
        blur.push(format!("enabled = {b}"));
    }
    if let Some(n) = look.blur_size {
        blur.push(format!("size = {n}"));
    }
    if let Some(n) = look.blur_passes {
        blur.push(format!("passes = {n}"));
    }
    if !blur.is_empty() {
        let _ = writeln!(out, "        blur = {{ {} }},", blur.join(", "));
    }
    let mut shadow = Vec::new();
    if let Some(s) = look.shadow {
        shadow.push(format!("enabled = {s}"));
    }
    shadow.push(format!(
        "color = {}",
        lua_string(&shadow_rgba(theme.variant))
    ));
    let _ = writeln!(out, "        shadow = {{ {} }},", shadow.join(", "));
    if let Some(d) = look.dim_inactive {
        let _ = writeln!(out, "        dim_inactive = {d},");
    }
    if let Some(d) = look.dim_strength {
        let _ = writeln!(out, "        dim_strength = {d:?},");
    }
    // Only when on: the option is new in Hyprland 0.57, and an older one would refuse the file.
    if look.wobble == Some(true) {
        let _ = writeln!(out, "        wobble = {{ enabled = true }},");
    }
}

/// `misc`: never Hyprland's own logo or wallpapers, and the theme's background behind the
/// wallpaper (what shows before the shell draws one). base.lua sets the first two as well; they
/// are repeated here so the Hyprland teardrop stays away even when base.lua fails to load.
pub(super) fn emit_misc(out: &mut String, theme: &Theme) {
    let _ = writeln!(
        out,
        "    misc = {{ disable_hyprland_logo = true, force_default_wallpaper = 0, background_color = {} }},",
        lua_string(&theme.colors.bg.rgba(0xff))
    );
}

/// `group` and `groupbar` colours from the theme (Hyprland defaults otherwise ignore uQ tokens).
pub(super) fn emit_group(out: &mut String, theme: &Theme) {
    let c = &theme.colors;
    let _ = writeln!(out, "    group = {{");
    let _ = writeln!(out, "        col = {{");
    let _ = writeln!(
        out,
        "            border_active = {},",
        lua_string(&c.accent.rgba(0xff))
    );
    let _ = writeln!(
        out,
        "            border_inactive = {},",
        lua_string(&c.border.rgba(0xaa))
    );
    let _ = writeln!(
        out,
        "            border_locked_active = {},",
        lua_string(&c.warning.rgba(0xff))
    );
    let _ = writeln!(
        out,
        "            border_locked_inactive = {},",
        lua_string(&c.border.rgba(0xaa))
    );
    let _ = writeln!(out, "        }},");
    let _ = writeln!(out, "        groupbar = {{");
    let _ = writeln!(out, "            col = {{");
    let _ = writeln!(
        out,
        "                active = {},",
        lua_string(&c.accent.rgba(0xff))
    );
    let _ = writeln!(
        out,
        "                inactive = {},",
        lua_string(&c.surface.rgba(0xff))
    );
    let _ = writeln!(
        out,
        "                locked_active = {},",
        lua_string(&c.warning.rgba(0xff))
    );
    let _ = writeln!(
        out,
        "                locked_inactive = {},",
        lua_string(&c.surface_alt.rgba(0xff))
    );
    let _ = writeln!(out, "            }},");
    let _ = writeln!(
        out,
        "            font_family = {},",
        lua_string(&theme.fonts.ui)
    );
    let _ = writeln!(
        out,
        "            text_color = {},",
        lua_string(&c.accent_text.rgba(0xff))
    );
    let _ = writeln!(
        out,
        "            text_color_inactive = {},",
        lua_string(&c.text_muted.rgba(0xff))
    );
    let _ = writeln!(out, "        }},");
    let _ = writeln!(out, "    }},");
}

/// The `animations`, `dwindle`, `master` and `scrolling` tables of `hl.config`.
pub(super) fn emit_option_tables(out: &mut String, look: &Look, lo: &LayoutOptions) {
    if let Some(a) = look.animations {
        let _ = writeln!(out, "    animations = {{ enabled = {a} }},");
    }
    let d = &lo.dwindle;
    let mut dwindle = Vec::new();
    if let Some(b) = d.preserve_split {
        dwindle.push(format!("preserve_split = {b}"));
    }
    if let Some(b) = d.smart_split {
        dwindle.push(format!("smart_split = {b}"));
    }
    if let Some(f) = d.force_split {
        dwindle.push(format!("force_split = {}", f.as_int()));
    }
    table(out, "dwindle", &dwindle);
    let m = &lo.master;
    let mut master = Vec::new();
    if let Some(f) = m.mfact {
        master.push(format!("mfact = {f:?}"));
    }
    if let Some(s) = m.new_status {
        master.push(format!("new_status = {}", lua_string(s.as_str())));
    }
    if let Some(o) = m.orientation {
        master.push(format!("orientation = {}", lua_string(o.as_str())));
    }
    table(out, "master", &master);
    let s = &lo.scrolling;
    let mut scrolling = Vec::new();
    if let Some(w) = s.column_width {
        scrolling.push(format!("column_width = {w:?}"));
    }
    if let Some(b) = s.fullscreen_on_one_column {
        scrolling.push(format!("fullscreen_on_one_column = {b}"));
    }
    table(out, "scrolling", &scrolling);
}

fn table(out: &mut String, name: &str, entries: &[String]) {
    if !entries.is_empty() {
        let _ = writeln!(out, "    {name} = {{ {} }},", entries.join(", "));
    }
}

/// `hl.curve` and `hl.animation` calls, with speeds divided by `look.animation_speed`.
pub(super) fn emit_animations(out: &mut String, look: &Look) {
    let scale = look.animation_speed.unwrap_or(1.0);
    let pt = |x: f64, y: f64| format!("{{{}, {}}}", num(x), num(y));
    let first: Vec<String> = CURVES.iter().map(|(_, p)| pt(p[0], p[1])).collect();
    let second: Vec<String> = CURVES.iter().map(|(_, p)| pt(p[2], p[3])).collect();
    let w1 = first.iter().map(String::len).max().unwrap_or(0) + 2;
    let w2 = second.iter().map(String::len).max().unwrap_or(0) + 1;
    let w0 = CURVES.iter().map(|(n, _)| n.len()).max().unwrap_or(0) + 3;
    for (i, (name, _)) in CURVES.iter().enumerate() {
        let _ = writeln!(
            out,
            "hl.curve({:<w0$} {{ type = \"bezier\", points = {{ {:<w1$}{:<w2$}}} }})",
            format!("{},", lua_string(name)),
            format!("{},", first[i]),
            second[i],
        );
    }
    let bounce = look.bounce == Some(true);
    if bounce {
        let (name, mass, stiffness, damping) = SPRING;
        let _ = writeln!(
            out,
            "hl.curve({}, {{ type = \"spring\", mass = {}, stiffness = {}, damping = {} }})",
            lua_string(name),
            num(mass),
            num(stiffness),
            num(damping)
        );
    }
    out.push('\n');
    let speeds: Vec<String> = ANIMATION_LEAVES
        .iter()
        .map(|(_, s, _, _)| num(round2(s / scale).max(0.1)))
        .collect();
    // (curve key, curve name) per leaf.
    let curves: Vec<(&str, &str)> = ANIMATION_LEAVES
        .iter()
        .map(|(leaf, _, bezier, _)| {
            if bounce && SPRING_LEAVES.contains(leaf) {
                ("spring", SPRING.0)
            } else {
                ("bezier", *bezier)
            }
        })
        .collect();
    let style_of = |leaf: &str, style: Option<&'static str>| match leaf {
        "windowsIn" | "windowsOut" => look.window_animation.map(|a| a.style()).or(style),
        "workspaces" => look.workspace_animation.map(|a| a.style()).or(style),
        _ => style,
    };
    let wl = ANIMATION_LEAVES
        .iter()
        .map(|l| l.0.len())
        .max()
        .unwrap_or(0)
        + 3;
    let ws = speeds.iter().map(String::len).max().unwrap_or(0) + 1;
    let wb = curves.iter().map(|c| c.1.len()).max().unwrap_or(0) + 3;
    for (((leaf, _, _, style), speed), (key, curve)) in
        ANIMATION_LEAVES.iter().zip(&speeds).zip(&curves)
    {
        let mut line = format!(
            "hl.animation({{ leaf = {:<wl$} enabled = true, speed = {:<ws$} {key} = ",
            format!("{},", lua_string(leaf)),
            format!("{speed},"),
        );
        match style_of(leaf, *style) {
            Some(st) => {
                let _ = write!(
                    line,
                    "{:<wb$} style = {} }})",
                    format!("{},", lua_string(curve)),
                    lua_string(st)
                );
            }
            None => {
                let _ = write!(line, "{} }})", lua_string(curve));
            }
        }
        let _ = writeln!(out, "{line}");
    }
}

#[cfg(test)]
mod tests;
