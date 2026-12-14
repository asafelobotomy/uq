// The Controller page's uqRadial tab: what is on the ring of shortcuts, in order, and adding
// actions, apps and commands of your own to it.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic

SettingsTab {
    id: tab
    title: "uqRadial"
    iconName: "view-app-grid"

    // The Controller page: its ctx, highlight and done().
    required property var page
    property var listing: null
    readonly property var ring: Logic.radialRing(listing)
    readonly property var freeActions: Logic.radialFree(listing, "actions")
    readonly property var freeApps: Logic.radialFree(listing, "apps")
    readonly property bool full: Logic.radialFull(listing)

    function run(cmd, args) {
        tab.page.ctx.command.run(cmd, args, tab.page.done);
    }

    Connections {
        target: tab.page
        function onCtxChanged() { tab.watch(); }
    }
    function watch() {
        if (!tab.page.ctx)
            return;
        tab.page.ctx.command.watch("radial", r => {
            if (r && !r.error)
                tab.listing = r.output;
        });
    }
    Component.onCompleted: tab.watch()

    SettingsCard {
        title: "uqRadial"
        iconName: "view-app-grid"
        help: "A ring of shortcuts and your own apps in the middle of the screen. On a controller, click the left stick: hold it, point a stick at one and let go, or tap it and pick with the d-pad and A. SUPER+` opens it from the keyboard, and the pointer works on it too."
        SettingRow {
            settingId: "radial"
            label: "Start again"
            iconName: "edit-reset"
            highlight: tab.page.highlight
            QQC2.Button {
                text: "Put back the starting ring"
                onClicked: tab.run("radial-reset", [])
            }
        }
    }

    SettingsCard {
        title: "On the ring"
        iconName: "view-list-details"
        help: "From the top, round clockwise. Twelve at most."
        Repeater {
            model: tab.ring
            delegate: SettingRow {
                id: row
                required property var modelData
                required property int index
                label: (modelData.label || modelData.id) + " (" + Logic.radialWhere(index, tab.ring.length) + ")"
                iconName: modelData.icon || "application-x-executable"
                QQC2.Button {
                    icon.name: "go-up"
                    enabled: row.index > 0
                    Accessible.name: "Move earlier"
                    QQC2.ToolTip.text: "Move earlier"
                    QQC2.ToolTip.visible: hovered
                    onClicked: tab.run("radial-move", [row.modelData.id, String(row.index)])
                }
                QQC2.Button {
                    icon.name: "go-down"
                    enabled: row.index < tab.ring.length - 1
                    Accessible.name: "Move later"
                    QQC2.ToolTip.text: "Move later"
                    QQC2.ToolTip.visible: hovered
                    onClicked: tab.run("radial-move", [row.modelData.id, String(row.index + 2)])
                }
                QQC2.Button {
                    text: "Remove"
                    onClicked: tab.run("radial-remove", [row.modelData.id])
                }
            }
        }
    }

    SettingsCard {
        title: "Add to the ring"
        iconName: "list-add"
        help: tab.full ? "The ring is full. Remove one to add another." : "Added to the end of the ring."
        SettingRow {
            settingId: "radial_add"
            label: "A shortcut"
            iconName: "bookmark-new"
            highlight: tab.page.highlight
            UqComboBox {
                id: action
                enabled: tab.freeActions.length > 0
                model: tab.freeActions.map(a => a.label)
                Accessible.name: "Shortcut to add"
            }
            QQC2.Button {
                text: "Add"
                enabled: !tab.full && action.currentIndex >= 0 && tab.freeActions.length > 0
                onClicked: tab.run("radial-add", [tab.freeActions[action.currentIndex].id])
            }
        }
        SettingRow {
            label: "An app"
            iconName: "applications-all"
            UqComboBox {
                id: app
                enabled: tab.freeApps.length > 0
                model: tab.freeApps.map(a => a.label)
                Accessible.name: "App to add"
            }
            QQC2.Button {
                text: "Add"
                enabled: !tab.full && app.currentIndex >= 0 && tab.freeApps.length > 0
                onClicked: tab.run("radial-add", [tab.freeApps[app.currentIndex].id])
            }
        }
        SettingRow {
            label: "A command of your own"
            iconName: "system-run"
            QQC2.TextField {
                id: command
                placeholderText: "kyko --hold htop"
                maximumLength: 508
                onAccepted: addCommand.clicked()
            }
            QQC2.Button {
                id: addCommand
                text: "Add"
                enabled: !tab.full && Logic.validCommand(command.text)
                onClicked: {
                    tab.run("radial-add", ["cmd:" + command.text.trim()]);
                    command.text = "";
                }
            }
        }
    }
}
