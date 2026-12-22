import QtQuick

// Tells Bridge which window uQ is taking a picture of, so that it isn't mistaken for someone
// sharing the screen (logic/sharing.js). Bind `source` to the ScreencopyView's captureSource.
QtObject {
    id: own

    property var source: null
    readonly property string wanted: source ? "=" + String(source.title || "") : ""
    // What Bridge was told, to take back exactly that.
    property string told: ""

    function tell(now) {
        if (now === own.told)
            return;
        if (own.told !== "")
            Bridge.ownPicture(own.told.slice(1), false);
        own.told = now;
        if (now !== "")
            Bridge.ownPicture(now.slice(1), true);
    }

    onWantedChanged: tell(wanted)
    Component.onCompleted: tell(wanted)
    Component.onDestruction: tell("")
}
