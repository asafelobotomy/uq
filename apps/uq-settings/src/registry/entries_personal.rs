//! Search entries for the Personal pages: appearance, wallpaper, look and accessibility.

use super::*;

pub(crate) static APPEARANCE_SETTINGS: [SearchEntry; 21] = [
    entry(
        "theme",
        "Theme",
        &["colors", "colours", "palette", "scheme"],
    ),
    entry(
        "variant",
        "Light or dark",
        &["variant", "mode", "dark mode", "light mode"],
    ),
    entry(
        "schedule",
        "Switch automatically",
        &["schedule", "sunrise", "sunset", "time", "auto"],
    ),
    entry(
        "accent",
        "Accent colour",
        &[
            "accent",
            "highlight",
            "color",
            "colour",
            "wallpaper",
            "tint",
            "selection",
        ],
    ),
    entry(
        "day-theme",
        "Day theme",
        &["light theme", "morning", "sunrise", "day", "global theme"],
    ),
    entry(
        "night-theme",
        "Night theme",
        &["dark theme", "evening", "sunset", "night", "global theme"],
    ),
    entry(
        "ui-font",
        "Interface font",
        &["typeface", "text", "system font"],
    ),
    entry(
        "mono-font",
        "Monospace font",
        &["typeface", "terminal", "code"],
    ),
    entry(
        "font-size",
        "Font size",
        &["text size", "scale", "bigger text"],
    ),
    entry(
        "font-antialias",
        "Smooth edges",
        &[
            "antialiasing",
            "anti-aliasing",
            "smooth text",
            "font rendering",
            "jagged",
        ],
    ),
    entry(
        "font-hinting",
        "Snap letters to pixels",
        &[
            "hinting",
            "hint style",
            "crisp text",
            "font rendering",
            "sharp",
        ],
    ),
    entry(
        "font-subpixel",
        "Colour stripes",
        &[
            "subpixel",
            "sub-pixel",
            "rgb",
            "bgr",
            "cleartype",
            "font rendering",
            "lcd",
        ],
    ),
    entry("cursor-theme", "Cursor theme", &["mouse", "pointer"]),
    entry(
        "cursor-size",
        "Cursor size",
        &["mouse", "pointer", "bigger cursor"],
    ),
    entry(
        "icon-theme",
        "Icon theme",
        &[
            "icons",
            "symbols",
            "icon pack",
            "papirus",
            "breeze",
            "tango",
            "cc0",
            "uq ring",
            "uq island",
            "uq line",
        ],
    ),
    entry(
        "theme-apps",
        "Theme other apps",
        &[
            "qt", "gtk", "kde", "qt6ct", "flatpak", "colours", "colors", "apps", "match",
        ],
    ),
    entry(
        "qt-style",
        "Qt app style",
        &["kvantum", "qt", "widgets", "style", "uq", "fusion", "match"],
    ),
    entry(
        "theme-new",
        "New theme from this one",
        &["custom", "create", "colours", "colors", "edit", "make"],
    ),
    entry(
        "theme-save-look",
        "Save my look as a theme",
        &[
            "global theme",
            "save",
            "custom",
            "create",
            "current look",
            "make",
        ],
    ),
    entry(
        "theme-import",
        "Import a theme",
        &["share", "file", "load", "open", "uqtheme"],
    ),
    entry(
        "theme-export",
        "Export a theme",
        &["share", "file", "save", "backup", "uqtheme"],
    ),
];

pub(crate) static WALLPAPER_SETTINGS: [SearchEntry; 11] = [
    entry(
        "wallpaper-display",
        "Wallpaper display",
        &["monitor", "screen", "each display", "per display"],
    ),
    entry(
        "wallpaper-image",
        "Wallpaper image",
        &["background", "picture", "desktop background", "photo"],
    ),
    entry(
        "wallpaper-fit",
        "Wallpaper fit",
        &["fill", "stretch", "center", "tile", "scale", "span"],
    ),
    entry(
        "wallpaper-slideshow",
        "Wallpaper slideshow folder",
        &["folder", "rotate", "cycle", "slideshow", "background"],
    ),
    entry(
        "wallpaper-interval",
        "Slideshow interval",
        &["change every", "minutes", "rotate", "time"],
    ),
    entry(
        "wallpaper-color",
        "Background colour",
        &["color", "solid", "fallback", "backdrop"],
    ),
    entry(
        "wallpaper-collection",
        "uQ's wallpapers",
        &[
            "collection",
            "gallery",
            "free wallpapers",
            "cc0",
            "pictures",
            "photos",
            "paintings",
        ],
    ),
    entry(
        "wallpaper-shuffle",
        "Shuffle the slideshow",
        &["random", "order", "slideshow"],
    ),
    entry(
        "wallpaper-timer",
        "Change the wallpaper on a timer",
        &["interval", "slideshow", "rotate"],
    ),
    entry(
        "wallpaper-change-on",
        "Change the wallpaper at login, waking or locking",
        &["login", "wake", "resume", "lock", "events"],
    ),
    entry(
        "wallpaper-presets",
        "Wallpaper rules",
        &[
            "time of day",
            "seasons",
            "dates",
            "schedule",
            "dark",
            "light",
            "battery",
            "night",
            "morning",
            "evening",
            "weekend",
            "do not disturb",
        ],
    ),
];

