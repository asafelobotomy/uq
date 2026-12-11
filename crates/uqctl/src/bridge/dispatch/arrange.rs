//! `Action::Arrange`: several scrolling layout changes in one `eval`, so Hyprland renders no
//! frame between them and each window animates once, from where it is to where it ends up.

use super::parse::{address, int_in};
use super::*;

/// Where `Arrange` moves a column: `steps` places (negative: left), or to column `index` (from
/// 0, as Hyprland counts the scrolling layout's columns) from wherever it is, given a column of
/// its own first when `promote` and it shares one (a window Hyprland re-tiled into another
/// window's column after a move with the pointer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColMove {
    Steps(i64),
    To { index: i64, promote: bool },
}

pub(crate) fn parse(a: &Value) -> Result<Action, String> {
    let move_col = match a.get("move") {
        None | Some(Value::Null) => None,
        Some(m) if m.get("index").is_some() => Some((
            address(m)?,
            ColMove::To {
                index: int_in(m, "index", 0, 255)?,
                promote: match m.get("promote") {
                    None => false,
                    Some(v) => v.as_bool().ok_or("promote must be a boolean")?,
                },
            },
        )),
        Some(m) => match int_in(m, "steps", -64, 64)? {
            0 => None,
            n => Some((address(m)?, ColMove::Steps(n))),
        },
    };
    let widths = match a.get("widths") {
        None => Vec::new(),
        Some(w) => match w.as_array() {
            Some(list) if list.len() <= 4 => list
                .iter()
                .map(|w| {
                    let full = match w.get("width").and_then(Value::as_str) {
                        Some("full") => true,
                        Some("half") => false,
                        _ => return Err("width must be \"full\" or \"half\"".to_string()),
                    };
                    Ok((address(w)?, full))
                })
                .collect::<Result<_, String>>()?,
            _ => return Err("widths must list up to 4 {address, width}".into()),
        },
    };
    let scroll = match a.get("scroll") {
        None | Some(Value::Null) => None,
        Some(s) => Some((address(s)?, int_in(s, "x", -65_536, 65_536)?)),
    };
    Ok(Action::Arrange {
        workspace: match a.get("workspace") {
            None | Some(Value::Null) => None,
            Some(_) => Some(super::parse::ws_id(a, "workspace")?),
        },
        move_col,
        widths,
        focus: super::parse::address_at(a, "focus")?,
        scroll,
    })
}

/// The Lua inside the script's `run`, after its (empty) steps.
pub(crate) fn body(action: &Action) -> String {
    let Action::Arrange {
        workspace,
        move_col,
        widths,
        focus,
        scroll,
    } = action
    else {
        return String::new();
    };
    let win = |a: &str| lua_string(&format!("address:{a}"));
    let focus_on = |a: &str| {
        format!(
            "return hl.dispatch(hl.dsp.focus({{ window = {} }}))",
            win(a)
        )
    };
    let mut s = String::new();
    if let Some(id) = workspace {
        s.push_str(&format!(
            "  do local ok, w = pcall(hl.get_window, {})\n    \
             if not (ok and w and w.workspace and w.workspace.id == {id}) then return nil end\n  end\n",
            win(focus)
        ));
    }
    for (address, full) in widths {
        // Read before focusing it: a maximized window focused is the one covering the screen,
        // and Hyprland puts that one in place at once (no animation), so a Full window made Half
        // would jump to the whole screen first and shrink from there. So a maximized one is
        // un-maximized where it is, and only then focused for `colresize`. Unreadable counts as
        // 0; fullscreen (2) is left alone.
        let fs_set = |action: &str| {
            format!(
                "return hl.dispatch(hl.dsp.window.fullscreen({{ mode = \"maximized\", action = \"{action}\", window = {} }}))",
                win(address)
            )
        };
        s.push_str(&format!(
            "  do local ok, w = pcall(hl.get_window, {})\n  \
             local fs = ok and w and tonumber(w.fullscreen) or 0\n  if fs == 2 then\n",
            win(address)
        ));
        if *full {
            s.push_str("  elseif fs ~= 1 then\n  ");
            step(&mut s, &fs_set("set"));
        } else {
            s.push_str("  else\n    if fs == 1 then\n    ");
            step(&mut s, &fs_set("unset"));
            s.push_str("    end\n  ");
            step(&mut s, &focus_on(address));
            s.push_str("  ");
            step(
                &mut s,
                "return hl.dispatch(hl.dsp.layout(\"colresize 0.5\"))",
            );
        }
        s.push_str("  end end\n");
    }
    // After the widths: the move focuses the window, which must not be a maximized one then.
    let swap = |dir: &str| {
        format!(
            "return hl.dispatch(hl.dsp.layout({}))",
            lua_string(&format!("swapcol {dir}"))
        )
    };
    match move_col {
        Some((address, ColMove::Steps(steps))) => {
            step(&mut s, &focus_on(address));
            for _ in 0..steps.unsigned_abs() {
                step(&mut s, &swap(if *steps < 0 { "l" } else { "r" }));
            }
        }
        Some((address, ColMove::To { index, promote })) => {
            step(&mut s, &focus_on(address));
            let col = format!(
                "local ok, w = pcall(hl.get_window, {})\n    \
                 local c = ok and w and w.layout and w.layout.column",
                win(address)
            );
            if *promote {
                s.push_str(&format!(
                    "  do {col}\n    if c and c.windows and #c.windows > 1 then\n  "
                ));
                step(&mut s, "return hl.dispatch(hl.dsp.layout(\"promote\"))");
                s.push_str("    end end\n");
            }
            // How far it is from where it goes, read after the promote; at most 64 places.
            s.push_str(&format!(
                "  do {col}\n    local n = c and c.index and math.max(-64, math.min(64, {index} - c.index)) or 0\n    \
                 while n ~= 0 do\n  "
            ));
            s.push_str(
                "    local m = fail(hl.dispatch(hl.dsp.layout(n < 0 and \"swapcol l\" or \"swapcol r\"))); if m then return m end\n      \
                 n = n < 0 and n + 1 or n - 1\n    end end\n",
            );
        }
        None => {}
    }
    step(&mut s, &focus_on(focus));
    if let Some((address, x)) = scroll {
        // The layout's `move` focuses the window it brings into view: `focus` gets it back.
        s.push_str(&format!("  back = {}\n", lua_string(focus)));
        s.push_str(&scroll_lua(address, *x));
    }
    s
}
