import QtQuick

// Tells Bridge which window uQ is taking a picture of, so that it isn't mistaken for someone
// sharing the screen (logic/sharing.js). Bind `window` to the HyprlandToplevel while a
// ScreencopyView has it as its captureSource, and to null otherwise.
QtObject {
    id: own

    property var window: null
    readonly property string wanted: window ? String(window.address) : ""
    // What Bridge was told, to take back exactly that.
    property string told: ""

    function tell(now) {
        if (now === own.told)
            return;
        if (own.told !== "")
            Bridge.ownPicture(own.told, "", false);
        own.told = now;
        if (now !== "")
            Bridge.ownPicture(now, String(own.window.title || ""), true);
    }

    onWantedChanged: tell(wanted)
    Component.onCompleted: tell(wanted)
    Component.onDestruction: tell("")
}