pub(crate) static LOOK_SETTINGS: [SearchEntry; 24] = [
    entry(
        "gaps-inner",
        "Gaps between windows",
        &["gap", "spacing", "padding", "inner"],
    ),
    entry(
        "gaps-outer",
        "Gaps around the screen",
        &["gap", "margin", "outer", "edge"],
    ),
    entry(
        "border-width",
        "Window border width",
        &["outline", "frame", "thickness"],
    ),
    entry(
        "rounding",
        "Corner rounding",
        &["radius", "round corners", "corners"],
    ),
    entry(
        "scrollbar-width",
        "Scroll bar width",
        &["scrollbar", "thin", "wide", "scrolling", "slider"],
    ),
    entry(
        "scrollbar-autohide",
        "Hide scroll bars when not scrolling",
        &["scrollbar", "auto hide", "overlay", "fade", "idle"],
    ),
    entry(
        "blur",
        "Blur behind windows",
        &["frosted", "glass", "transparency"],
    ),
    entry(
        "blur-size",
        "Blur size",
        &["blur radius", "frosted", "strength"],
    ),
    entry(
        "blur-passes",
        "Blur passes",
        &["blur quality", "frosted", "iterations"],
    ),
    entry("shadow", "Window shadows", &["drop shadow", "depth"]),
    entry(
        "animations",
        "Animations",
        &["motion", "transitions", "effects"],
    ),
    entry(
        "animation-speed",
        "Animation speed",
        &["faster", "slower", "motion", "transitions"],
    ),
    entry(
        "window-animation",
        "How windows open and close",
        &["animation style", "pop", "slide", "unfold", "transitions"],
    ),
    entry(
        "workspace-animation",
        "How workspaces switch",
        &["animation style", "slide", "fade", "transitions"],
    ),
    entry(
        "bounce",
        "Springy windows",
        &["spring", "bounce", "overshoot", "animation"],
    ),
    entry(
        "dim-inactive",
        "Dim windows without focus",
        &["dimming", "darken", "inactive", "focus"],
    ),
    entry(
        "dim-strength",
        "How much to dim",
        &["dimming", "darken", "inactive"],
    ),
    entry(
        "wobble",
        "Wobbly windows",
        &["jelly", "compiz", "wobble", "effects"],
    ),
    entry(
        "reduce-motion",
        "Reduce motion",
        &["animations", "accessibility", "fade", "motion sickness"],
    ),
    entry(
        "default-layout",
        "Default layout",
        &[
            "tiling",
            "dwindle",
            "master",
            "scrolling",
            "monocle",
            "grid",
            "columns",
        ],
    ),
    entry(
        "workspace-layouts",
        "Layout for each workspace",
        &["tiling", "workspace rules", "per workspace"],
    ),
    entry(
        "dwindle-options",
        "Dwindle layout options",
        &["split", "tiling", "preserve split"],
    ),
    entry(
        "master-options",
        "Master layout options",
        &["master", "mfact", "orientation", "stack"],
    ),
    entry(
        "scrolling-options",
        "Scrolling layout options",
        &["columns", "column width", "tiling"],
    ),
];

pub(crate) static ACCESSIBILITY_SETTINGS: [SearchEntry; 4] = [
    entry(
        "screen-zoom",
        "Screen zoom",
        &["magnifier", "magnify", "enlarge", "bigger", "low vision"],
    ),
    entry(
        "color-filter",
        "Colour filter",
        &[
            "color blind",
            "colour blind",
            "greyscale",
            "grayscale",
            "invert",
            "black and white",
        ],
    ),
    entry(
        "a11y-reduce-motion",
        "Reduce motion",
        &["animations", "motion sickness", "accessibility"],
    ),
    entry(
        "screen-keyboard",
        "On-screen keyboard",
        &["virtual keyboard", "touch", "controller", "gamepad", "osk"],
    ),
];
