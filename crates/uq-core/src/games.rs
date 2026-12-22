//! Which windows are games, by window class: shared by uqpad (which leaves the controller to them)
//! and the profiles that switch themselves.

/// Emulators and game front ends that take the whole controller, by window class (lower case).
const GAME_CLASSES: &[&str] = &[
    "gamescope",
    "retroarch",
    "org.libretro.retroarch",
    "emulationstation",
    "es-de",
    "org.es_de.frontend",
    "dolphin-emu",
    "org.dolphinemu.dolphin-emu",
    "pcsx2-qt",
    "net.pcsx2.pcsx2",
    "rpcs3",
    "net.rpcs3.rpcs3",
    "duckstation-qt",
    "org.duckstation.duckstation",
    "ppsspp",
    "org.ppsspp.ppsspp",
    "ppssppsdl",
    "ppssppqt",
    "cemu",
    "info.cemu.cemu",
    "xemu",
    "app.xemu.xemu",
    "mgba",
    "io.mgba.mgba",
    "melonds",
    "net.kuribo64.melonds",
    "ryujinx",
    "org.ryujinx.ryujinx",
    "eden",
    "azahar",
    "org.azahar_emu.azahar",
    "moonlight",
    "com.moonlight_stream.moonlight",
    "chiaki",
    "io.github.streetpea.chiaki-ng",
    "xonotic-sdl",
    "supertuxkart",
];

/// Whether windows of `class` are games: Steam's own, gamescope, an emulator.
pub fn is_game_class(class: &str) -> bool {
    let class = class.to_ascii_lowercase();
    class.starts_with("steam_app_") || GAME_CLASSES.contains(&class.as_str())
}

/// Whether one of the windows in Hyprland's `clients` reply is a game: by class, or because the
/// window says so itself (the content type a fullscreen game sets).
pub fn any_open(clients: &serde_json::Value) -> bool {
    clients.as_array().into_iter().flatten().any(|c| {
        c["contentType"] == "game"
            || [&c["class"], &c["initialClass"]]
                .iter()
                .any(|v| v.as_str().is_some_and(is_game_class))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_game_is_known_by_its_class_or_its_content_type() {
        assert!(is_game_class("steam_app_620"));
        assert!(is_game_class("RetroArch"));
        assert!(!is_game_class("steam"));
        assert!(!is_game_class("notepad++.exe"));
        assert!(any_open(
            &json!([{"class": "kitty"}, {"class": "steam_app_1", "contentType": "none"}])
        ));
        assert!(any_open(
            &json!([{"class": "mygame", "contentType": "game"}])
        ));
        assert!(!any_open(
            &json!([{"class": "steam", "contentType": "none"}])
        ));
        assert!(!any_open(&json!(null)));
    }
}
