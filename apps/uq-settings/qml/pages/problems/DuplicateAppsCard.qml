// Problems › Apps installed more than once: one block per app installed from two or more
// stacks (the repos or the AUR, Flatpak, Snap, AppImage, an app in a container), the copy worth keeping first with why,
// the others with Remove… (or, for a Snap, the command to run). A group can be set aside; it is
// then neither listed nor announced again. Names, ids and versions come from installed apps, so
// every one is shown through UqLabel (plain text). uq_core::dupe_apps has the rules.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"
import "../../components/plain.js" as Plain

SettingsCard {
    id: card

    // Passed in from ProblemsPage.qml.
    property bool loaded: false
    property bool busy: false
    property var dupes: ({})
    signal setAside(string sig, bool on)
    signal remove(string sig, string id)

    readonly property var groups: dupes.groups || []
    readonly property int ignored: dupes.ignored || 0

    function stackIcon(s) {
        switch (s) {
        case "flatpak":
            return "flatpak-discover";
        case "appimage":
            return "application-vnd.appimage";
        case "snap":
            return "application-vnd.snap";
        case "container":
            return "distrobox";
        }
        return "application-x-xz-pkg";
    }
    function versionText(v) {
        return v !== "" ? "version " + v : "version not known";
    }
    // What Remove… does to this kind of copy.
    function removeText(c) {
        switch (c.stack) {
        case "flatpak":
            return "The Flatpak is uninstalled. Its settings stay in your home folder.";
        case "appimage":
            return "The file and its launcher go to the Trash, so you can bring them back.";
        case "container":
            return "bindaru removes it from its container, with its menu entry.";
        }
        return "bindaru opens and shows what goes with it before anything is removed.";
    }

    objectName: "duplicateApps"
    title: "Apps installed more than once"
    iconName: "edit-copy"
    help: "The same app installed in more than one way, say from the AUR and as a Flatpak. The copies take space twice, compete to open your files, and the older one is easy to start by mistake. uQ suggests the copy to keep: the newest version first, then the most trusted source, then a sandbox."
    wide: true
    actions: [
        QQC2.Button {
            objectName: "showSetAside"
            text: "Show the ones kept on purpose"
            Accessible.description: card.ignored + " set aside"
            icon.name: "view-visible"
            flat: true
            visible: card.ignored > 0
            enabled: !card.busy
            onClicked: card.setAside("", false)
        }
    ]

    SettingRow {
        settingId: "duplicate-apps"
        label: "Duplicate apps"
        highlight: App.highlight
        visible: card.groups.length === 0
        Layout.fillWidth: true

        UqLabel {
            objectName: "noDuplicates"
            text: card.loaded ? "Every app is installed once." : "Looking…"
            opacity: 0.7
        }
    }

    Repeater {
        model: card.groups
        delegate: ColumnLayout {
            id: group

            required property var modelData
            required property int index

            objectName: "duplicateGroup"
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true
            Layout.topMargin: group.index > 0 ? Kirigami.Units.largeSpacing : 0

            RowLayout {
                spacing: Kirigami.Units.largeSpacing
                Layout.fillWidth: true

                UqAppIcon {
                    name: group.modelData.copies[0].icon
                    label: group.modelData.name
                }
                UqLabel {
                    text: group.modelData.name + " is installed " + (group.modelData.copies.length === 2 ? "twice" : group.modelData.copies.length + " times")
                    font.bold: true
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                QQC2.Button {
                    objectName: "setAside"
                    text: "Keep all"
                    icon.name: "view-hidden"
                    flat: true
                    enabled: !card.busy
                    Accessible.description: "Stop listing " + group.modelData.name + " here; you keep every copy on purpose"
                    QQC2.ToolTip.visible: hovered
                    QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                    QQC2.ToolTip.text: "You keep every copy on purpose: stop listing and announcing it"
                    onClicked: card.setAside(group.modelData.sig, true)
                }
            }

            Repeater {
                model: group.modelData.copies
                delegate: RowLayout {
                    id: copy

                    required property var modelData

                    objectName: copy.modelData.best ? "bestCopy" : "otherCopy"
                    spacing: Kirigami.Units.largeSpacing
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.iconSizes.medium + Kirigami.Units.largeSpacing

                    Kirigami.Icon {
                        source: card.stackIcon(copy.modelData.stack)
                        fallback: copy.modelData.stack === "flatpak" ? "folder-flatpak" : "package-x-generic"
                        implicitWidth: Kirigami.Units.iconSizes.smallMedium
                        implicitHeight: Kirigami.Units.iconSizes.smallMedium
                        Layout.alignment: Qt.AlignTop
                        Accessible.ignored: true
                    }
                    ColumnLayout {
                        spacing: 0
                        Layout.fillWidth: true

                        RowLayout {
                            spacing: Kirigami.Units.smallSpacing
                            Layout.fillWidth: true

                            UqLabel {
                                text: (copy.modelData.best ? "Keep: the " : "The ") + copy.modelData.label + ", " + card.versionText(copy.modelData.version)
                                font.bold: copy.modelData.best
                                color: copy.modelData.best ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.textColor
                                wrapMode: Text.Wrap
                                Layout.fillWidth: true
                            }
                        }
                        RowLayout {
                            spacing: Kirigami.Units.smallSpacing

                            UqLabel {
                                text: copy.modelData.id
                                opacity: 0.5
                                font: Kirigami.Theme.smallFont
                                elide: Text.ElideMiddle
                                Layout.maximumWidth: Kirigami.Units.gridUnit * 28
                            }
                            UqCopy {
                                objectName: "copyCopyId"
                                copyText: copy.modelData.id
                            }
                        }
                        Repeater {
                            model: copy.modelData.why
                            delegate: UqLabel {
                                required property string modelData
                                text: "• " + modelData
                                opacity: 0.75
                                wrapMode: Text.Wrap
                                Layout.fillWidth: true
                            }
                        }
                        RowLayout {
                            visible: !copy.modelData.best && copy.modelData.stack === "snap"
                            spacing: Kirigami.Units.smallSpacing

                            UqLabel {
                                text: "Remove it in a terminal: sudo snap remove " + copy.modelData.id
                                font.family: Kirigami.Theme.fixedWidthFont.family
                                wrapMode: Text.WrapAnywhere
                            }
                            UqCopy {
                                copyText: "sudo snap remove " + copy.modelData.id
                            }
                        }
                    }
                    QQC2.Button {
                        objectName: "removeCopy"
                        text: "Remove…"
                        icon.name: "edit-delete"
                        visible: !copy.modelData.best && copy.modelData.stack !== "snap"
                        enabled: !card.busy
                        Accessible.name: "Remove the " + copy.modelData.label + " of " + group.modelData.name
                        Layout.alignment: Qt.AlignTop
                        onClicked: {
                            confirm.sig = group.modelData.sig;
                            confirm.copyId = copy.modelData.id;
                            confirm.question = "Remove the " + copy.modelData.label + " of " + group.modelData.name + "?";
                            confirm.detail = card.removeText(copy.modelData);
                            confirm.open();
                        }
                    }
                }
            }
        }
    }

    QQC2.Dialog {
        id: confirm

        property string sig
        property string copyId
        property string question
        property string detail

        objectName: "removeConfirm"
        title: Plain.plain(confirm.question)
        modal: true
        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(Kirigami.Units.gridUnit * 28, parent ? parent.width * 0.9 : 400)

        ColumnLayout {
            anchors.fill: parent

            UqLabel {
                text: confirm.detail
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            UqLabel {
                text: confirm.copyId
                opacity: 0.6
                font: Kirigami.Theme.smallFont
                wrapMode: Text.WrapAnywhere
                Layout.fillWidth: true
            }
        }
        footer: QQC2.DialogButtonBox {
            QQC2.Button {
                objectName: "confirmRemove"
                text: "Remove"
                icon.name: "edit-delete"
                QQC2.DialogButtonBox.buttonRole: QQC2.DialogButtonBox.AcceptRole
            }
            QQC2.Button {
                text: "Cancel"
                QQC2.DialogButtonBox.buttonRole: QQC2.DialogButtonBox.RejectRole
            }
        }
        onAccepted: card.remove(confirm.sig, confirm.copyId)
    }
}
