pragma Singleton
import QtQuick

// What the keyboard and the controller ask of the shell beyond its own surfaces: the window
// switcher, walking the bar, the window's menu and arranging a window. InputRoutes.qml turns
// shortcuts, uqpad's events and Hyprland's custom events into these; the surfaces listen. Pure
// QML, so it loads under qmltestrunner.
QtObject {
    id: root

    // The switcher: "next" (Alt+Tab; opens it on the window used before), "prev"
    // (Alt+Shift+Tab), "toggle" (the controller's home button: open and stay open), "pick"
    // (Alt came up) or "cancel".
    signal switcher(string how)
    // Super+Tab: the overview of every workspace (overview/Overview.qml), open or closed.
    signal overview()
    // Super+/: the shortcut guide (keys/ShortcutGuide.qml), open or closed.
    signal shortcutGuide()
    // look=see>do_'s Next wallpaper: every slideshow moves on (wallpaper/Wallpaper.qml).
    signal nextWallpaper()
    // SUPER+B: walk the bar on the focused monitor with the arrow keys.
    signal barFocus()
    // Alt+Space: open the focused window's menu (the Open windows island's, on the focused
    // monitor's bar).
    signal windowMenu()
    // A keyboard-only surface (the switcher cancelled, the bar walk left) has gone: the keyboard
    // goes back to `address`, the window that had it. Hyprland would give it to whatever window
    // is under the pointer, which by keyboard alone is anywhere.
    signal giveBack(string address)

    // uqRadial, the ring of shortcuts (SUPER+` or a controller's left-stick click): "toggle",
    // "open" or "close".
    signal radial(string how)
    // Run one of the shell's own doors by the name of its `uq:<name>` global shortcut
    // ("appmenu", "mute", "media-next"…): uqRadial's items. The route that owns the shortcut
    // listens.
    signal shortcut(string name)
    property bool radialOpen: false

    // A window is being moved or resized with the arrow keys (the uq_arrange key mode), and
    // whether the arrows move it ("move") or resize it ("size").
    property bool arranging: false
    property string arrangeMode: "move"

    // The switcher is showing: the bar walk and the window menu keep out of its way.
    property bool switching: false
    // When Alt last came up with no switcher showing (ms, Date.now()). Alt+Tab reaches the shell
    // through the global-shortcuts protocol and Alt's release through Hyprland's event socket,
    // which can overtake it: a quick Alt+Tab then finds Alt already up (Switcher.show).
    property real altUpAt: 0
    // When the switcher last closed: it may have seen Alt come up itself (it has the keyboard),
    // and the same release then arrives again as an event, which says nothing new.
    property real switchedAt: 0
    // How recent that release must be to count as the end of the Alt+Tab just pressed.
    readonly property int altUpGrace: 250
}
