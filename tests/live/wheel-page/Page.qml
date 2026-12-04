// scripts/wheel-live.sh: one of every control the wheel would change, on a page long enough to
// scroll. Each control prints its value when it changes, and a timer prints where each control
// is in the window, so the script can aim at it and see whether the page moved.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings

SettingsPage {
    id: page
    pageId: "wheeltest"
    title: "Wheel test"

    property var ctx
    property string highlight

    function where(name, item) {
        const p = item.mapToItem(null, item.width / 2, item.height / 2);
        console.log("WHEELTEST at", name, Math.round(p.x), Math.round(p.y));
    }
    Timer {
        interval: 250
        running: true
        repeat: true
        onTriggered: {
            page.where("combo", combo);
            page.where("slider", valueSlider.slider);
            page.where("spin", spin);
            page.where("plainSlider", plainSlider);
            page.where("tabs", tabs);
            page.where("gap", gap);
        }
    }

    SettingsTab {
        title: "Controls"
        SettingsCard {
            title: "Controls"
            SettingRow {
                label: "Combo box"
                UqComboBox {
                    id: combo
                    model: ["One", "Two", "Three", "Four", "Five"]
                    currentIndex: 2
                    onCurrentIndexChanged: console.log("WHEELTEST changed combo", currentIndex)
                }
            }
            ValueSlider {
                id: valueSlider
                label: "Slider row"
                value: 0.5
                onChosen: v => console.log("WHEELTEST changed slider", v)
            }
            SettingRow {
                label: "Spin box"
                QQC2.SpinBox {
                    id: spin
                    from: 0
                    to: 100
                    value: 50
                    onValueChanged: console.log("WHEELTEST changed spin", value)
                }
            }
            SettingRow {
                label: "Plain slider"
                QQC2.Slider {
                    id: plainSlider
                    from: 0
                    to: 10
                    stepSize: 1
                    value: 5
                    onValueChanged: console.log("WHEELTEST changed plainSlider", value)
                }
            }
            SettingRow {
                label: "Tab bar"
                QQC2.TabBar {
                    id: tabs
                    currentIndex: 1
                    onCurrentIndexChanged: console.log("WHEELTEST changed tabs", currentIndex)
                    QQC2.TabButton { text: "A" }
                    QQC2.TabButton { text: "B" }
                    QQC2.TabButton { text: "C" }
                }
            }
            SettingRow {
                label: "Nothing here"
                Item {
                    id: gap
                    implicitWidth: 40
                    implicitHeight: 24
                }
            }
        }
        Repeater {
            model: 12
            SettingsCard {
                required property int index
                title: "More settings " + (index + 1)
                SwitchRow { label: "A switch" }
                SwitchRow { label: "Another switch" }
            }
        }
    }
}
