// Appearance › Fonts › Text drawing: smooth edges, how hard letters snap to pixels, and the
// screen's colour stripe order, for every app (uqd writes fontconfig, KDE's and GNOME's keys).
// Apps already open pick up a change when they next start.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsCard {
    id: card

    // Passed in from FontsTab.qml.
    property var page

    readonly property var hintings: [
        { id: "none", name: "None" },
        { id: "slight", name: "Slight" },
        { id: "medium", name: "Medium" },
        { id: "full", name: "Full" }
    ]
    readonly property var orders: [
        { id: "none", name: "Off (greys only)" },
        { id: "rgb", name: "Red, green, blue" },
        { id: "bgr", name: "Blue, green, red" },
        { id: "vrgb", name: "Red, green, blue (top to bottom)" },
        { id: "vbgr", name: "Blue, green, red (top to bottom)" }
    ]
    readonly property string hinting: String(page.appearance.font_hinting || "slight")
    readonly property string order: String(page.appearance.font_subpixel || "none")
    readonly property bool smooth: page.appearance.font_antialias !== false

    title: "Text drawing"
    iconName: "format-text-color"

    SettingRow {
        settingId: "font-antialias"
        iconName: "format-text-bold"
        label: "Smooth edges"
        help: "Softens the edges of letters so they look less jagged. Off draws hard pixel edges, which some people find sharper at small sizes."
        highlight: App.highlight
        enabled: page.ready
        Layout.fillWidth: true
        QQC2.Switch {
            id: aa
            objectName: "fontAntialias"
            checked: card.smooth
            Accessible.name: "Smooth edges"
            onToggled: {
                page.field("font_antialias", aa.checked);
                aa.checked = Qt.binding(() => card.smooth);
            }
        }
    }
    SettingRow {
        settingId: "font-hinting"
        iconName: "snap-nodes-cusp"
        label: "Snap letters to pixels"
        help: "How hard letters are pulled onto the screen's pixel grid. Slight keeps their shape and is right for most screens; Full is crisper but changes their shape; None keeps the exact shape and looks softer."
        highlight: App.highlight
        enabled: page.ready
        Layout.fillWidth: true
        RowLayout {
            spacing: Kirigami.Units.smallSpacing
            QQC2.ButtonGroup {
                id: hintGroup
            }
            Repeater {
                model: card.hintings
                ChoiceButton {
                    required property var modelData
                    objectName: "hinting-" + modelData.id
                    label: modelData.name
                    checkable: true
                    checked: card.hinting === modelData.id
                    QQC2.ButtonGroup.group: hintGroup
                    onClicked: page.field("font_hinting", modelData.id)
                }
            }
        }
    }
    SettingRow {
        settingId: "font-subpixel"
        iconName: "video-display"
        label: "Colour stripes"
        help: "Uses the red, green and blue stripes of each pixel to make text look sharper on LCD screens. Pick the order your screen uses: most are red, green, blue. Leave it off for OLED screens, high-resolution screens and screens turned sideways, where it can leave coloured fringes."
        highlight: App.highlight
        enabled: page.ready && card.smooth
        Layout.fillWidth: true
        UqComboBox {
            id: orderBox
            objectName: "fontSubpixel"
            model: card.orders.map(o => o.name)
            currentIndex: Math.max(0, card.orders.findIndex(o => o.id === card.order))
            Accessible.name: "Colour stripes"
            Layout.preferredWidth: Kirigami.Units.gridUnit * 13
            onActivated: index => {
                page.field("font_subpixel", card.orders[index].id);
                orderBox.currentIndex = Qt.binding(() => Math.max(0, card.orders.findIndex(o => o.id === card.order)));
            }
        }
    }
    UqLabel {
        text: "Apps already open use the new drawing when they next start."
        wrapMode: Text.Wrap
        opacity: 0.7
        Layout.fillWidth: true
        Layout.leftMargin: Kirigami.Units.largeSpacing
    }
}
