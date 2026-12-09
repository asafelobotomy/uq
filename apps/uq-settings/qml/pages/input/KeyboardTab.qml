// Input's Keyboard tab: layouts, the keys that switch them, key repeat and special keys.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsTab {
    // Passed in from InputPage.qml.
    property var im
    property var page

    title: "Keyboard"
    iconName: "input-keyboard"

    SettingsCard {
        title: "Layouts"
        iconName: "keyboard-layout"

        SettingRow {
            settingId: "keyboard-layouts"
            iconName: "favorite"
            label: "The first one is the one you start with"
            highlight: App.highlight
            enabled: page.ready
            source: page.sourceOf("keyboard-layouts")
            Layout.fillWidth: true
        }
        KeyboardLayoutList {
            id: layoutList
            layouts: page.keyboard.layouts || []
            xkbLayouts: page.xkb.layouts || []
            variants: page.xkb.variants || ({})
            enabled: page.ready && !im.busy
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            onReordered: l => page.setKeyboard("layouts", l)
            onRemoved: i => page.setKeyboard("layouts", page.layoutsWithout(i))
            onAdded: (code, variant) => {
                const entry = variant ? { layout: code, variant: variant } : { layout: code };
                page.setKeyboard("layouts", (page.keyboard.layouts || []).concat([entry]));
            }
        }
        // The keys of the layout picked to add, or of one in use (Show keys).
        KeyboardPreview {
            title: layoutList.nameOf(layoutList.previewEntry)
            keysJson: im.layoutKeys(String(layoutList.previewEntry.layout || "us"), String(layoutList.previewEntry.variant || ""))
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
        }
        OverrideCombo {
            settingId: "layout-switch"
            iconName: "document-swap"
            label: "Switch layouts with"
            help: "Needs two layouts or more."
            highlight: App.highlight
            enabled: page.ready && (page.keyboard.layouts || []).length > 1
            source: page.sourceOf("layout-switch")
            themeLabel: "Don't switch with keys"
            choices: (page.xkb.switch_options || []).map(o => o[0])
            labels: page.switchNames
            value: page.saved(page.keyboard, "switch_combo")
            onChosen: v => page.setKeyboard("switch_combo", v)
            Layout.fillWidth: true
        }
    }

    SettingsCard {
        title: "Holding a key down"
        iconName: "media-repeat-all"

        OverrideSpin {
            busy: im.busy
            settingId: "repeat-delay"
            iconName: "chronometer"
            label: "Delay before keys repeat"
            highlight: App.highlight
            enabled: page.ready
            source: page.sourceOf("repeat-delay")
            useLabel: "Use default"
            from: 100
            to: 2000
            fallback: page.dKeyboard.repeat_delay || 600
            unit: "ms"
            value: page.saved(page.keyboard, "repeat_delay")
            onChosen: v => page.setKeyboard("repeat_delay", v)
            Layout.fillWidth: true
        }
        OverrideSpin {
            busy: im.busy
            settingId: "repeat-rate"
            iconName: "media-seek-forward"
            label: "Key repeat speed"
            highlight: App.highlight
            enabled: page.ready
            source: page.sourceOf("repeat-rate")
            useLabel: "Use default"
            from: 1
            to: 100
            fallback: page.dKeyboard.repeat_rate || 25
            unit: "per second"
            value: page.saved(page.keyboard, "repeat_rate")
            onChosen: v => page.setKeyboard("repeat_rate", v)
            Layout.fillWidth: true
        }
        QQC2.TextField {
            placeholderText: "Hold a key here to try it"
            Accessible.name: "Hold a key here to try it"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
        }
    }

    SettingsCard {
        title: "Special keys"
        iconName: "input-keyboard"

        OverrideCombo {
            settingId: "caps-lock"
            iconName: "input-keyboard"
            label: "Caps Lock key"
            highlight: App.highlight
            enabled: page.ready
            editable: false
            themeLabel: "Use default (Caps Lock)"
            choices: ["escape", "ctrl", "swap_ctrl", "super", "backspace", "off"]
            labels: ({ escape: "Works as Escape", ctrl: "Works as Ctrl", swap_ctrl: "Swaps with left Ctrl", super: "Works as Super", backspace: "Works as Backspace", off: "Does nothing" })
            value: page.saved(page.keyboard, "caps_lock")
            onChosen: v => page.setKeyboard("caps_lock", v)
            Layout.fillWidth: true
        }
        OverrideCombo {
            settingId: "compose-key"
            iconName: "accessories-character-map"
            label: "Compose key"
            help: "Press it, then two keys, to type a character such as é."
            highlight: App.highlight
            enabled: page.ready
            editable: false
            themeLabel: "None"
            choices: ["right_alt", "right_super", "right_ctrl", "menu", "caps_lock"]
            labels: ({ right_alt: "Right Alt", right_super: "Right Super", right_ctrl: "Right Ctrl", menu: "Menu", caps_lock: "Caps Lock" })
            value: page.saved(page.keyboard, "compose_key")
            onChosen: v => page.setKeyboard("compose_key", v)
            Layout.fillWidth: true
        }
        OverrideCombo {
            settingId: "third-level"
            iconName: "format-text-symbol"
            label: "Key for a key's extra character"
            help: "Held with a key to type its third character, such as €."
            highlight: App.highlight
            enabled: page.ready
            editable: false
            themeLabel: "Use the layout's own"
            choices: ["right_alt", "right_super", "menu", "caps_lock"]
            labels: ({ right_alt: "Right Alt", right_super: "Right Super", menu: "Menu", caps_lock: "Caps Lock" })
            value: page.saved(page.keyboard, "third_level")
            onChosen: v => page.setKeyboard("third_level", v)
            Layout.fillWidth: true
        }
        OverrideSwitch {
            settingId: "numlock"
            iconName: "input-dialpad"
            label: "Num Lock on when you log in"
            highlight: App.highlight
            enabled: page.ready
            fallback: page.dKeyboard.numlock === true
            value: page.saved(page.keyboard, "numlock")
            onChosen: v => page.setKeyboard("numlock", v)
            Layout.fillWidth: true
        }
    }
}
