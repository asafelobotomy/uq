// Accessibility: screen zoom, colour filters, reduced motion and the on-screen keyboard in one
// place, with the way to the text and pointer sizes. Everything is a plain setting of the settings service, read and
// written through PrefsModel; a refused change shows why and the control goes back.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../components"

SettingsPage {
    id: page

    readonly property var snap: {
        try {
            return JSON.parse(pm.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property bool ready: App.uqdUp
    readonly property var a11y: snap.a11y || ({})
    readonly property var zoomKeys: (snap.zoom_keys || []).filter(k => k.keys !== "")
    readonly property var filterNames: ({
            greyscale: "Greyscale",
            inverted: "Inverted colours",
            protanopia: "Red and green, for weak red",
            deuteranopia: "Red and green, for weak green",
            tritanopia: "Blue and yellow"
        })

    function set(key, value) {
        pm.setSetting(key, JSON.stringify(value));
    }
    function refresh() {
        pm.refresh();
    }
    /// A zoom factor as people read it: "1×", "2.5×".
    function times(v) {
        return (Math.round(v * 100) / 100) + "×";
    }

    Component.onCompleted: pm.refresh()

    PrefsModel {
        id: pm
    }
    Connections {
        target: App
        function onUqdUpChanged() {
            if (App.uqdUp)
                pm.refresh();
        }
    }

    banners: [
        ErrorCard {
            objectName: "uqdDown"
            visible: !page.ready
            title: "uQ's settings service isn't running"
            detail: "Start the uQ desktop service to change these settings."
            Layout.fillWidth: true
        },
        ErrorCard {
            objectName: "changeError"
            visible: pm.error !== ""
            title: "That change wasn't applied"
            detail: pm.error
            Layout.fillWidth: true
        }
    ]

    SettingsTab {
        title: "Seeing"
        iconName: "preferences-desktop-accessibility"

        SettingsCard {
            title: "Zoom"
            iconName: "zoom-in"
            help: "Makes everything on the screen bigger; the view follows the pointer."

            ValueSlider {
                id: zoomRow
                objectName: "zoom"
                busy: pm.busy
                settingId: "screen-zoom"
                iconName: "zoom-in"
                label: "Screen zoom"
                highlight: App.highlight
                enabled: page.ready
                from: 1
                to: 8
                stepSize: 0.25
                lowLabel: "Off"
                highLabel: "8×"
                value: page.a11y.zoom || 1
                onChosen: v => page.set("a11y.zoom", v)
                Layout.fillWidth: true

                UqLabel {
                    objectName: "zoomValue"
                    text: page.times(zoomRow.slider.value)
                    horizontalAlignment: Text.AlignRight
                    Layout.minimumWidth: Kirigami.Units.gridUnit * 3
                }
            }
            Repeater {
                model: page.zoomKeys
                SettingRow {
                    required property var modelData
                    iconName: "input-keyboard"
                    label: modelData.label
                    highlight: App.highlight
                    Layout.fillWidth: true

                    UqLabel {
                        text: modelData.keys
                        opacity: 0.7
                    }
                }
            }
            UqLabel {
                text: "The shortcuts zoom for now; the slider sets the zoom you start with. Change the keys in Keyboard shortcuts."
                wrapMode: Text.Wrap
                opacity: 0.7
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing
                Layout.rightMargin: Kirigami.Units.largeSpacing
            }
        }

        SettingsCard {
            title: "Colours"
            iconName: "color-management"

            OverrideCombo {
                objectName: "colorFilter"
                settingId: "color-filter"
                iconName: "color-management"
                label: "Colour filter"
                help: "Changes every colour on the screen: for colour blindness, or to rest your eyes."
                highlight: App.highlight
                enabled: page.ready && !pm.busy
                editable: false
                themeLabel: "Off"
                choices: ["greyscale", "inverted", "protanopia", "deuteranopia", "tritanopia"]
                labels: page.filterNames
                value: !page.a11y.color_filter || page.a11y.color_filter === "off" ? null : page.a11y.color_filter
                onChosen: v => page.set("a11y.color_filter", v === null ? "off" : v)
                Layout.fillWidth: true
            }
            SettingRow {
                settingId: "night-light-link"
                iconName: "redshift-status-on"
                label: "Warmer colours at night"
                highlight: App.highlight
                Layout.fillWidth: true

                QQC2.Button {
                    objectName: "openNightLight"
                    text: "Night light"
                    Accessible.name: "Open Night light in Displays"
                    onClicked: App.showPage("displays", "night-light")
                }
            }
        }

        SettingsCard {
            title: "Size"
            iconName: "zoom-fit-best"

            SettingRow {
                settingId: "text-size-link"
                iconName: "format-font-size-more"
                label: "Text size and pointer size"
                highlight: App.highlight
                Layout.fillWidth: true

                QQC2.Button {
                    objectName: "openAppearance"
                    text: "Appearance"
                    Accessible.name: "Open text size in Appearance"
                    onClicked: App.showPage("appearance", "font-size")
                }
            }
            SettingRow {
                settingId: "screen-scale-link"
                iconName: "preferences-desktop-display"
                label: "Make everything on a screen bigger"
                highlight: App.highlight
                Layout.fillWidth: true

                QQC2.Button {
                    objectName: "openDisplays"
                    text: "Displays"
                    Accessible.name: "Open Displays"
                    onClicked: App.showPage("displays", "")
                }
            }
        }
    }

    SettingsTab {
        title: "Motion and pointer"
        iconName: "tool-animator"

        SettingsCard {
            title: "Motion"
            iconName: "tool-animator"

            SwitchRow {
                objectName: "reduceMotion"
                settingId: "a11y-reduce-motion"
                iconName: "preferences-desktop-accessibility"
                label: "Reduce motion"
                help: "Turns window animations off; fades and wallpaper changes happen at once."
                highlight: App.highlight
                enabled: page.ready && !pm.busy
                value: page.snap.reduce_motion === true
                onChosen: v => page.set("ui.reduce_motion", v)
                Layout.fillWidth: true
            }
        }

        SettingsCard {
            title: "Pointer and keyboard"
            iconName: "tool-pointer"

            SwitchRow {
                objectName: "screenKeyboard"
                settingId: "screen-keyboard"
                iconName: "input-keyboard-virtual"
                label: "On-screen keyboard"
                help: "Shows a keyboard on the screen now and each time you log in, for a mouse, a touch screen or a game controller. The Control Center and a controller's X button show and hide it at any time."
                highlight: App.highlight
                enabled: page.ready && !pm.busy
                value: page.a11y.screen_keyboard === true
                onChosen: v => page.set("a11y.screen_keyboard", v)
                Layout.fillWidth: true
            }

            SettingRow {
                settingId: "pointer-link"
                iconName: "input-mouse"
                label: "Pointer speed, hiding the pointer and how windows take the keyboard"
                highlight: App.highlight
                Layout.fillWidth: true

                QQC2.Button {
                    objectName: "openInput"
                    text: "Input"
                    Accessible.name: "Open Input"
                    onClicked: App.showPage("input", "hide-pointer-typing")
                }
            }
            SettingRow {
                settingId: "key-repeat-link"
                iconName: "input-keyboard"
                label: "How long a key is held before it repeats"
                highlight: App.highlight
                Layout.fillWidth: true

                QQC2.Button {
                    objectName: "openRepeat"
                    text: "Keyboard"
                    Accessible.name: "Open key repeat in Input"
                    onClicked: App.showPage("input", "repeat-delay")
                }
            }
        }
    }
}
