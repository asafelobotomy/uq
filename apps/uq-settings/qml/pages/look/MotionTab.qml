// Look's Motion tab: whether windows animate, how fast, and how they come, go and move.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsTab {
    // Passed in from LookPage.qml.
    property var lm
    property var page

    title: "Motion"
    iconName: "tool-animator"

    SettingsCard {
        title: "Animations"
        iconName: "tool-animator"

        OverrideSwitch {
            settingId: "animations"
            iconName: "media-playback-start-symbolic"
            source: page.sourceOf("animations")
            onReapply: lm.reapply("look")
            label: "Animations"
            highlight: App.highlight
            enabled: page.ready
            fallback: !!page.dLook.animations
            value: page.saved(page.look, "animations")
            onChosen: v => page.setLook("animations", v)
            Layout.fillWidth: true
        }
        OverrideSlider {
            busy: lm.busy
            settingId: "animation-speed"
            iconName: "speedometer"
            source: page.sourceOf("animation-speed")
            onReapply: lm.reapply("look")
            label: "Speed"
            highlight: App.highlight
            enabled: page.ready
            from: 0.25
            to: 4
            stepSize: 0.05
            fallback: page.num(page.dLook.animation_speed)
            lowLabel: "Slower"
            highLabel: "Faster"
            value: page.saved(page.look, "animation_speed")
            onChosen: v => page.setLook("animation_speed", v)
            Layout.fillWidth: true
        }
    }
    SettingsCard {
        title: "Style"
        iconName: "preferences-desktop-effects"
        help: "How windows and workspaces come and go."

        OverrideCombo {
            settingId: "window-animation"
            iconName: "window-new"
            source: page.sourceOf("window-animation")
            onReapply: lm.reapply("look")
            label: "Windows open and close"
            highlight: App.highlight
            enabled: page.ready
            editable: false
            themeLabel: "Use default (" + windowStyles[page.dLook.window_animation || "popin"] + ")"
            readonly property var windowStyles: ({ popin: "Pop", slide: "Slide from the edge", gnomed: "Unfold" })
            choices: ["popin", "slide", "gnomed"]
            labels: windowStyles
            value: page.look.window_animation || null
            onChosen: v => page.setLook("window_animation", v)
            Layout.fillWidth: true
        }
        OverrideCombo {
            settingId: "workspace-animation"
            iconName: "virtual-desktops"
            source: page.sourceOf("workspace-animation")
            onReapply: lm.reapply("look")
            label: "Workspaces switch"
            highlight: App.highlight
            enabled: page.ready
            editable: false
            themeLabel: "Use default (" + workspaceStyles[page.dLook.workspace_animation || "slide"] + ")"
            readonly property var workspaceStyles: ({ slide: "Slide sideways", slidevert: "Slide up and down", fade: "Fade", slidefade: "Short slide and fade" })
            choices: ["slide", "slidevert", "fade", "slidefade"]
            labels: workspaceStyles
            value: page.look.workspace_animation || null
            onChosen: v => page.setLook("workspace_animation", v)
            Layout.fillWidth: true
        }
        OverrideSwitch {
            settingId: "bounce"
            iconName: "transform-move"
            source: page.sourceOf("bounce")
            onReapply: lm.reapply("look")
            label: "Springy windows"
            help: "Windows open and move on a spring, settling with a small bounce."
            highlight: App.highlight
            enabled: page.ready
            fallback: !!page.dLook.bounce
            value: page.saved(page.look, "bounce")
            onChosen: v => page.setLook("bounce", v)
            Layout.fillWidth: true
        }
    }
    SettingsCard {
        title: "Comfort"
        iconName: "preferences-desktop-accessibility"

        SwitchRow {
            objectName: "reduceMotion"
            settingId: "reduce-motion"
            iconName: "preferences-desktop-accessibility"
            label: "Reduce motion"
            help: "Turns window animations off; fades and wallpaper changes happen at once."
            highlight: App.highlight
            value: !!page.snap.reduce_motion
            enabled: page.ready && !lm.busy
            Layout.fillWidth: true
            onChosen: on => lm.setReduceMotion(on)
        }
    }
}
