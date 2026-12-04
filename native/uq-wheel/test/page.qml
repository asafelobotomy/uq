// A settings page in small: a scrolling column of controls that would each take the wheel.
import QtQuick
import QtQuick.Controls

// An ApplicationWindow, as the apps use: its overlay (where popups go) covers the whole window.
ApplicationWindow {
    id: root
    width: 400
    height: 640
    visible: true
    property alias page: page
    property alias combo: combo
    property alias slider: slider
    property alias spin: spin
    property alias tabs: tabs
    property alias kept: kept
    property alias inner: inner
    property alias loose: loose
    property alias above: above
    property alias under: under

    Flickable {
        id: page
        anchors.fill: parent
        anchors.bottomMargin: 60
        contentHeight: column.height
        clip: true
        Column {
            id: column
            width: page.width
            spacing: 20
            TabBar {
                id: tabs
                width: parent.width
                height: 40
                TabButton { text: "One" }
                TabButton { text: "Two" }
                TabButton { text: "Three" }
                // What the KDE desktop style does: its background takes the wheel.
                background: MouseArea {
                    acceptedButtons: Qt.NoButton
                    onWheel: wheel => tabs.currentIndex = Math.min(2, tabs.currentIndex + 1)
                }
            }
            ComboBox { id: combo; height: 40; wheelEnabled: true; model: ["a", "b", "c", "d"]; currentIndex: 1 }
            Slider {
                id: slider
                height: 40
                from: 0; to: 10; stepSize: 1; value: 5
                wheelEnabled: true
                // And its slider: a MouseArea of its own inside the control.
                MouseArea {
                    anchors.fill: parent
                    acceptedButtons: Qt.NoButton
                    onWheel: wheel => slider.value += 1
                }
            }
            SpinBox { id: spin; height: 40; wheelEnabled: true; from: 0; to: 100; value: 50 }
            Slider {
                id: kept
                property bool uqWheelChanges: true
                height: 40
                from: 0; to: 10; stepSize: 1; value: 5
                wheelEnabled: true
            }
            // A list inside the page, with a control in a row.
            Flickable {
                id: inner
                width: parent.width
                height: 100
                contentHeight: 400
                clip: true
                SpinBox { id: innerSpin; objectName: "innerSpin"; y: 10; height: 40; wheelEnabled: true; value: 7 }
            }
            Item { width: 1; height: 900 }
        }
    }
    // Covers the page without taking the wheel, as a hover or drop area does.
    Item { anchors.fill: parent; z: 5 }
    // A list on top of a control (a popup's list, say): it keeps the wheel.
    Flickable {
        id: above
        x: 300; y: 500; z: 6
        width: 100; height: 80
        contentHeight: 400
    }
    SpinBox { id: under; x: 300; y: 500; width: 100; height: 40; wheelEnabled: true; value: 9 }
    // A control outside any scrolling view: the wheel does nothing there.
    SpinBox { id: loose; anchors.bottom: parent.bottom; height: 40; wheelEnabled: true; value: 3 }
}
