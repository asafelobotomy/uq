import QtQuick
import QtQuick.Layouts
import "../../quick"

// The Status island's network, Bluetooth, sound and power dropdowns, each a DropFrame with the
// quick settings group it stands for; `dismissed` asks the island to close the open one.
QtObject {
    id: drops
    signal dismissed()

    property Component net: Component {
        DropFrame {
            id: netFrame
            settingsLabel: "Network settings…"
            settingsPage: "network"
            emptyText: "No network device found."
            onDismissed: drops.dismissed()
            NetworkGroup {
                Layout.fillWidth: true
                active: true
                onSetupRequested: netFrame.openSettings()
            }
            VpnGroup {
                Layout.fillWidth: true
                active: true
            }
        }
    }
    property Component bt: Component {
        DropFrame {
            id: btFrame
            settingsLabel: "Bluetooth settings…"
            settingsPage: "bluetooth"
            emptyText: "No Bluetooth adapter found."
            onDismissed: drops.dismissed()
            BluetoothGroup {
                Layout.fillWidth: true
                onSetupRequested: btFrame.openSettings()
            }
        }
    }
    property Component sound: Component {
        DropFrame {
            settingsLabel: "Sound settings…"
            settingsPage: "sound"
            onDismissed: drops.dismissed()
            AudioGroup {
                Layout.fillWidth: true
                active: true
            }
        }
    }
    property Component power: Component {
        DropFrame {
            settingsLabel: "Power settings…"
            settingsPage: "power"
            onDismissed: drops.dismissed()
            PowerGroup {
                Layout.fillWidth: true
            }
        }
    }
}
