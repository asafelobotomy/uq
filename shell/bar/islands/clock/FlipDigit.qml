import QtQuick
import "../../../core"

// One card of the flip clock. When `value` changes, the top half of the old figure folds down
// over the new one (Motion.slow), then the bottom half of the new figure lands (Motion.slow).
// Under reduced motion both are 0 ms, so the figure just changes.
Item {
    id: card

    property string value: ""
    // What the card showed before the flip in progress; equal to `value` when it is at rest.
    property string from: ""
    property string last: ""
    property bool ready: false
    readonly property real half: height / 2
    readonly property bool flipping: flip.running

    implicitWidth: probe.implicitWidth + 4
    implicitHeight: probe.implicitHeight + 6

    Component.onCompleted: {
        from = value;
        last = value;
        ready = true;
    }
    onValueChanged: {
        if (!ready || value === last)
            return;
        from = last;
        last = value;
        if (Motion.slow === 0) {
            from = value;
            return;
        }
        upper.angle = 0;
        lower.angle = 90;
        flip.restart();
    }

    // The width of the widest figure, so cards don't change size as figures do.
    UqText {
        id: probe
        visible: false
        text: "0"
        baseFamily: Theme.fontMono
        baseBold: true
    }

    // Half a card: the top or the bottom of `text`'s card, cut at the hinge.
    component Half: Item {
        id: half
        property string text: ""
        property bool lower: false
        // 0 (flat) to 1 (edge on): how much the flap is shaded as it turns.
        property real shade: 0
        y: lower ? card.half : 0
        width: card.width
        height: card.half
        clip: true
        Rectangle {
            y: half.lower ? -card.half : 0
            width: card.width
            height: card.height
            radius: Math.min(Theme.radiusInner, 3)
            color: Theme.overlay
            UqText {
                anchors.centerIn: parent
                text: half.text
                baseFamily: Theme.fontMono
                baseBold: true
                elide: Text.ElideNone
            }
            Rectangle {
                anchors.fill: parent
                radius: parent.radius
                color: Theme.bg
                opacity: half.shade * 0.5
            }
        }
    }

    Half { text: card.value }
    Half {
        text: card.from
        lower: true
    }
    Half {
        objectName: "flapUpper"
        visible: card.flipping && upper.angle > -90
        text: card.from
        shade: -upper.angle / 90
        transform: Rotation {
            id: upper
            origin.x: card.width / 2
            origin.y: card.half
            axis { x: 1; y: 0; z: 0 }
        }
    }
    Half {
        objectName: "flapLower"
        visible: card.flipping && lower.angle < 90
        text: card.value
        lower: true
        shade: lower.angle / 90
        transform: Rotation {
            id: lower
            origin.x: card.width / 2
            origin.y: 0
            axis { x: 1; y: 0; z: 0 }
            angle: 90
        }
    }
    // The hinge.
    Rectangle {
        y: Math.round(card.half) - 0.5
        width: card.width
        height: 1
        color: Theme.surface
    }

    SequentialAnimation {
        id: flip
        NumberAnimation { target: upper; property: "angle"; from: 0; to: -90; duration: Motion.slow; easing.type: Motion.easingExit }
        NumberAnimation { target: lower; property: "angle"; from: 90; to: 0; duration: Motion.slow; easing.type: Motion.easing }
        ScriptAction { script: card.from = card.value }
    }
}
