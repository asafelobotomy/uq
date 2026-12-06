"""Which role each sound name plays in a pack, and what a pack falls back to when it has no
sound of its own for a role. Names are uQ's events (crates/uq-core/src/sound/events.rs) plus
the standard names apps commonly ask libcanberra for."""

# sound name -> role
NAMES = {
    "message-new-instant": "notify", "message": "notify", "message-new-email": "mail",
    "uq-notification-urgent": "urgent", "alarm-clock-elapsed": "alarm",
    "phone-incoming-call": "call",
    "dialog-error": "error", "suspend-error": "error", "dialog-warning": "warning",
    "dialog-information": "info", "dialog-question": "question", "window-question": "question",
    "uq-security-threat": "threat", "uq-app-crashed": "crash",
    "desktop-login": "login", "service-login": "login",
    "desktop-logout": "logout", "service-logout": "logout",
    "desktop-screen-lock": "lock", "desktop-screen-unlock": "unlock",
    "suspend-start": "sleep", "suspend-resume": "wake", "count-down": "countdown",
    "device-added": "plug", "device-removed": "unplug", "uq-bluetooth-connected": "bt",
    "power-plug": "charge", "power-unplug": "uncharge",
    "battery-low": "low", "battery-caution": "critical", "battery-full": "full",
    "network-connectivity-established": "net_up", "network-connectivity-lost": "net_down",
    "audio-volume-change": "volume",
    "screen-capture": "shutter", "camera-shutter": "shutter",
    "uq-recording-start": "rec_start", "uq-recording-stop": "rec_stop",
    "item-deleted": "delete", "trash-empty": "empty",
    "uq-clipboard-copy": "copy", "uq-osk-key": "key",
    "window-new": "win_open", "window-close": "win_close",
    "window-minimized": "minimize", "window-unmaximized": "minimize",
    "window-maximized": "maximize", "window-unminimized": "maximize",
    "desktop-switch-right": "switch", "desktop-switch-left": "switch",
    "window-attention": "attention",
    "complete-download": "done", "complete": "done", "complete-copy": "copied",
    "complete-scan": "scanned", "software-update-available": "update",
    "uq-update-done": "updated", "completion-fail": "fail",
    "bell-terminal": "bell", "bell": "bell", "bell-window-system": "bell",
    "completion-success": "cmd_done", "uq-command-failed": "cmd_fail",
    "button-pressed": "button", "menu-click": "button",
    "button-toggle-on": "toggle_on", "button-toggle-off": "toggle_off",
    "menu-popup": "menu",
}

# role -> the role used when a pack has none
FALLBACK = {
    "mail": "notify", "alarm": "urgent", "call": "urgent", "info": "notify",
    "question": "info", "crash": "error", "sleep": "lock", "wake": "unlock",
    "countdown": "warning", "bt": "plug", "charge": "plug", "uncharge": "unplug",
    "critical": "low", "low": "warning", "full": "done", "net_up": "plug",
    "net_down": "unplug", "rec_stop": "done", "rec_start": "button", "delete": "empty",
    "copy": "button", "key": "button", "win_open": "menu", "win_close": "button",
    "minimize": "win_close", "maximize": "win_open", "switch": "volume",
    "attention": "notify", "copied": "done", "scanned": "done", "update": "info",
    "updated": "done", "cmd_done": "done", "cmd_fail": "fail", "toggle_on": "button",
    "toggle_off": "button", "menu": "button", "threat": "error", "unlock": "lock",
}


def role_of(pack: dict, role: str):
    """The pack's spec for this role, following fallbacks; None when nothing fits."""
    seen = set()
    while role and role not in seen:
        if role in pack:
            return role
        seen.add(role)
        role = FALLBACK.get(role)
    return None

# Quiet roles (heard many times a minute) peak lower than the rest.
QUIET = {"volume", "key", "button", "toggle_on", "toggle_off", "menu", "switch", "copy",
         "win_open", "win_close", "minimize", "maximize"}
