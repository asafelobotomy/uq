// Shell page's Windows card: keep floating windows on screen, uQ's close button on windows
// whose app draws none, and what Esc does to a popup window its app leaves open
// (shell/windows/FitWindows.qml and WindowButtons.qml).
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"

SettingsCard {
    id: section
    // Passed in from ShellPage.qml.
    property var page
    readonly property var escIds: ["twice", "once", "off"]
    function escIndex() {
        var i = escIds.indexOf(page.shell.esc_close);
        return i < 0 ? 0 : i;
    }

    title: "Windows"
    iconName: "window"

    SwitchRow {
        settingId: "fit-windows"
        iconName: "zoom-fit-best"
        label: "Keep windows on screen"
        help: "Move a window back inside, or shrink it, when part of it would be cut off."
        highlight: App.highlight
        enabled: page.ready
        value: page.shell.fit_windows !== false
        onChosen: v => page.setShell("fit_windows", v)
        Layout.fillWidth: true
    }
    SwitchRow {
        settingId: "close-buttons"
        iconName: "window-close"
        label: "Add a close button to floating windows that have none of their own"
        highlight: App.highlight
        enabled: page.ready
        value: page.shell.close_buttons !== false
        onChosen: v => page.setShell("close_buttons", v)
        Layout.fillWidth: true
    }
    SwitchRow {
        settingId: "window-pictures"
        iconName: "view-preview"
        label: "Show pictures of windows"
        help: "In the overview (Super+Tab), the Alt+Tab switcher and under the bar's tabs. Off shows each app's icon. While your screen is shared, icons are always shown."
        highlight: App.highlight
        enabled: page.ready
        value: page.shell.window_pictures !== false
        onChosen: v => page.setShell("window_pictures", v)
        Layout.fillWidth: true
    }
    SettingRow {
        settingId: "esc-close"
        iconName: "input-keyboard"
        label: "Esc on a popup window (a dialog) that stays open"
        highlight: App.highlight
        enabled: page.ready
        Layout.fillWidth: true
        UqComboBox {
            id: escCombo
            model: ["A second Esc closes it", "Close it at once", "Leave it to the app"]
            currentIndex: section.escIndex()
            enabled: page.ready
            implicitContentWidthPolicy: QQC2.ComboBox.WidestText
            Accessible.name: "What Esc does to a popup window"
            onActivated: index => {
                page.setShell("esc_close", section.escIds[index]);
                escCombo.currentIndex = Qt.binding(() => section.escIndex());
            }
        }
    }
}
