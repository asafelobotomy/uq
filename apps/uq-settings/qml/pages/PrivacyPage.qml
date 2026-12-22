// Privacy: what uQ shows you about apps using the microphone, cameras and the screen, what it
// looks up online and keeps about you, and where the rest lives (USB devices through Bindle's
// USBGuard and uQ's prompt; private DNS, WebRTC and leak checks in oysterAV). The settings go to
// uqd through ShellModel, as on the Shell page.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../components"

SettingsPage {
    id: page

    function refresh() {
        sm.refresh();
    }

    readonly property var snap: {
        try {
            return JSON.parse(sm.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property var privacy: (snap.settings || {}).privacy || {}
    readonly property bool ready: App.uqdUp
    // oysterAV's own page, when it is installed.
    readonly property bool hasBindle: JSON.parse(App.pagesJson || "[]").some(p => p.id === "bindle")
    readonly property bool hasOysterav: JSON.parse(App.pagesJson || "[]").some(p => p.id === "oysterav-security")

    function setSetting(key, value) {
        sm.setSetting(key, JSON.stringify(value));
    }

    Component.onCompleted: sm.refresh()
    Accessible.role: Accessible.Pane
    Accessible.name: "Privacy"

    ShellModel {
        id: sm
    }

    Connections {
        target: App
        function onUqdUpChanged() {
            if (App.uqdUp)
                sm.refresh();
        }
    }

    Kirigami.PromptDialog {
        id: confirmClear
        title: "Clear launch history?"
        subtitle: "uQ forgets how often you launched each app, so the launcher stops ranking by it. This can't be undone."
        standardButtons: Kirigami.Dialog.Yes | Kirigami.Dialog.No
        onAccepted: sm.clearLaunchCounts()
    }

    banners: [
        ErrorCard {
            objectName: "uqdDown"
            visible: !page.ready
            title: "uQ's settings service isn't running"
            detail: "Start the uQ desktop service to change these settings."
            Layout.fillWidth: true
        }
    ]

    SettingsTab {
        title: "Privacy"
        iconName: "preferences-system-privacy"

        SettingsCard {
            title: "What apps are using"
            iconName: "audio-input-microphone"

            SwitchRow {
                settingId: "privacy-indicator"
                iconName: "view-visible"
                label: "Show when the microphone, a camera or the screen is in use"
                help: "A dot and an icon appear in the bar's status area while an app records sound, uses a camera or a screen is being shared. Click it to see which apps."
                highlight: App.highlight
                enabled: page.ready
                value: page.privacy.indicator !== false
                onChosen: v => page.setSetting("privacy.indicator", v)
                Layout.fillWidth: true
            }
        }

        SettingsCard {
            title: "What uQ keeps and looks up"
            iconName: "document-save"

            SwitchRow {
                settingId: "privacy-ip"
                iconName: "network-wired"
                label: "Look up my public IP address online"
                highlight: App.highlight
                enabled: page.ready
                value: page.privacy.public_ip_lookup !== false
                onChosen: v => page.setSetting("privacy.public_ip_lookup", v)
                Layout.fillWidth: true
            }
            SwitchRow {
                settingId: "privacy-currency"
                iconName: "accessories-calculator"
                label: "Get exchange rates for look=see>do_"
                help: "Lets you type things like 20 usd in gbp. The day's rates come from the European Central Bank, at most once a day. What you type is not sent."
                highlight: App.highlight
                enabled: page.ready
                value: page.privacy.currency_rates === true
                onChosen: v => page.setSetting("privacy.currency_rates", v)
                Layout.fillWidth: true
            }
            SwitchRow {
                settingId: "privacy-launches"
                iconName: "system-run"
                label: "Remember which apps I launch"
                highlight: App.highlight
                enabled: page.ready
                value: page.privacy.record_launches !== false
                onChosen: v => page.setSetting("privacy.record_launches", v)
                Layout.fillWidth: true
            }
            SettingRow {
                settingId: "clear-launch-counts"
                iconName: "edit-clear-history"
                label: "Launch history"
                highlight: App.highlight
                enabled: page.ready
                Layout.fillWidth: true
                QQC2.Button {
                    objectName: "clearLaunches"
                    text: "Clear launch history"
                    icon.name: "edit-clear-history"
                    enabled: page.ready
                    onClicked: confirmClear.open()
                }
            }
        }

        SettingsCard {
            title: "Elsewhere"
            iconName: "go-next"

            SettingRow {
                settingId: "privacy-usb"
                iconName: "drive-removable-media-usb"
                label: "USB devices"
                help: "With Bindle's \"Ask before new USB devices work\" (in its Privacy add-on), a USB device plugged in later stays switched off until you allow it, and uQ asks when one is plugged in. Plain keyboards and mice always work."
                highlight: App.highlight
                Layout.fillWidth: true
                QQC2.Button {
                    objectName: "openBindle"
                    visible: page.hasBindle
                    text: "Open Bindle"
                    icon.name: "go-next"
                    onClicked: App.showPage("bindle", "")
                }
                UqLabel {
                    visible: !page.hasBindle
                    text: "Needs Bindle"
                    opacity: 0.7
                }
            }
            SettingRow {
                settingId: "privacy-network"
                iconName: "network-vpn"
                label: "Private DNS, browser calls and VPN leaks"
                help: "oysterAV looks up names through encrypted private DNS, keeps your address out of browser video calls and checks your VPN for leaks."
                highlight: App.highlight
                Layout.fillWidth: true
                QQC2.Button {
                    objectName: "openOysterav"
                    visible: page.hasOysterav
                    text: "Open oysterAV"
                    icon.name: "go-next"
                    onClicked: App.showPage("oysterav-security", "")
                }
                UqLabel {
                    visible: !page.hasOysterav
                    text: "Needs oysterAV"
                    opacity: 0.7
                }
            }
        }
    }
}
