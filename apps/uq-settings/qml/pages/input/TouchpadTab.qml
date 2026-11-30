// Input's Touchpad tab: tapping, clicking and scrolling.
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

    title: "Touchpad"
    iconName: "input-touchpad"
    available: page.hasTouchpad

    SettingsCard {
        title: "Tapping and typing"
        iconName: "input-touchpad"

        OverrideSwitch {
            settingId: "tap-to-click"
            iconName: "hand"
            label: "Tap to click"
            highlight: App.highlight
            enabled: page.ready
            source: page.sourceOf("tap-to-click")
            fallback: page.dTouchpad.tap_to_click !== false
            value: page.saved(page.touchpad, "tap_to_click")
            onChosen: v => page.setTouchpad("tap_to_click", v)
            Layout.fillWidth: true
        }
        OverrideSwitch {
            settingId: "disable-while-typing"
            iconName: "input-keyboard"
            label: "Turn the touchpad off while typing"
            highlight: App.highlight
            enabled: page.ready
            source: page.sourceOf("disable-while-typing")
            fallback: page.dTouchpad.disable_while_typing !== false
            value: page.saved(page.touchpad, "disable_while_typing")
            onChosen: v => page.setTouchpad("disable_while_typing", v)
            Layout.fillWidth: true
        }
        OverrideSwitch {
            settingId: "tap-and-drag"
            iconName: "transform-move"
            label: "Tap and drag"
            help: "Tap, then touch again and move, to drag."
            highlight: App.highlight
            enabled: page.ready
            fallback: page.dTouchpad.tap_and_drag === true
            value: page.saved(page.touchpad, "tap_and_drag")
            onChosen: v => page.setTouchpad("tap_and_drag", v)
            Layout.fillWidth: true
        }
        OverrideSwitch {
            settingId: "drag-lock"
            iconName: "object-locked"
            label: "Keep dragging when a finger lifts for a moment"
            highlight: App.highlight
            enabled: page.ready
            fallback: page.dTouchpad.drag_lock === true
            value: page.saved(page.touchpad, "drag_lock")
            onChosen: v => page.setTouchpad("drag_lock", v)
            Layout.fillWidth: true
        }
    }

    SettingsCard {
        title: "Clicking"
        iconName: "input-mouse-click-right"

        OverrideCombo {
            settingId: "touchpad-right-click"
            iconName: "input-mouse-click-right"
            label: "Right-click with"
            highlight: App.highlight
            enabled: page.ready
            editable: false
            themeLabel: "Use default (the bottom right corner)"
            choices: ["areas", "fingers"]
            labels: ({ areas: "The bottom right corner", fingers: "A two-finger click" })
            value: page.saved(page.touchpad, "click_method")
            onChosen: v => page.setTouchpad("click_method", v)
            Layout.fillWidth: true
        }
        OverrideSwitch {
            settingId: "touchpad-middle-click"
            iconName: "input-mouse-click-middle"
            label: "Left and right together make a middle click"
            highlight: App.highlight
            enabled: page.ready
            fallback: page.dTouchpad.middle_emulation === true
            value: page.saved(page.touchpad, "middle_emulation")
            onChosen: v => page.setTouchpad("middle_emulation", v)
            Layout.fillWidth: true
        }
    }

    SettingsCard {
        title: "Scrolling"
        iconName: "transform-browse"

        OverrideCombo {
            settingId: "touchpad-scroll-method"
            iconName: "transform-browse"
            label: "Scroll with"
            highlight: App.highlight
            enabled: page.ready
            editable: false
            themeLabel: "Use default (two fingers)"
            choices: ["two_finger", "edge", "off"]
            labels: ({ two_finger: "Two fingers", edge: "The right edge", off: "Nothing: no scrolling" })
            value: page.saved(page.touchpad, "scroll_method")
            onChosen: v => page.setTouchpad("scroll_method", v)
            Layout.fillWidth: true
        }
        OverrideSwitch {
            settingId: "touchpad-natural-scroll"
            iconName: "transform-browse"
            label: "Natural scrolling on the touchpad"
            help: "The page follows your fingers, as on a phone."
            highlight: App.highlight
            enabled: page.ready
            source: page.sourceOf("touchpad-natural-scroll")
            fallback: page.dTouchpad.natural_scroll === true
            value: page.saved(page.touchpad, "natural_scroll")
            onChosen: v => page.setTouchpad("natural_scroll", v)
            Layout.fillWidth: true
        }
        OverrideSlider {
            busy: im.busy
            settingId: "touchpad-scroll-speed"
            iconName: "arrow-down"
            label: "Touchpad scroll speed"
            highlight: App.highlight
            enabled: page.ready
            source: page.sourceOf("touchpad-scroll-speed")
            from: 0.1
            to: 5
            stepSize: 0.1
            fallback: page.dTouchpad.scroll_factor || 1
            lowLabel: "Slower"
            highLabel: "Faster"
            value: page.saved(page.touchpad, "scroll_factor")
            onChosen: v => page.setTouchpad("scroll_factor", v)
            Layout.fillWidth: true
        }
    }
}
