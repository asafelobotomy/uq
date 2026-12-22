//@ pragma UseQApplication
import QtQuick
import Quickshell
import Quickshell.Hyprland
import "core"
import "bar"
import "launcher"
import "osd"
import "notif"
import "notif/builtin"
import "session"
import "idle"
import "power"
import "pick"
import "screenshot"
import "wallpaper"
import "edge"
import "corners"
import "windows"
import "services"
import "desktop"
import "clip"
import "osk"
import "input"
import "keys"
import "overview"
import "timers"

ShellRoot {
    // NotifBackend is a lazily created singleton: this binding touches it so it picks a backend
    // (and the built-in server registers) at startup, not when something first reads it. Keep it:
    // NotifBackend's Binding is what sets Builtin.wanted, so without this reference nothing would
    // create the singleton before something binds to Builtin.
    readonly property var notifBackend: NotifBackend
    // Session is lazy too: touch it at startup so its Bridge connections (LockState recovery,
    // PrepareForSleep, logind Lock) run before anything else uses it.
    readonly property var session: Session

    Component.onCompleted: Quickshell.watchFiles = false

    BridgeIo {}
    ThemeIo {}
    LauncherStateIo {}
    StaleAppsIo {}

    Connections {
        target: Hyprland
        function onRawEvent(event) { Bridge.handleRawEvent(event.name, event.data); }
    }

    // The wallpaper layer, one window per screen.
    Variants {
        model: Quickshell.screens
        delegate: Wallpaper {}
    }
    // "From wallpaper" accents: the main screen's wallpaper colours, sent to uqd.
    AccentSampler {}

    // The clipboard history (uqlip), on SUPER+SHIFT+V.
    ClipPopup {}

    // The right-click menu on empty desktop space (opened from the wallpaper layer).
    DesktopMenu {}

    // The bars: every screen, or the ones Settings chose (Outputs.barScreens returns the
    // ShellScreen objects themselves, so Variants keeps each bar while its screen stays).
    Variants {
        model: Outputs.barScreens(Quickshell.screens)
        delegate: Bar {}
    }

    // One look=see>do_ and one app menu (not per screen): they move to the focused monitor.
    Launchers {}

    // The volume, mic and brightness keys, their OSD source, and the fallback OSD window.
    OsdRoutes {}
    // The media keys (next, play/pause, previous) to the playing player.
    MediaRoutes {}
    OsdWatch {}
    Osd {}
    // Charger and battery sounds, and the low-battery warning.
    BatteryWatch {}
    // How many notifications came in while locked, for the lock screen.
    LockNotes {}

    // The built-in notification server's popups and centre (used when NotifBackend picks it).
    Popups {}
    Centre {}

    // Idle stages (dim, lock, screens off, suspend on battery) and the dim overlay windows.
    Idle {}

    // The polkit authentication agent and its dialog (on the focused monitor).
    PolkitAgent {}
    UsbPrompt {}

    // The screen-edge tabs for the window or workspace beside this one (shell.edge_indicators).
    EdgeIndicators {}

    // What the pointer does in the corners of the screen (corners.*).
    Corners {}

    // Floating windows kept inside their screen, never cut off (shell.fit_windows).
    FitWindows {}

    // uQ's close button on floating windows that have none, and Esc on popup windows
    // (shell.close_buttons, shell.esc_close).
    WindowButtons {}

    // Screens in the scrolling layout: a window opened from a Full column gets a Full screen of
    // its own after it, one opened from a Half column is Half, and a lone window is Full.
    ColumnPolicy {}

    // The gaps between tiled windows can be dragged to resize them.
    ResizeGrips {
        id: resizeGrips
    }
    // Paused while a gap grip is dragged or the pointer has hold of a window (Super+drag).
    ScreenPages {
        paused: resizeGrips.dragging || WindowDrag.active
    }

    // The full-screen "click a window" overlay for the rules editor's Pick a window.
    PickOverlay {}

    // The floating preview a screenshot ends in (copy, discard), shown by `uq-screenshot`.
    ShotPreview {
        id: shotPreview
        onOpened: foundCard.close()
    }
    // A screenshot in a few seconds: the countdown.
    Countdown {}
    // A timer or an alarm that rings: Stop, or 5 more minutes.
    RingCard {}
    // What `uqctl read` found on the screen or in a screenshot: text and QR codes, copied.
    FoundCard {
        id: foundCard
        onOpened: shotPreview.close()
    }
    // The area picker for screenshots (Print) and recordings (Shift+Print), in place of slurp.
    AreaPicker {
        onOpened: {
            shotPreview.close();
            foundCard.close();
        }
    }

    // The on-screen keyboard and the line to uqpad, which types for it and reads game
    // controllers (osk/). The toast says when the controller is left to a game.
    PadLinkIo {}
    OskRoutes {}
    Osk {}
    PadToast {}

    // The same desktop from the keyboard alone or a controller (input/): the window switcher
    // (Alt+Tab, the home button), the arrange card (SUPER+R), the button guide (hold Select) and
    // uqRadial, the ring of shortcuts (SUPER+`, the left stick's click).
    InputRoutes {}
    Switcher {}
    Overview {}
    ShortcutGuide {}
    ArrangeHud {}
    PadGuide {}
    Radial {}

    // Welcome in Settings, once, on the first login (Phase 5 spec §5.1).
    WelcomeTrigger {}
}
