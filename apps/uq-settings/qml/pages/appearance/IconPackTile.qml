// One icon pack in the Cursor and icons tab's gallery: its name, licence (a "CC0" tag for a
// public-domain pack), a line about it, six of its icons once it's installed, and Use, In use or
// Install and use. While Bindle installs it the tile shows Bindle's last line; when that fails,
// the line with a Copy icon. Names and Bindle's lines go through UqLabel (plain text).
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "../../components"

QQC2.Frame {
    id: tile

    /// `{id, name, licence, cc0, blurb, variants, preferred, samples}` (icon_packs::gallery).
    required property var pack
    /// The icon theme in use now.
    required property string current
    /// `{state, kind, log}` of the last Bindle run (any pack).
    required property var run
    /// Bindle is installed, so Install works.
    required property bool canInstall

    readonly property var variants: tile.pack.variants || []
    readonly property bool installed: tile.variants.length > 0
    readonly property bool inUse: tile.variants.indexOf(tile.current) >= 0
    readonly property bool mine: String(tile.run.kind || "") === String(tile.pack.id)
    readonly property bool installing: tile.mine && tile.run.state === "running"
    readonly property bool failed: tile.mine && tile.run.state === "failed"
    readonly property bool busyElsewhere: !tile.mine && tile.run.state === "running"
    readonly property string lastLine: {
        const log = tile.run.log || [];
        return log.length > 0 ? String(log[log.length - 1]) : "";
    }

    signal use(string name)
    signal install(string id)

    objectName: "iconPack-" + tile.pack.id
    Accessible.role: Accessible.Grouping
    Accessible.name: "Icon pack " + tile.pack.name
    padding: Kirigami.Units.largeSpacing
    background: Rectangle {
        radius: Kirigami.Units.cornerRadius * 2
        readonly property color accent: Kirigami.Theme.highlightColor
        // In use: the accent's frame over a see-through tint of it, as uQ marks a choice.
        color: tile.inUse ? Qt.tint(Kirigami.Theme.alternateBackgroundColor, Qt.rgba(accent.r, accent.g, accent.b, 0.16)) : Kirigami.Theme.alternateBackgroundColor
        border.width: tile.inUse ? 2 : 1
        border.color: tile.inUse ? Kirigami.Theme.highlightColor : Qt.rgba(Kirigami.Theme.textColor.r, Kirigami.Theme.textColor.g, Kirigami.Theme.textColor.b, 0.12)
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true

            UqLabel {
                text: String(tile.pack.name)
                font.weight: Font.DemiBold
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            Rectangle {
                objectName: "cc0Tag"
                visible: tile.pack.cc0 === true
                radius: height / 2
                color: Kirigami.Theme.positiveBackgroundColor
                implicitWidth: cc0Label.implicitWidth + Kirigami.Units.largeSpacing
                implicitHeight: cc0Label.implicitHeight + Kirigami.Units.smallSpacing
                QQC2.ToolTip.text: "Public domain, like CC0: free for anything, no conditions."
                QQC2.ToolTip.visible: cc0Hover.hovered
                HoverHandler {
                    id: cc0Hover
                }
                UqLabel {
                    id: cc0Label
                    anchors.centerIn: parent
                    text: "CC0"
                    color: Kirigami.Theme.positiveTextColor
                    font.weight: Font.DemiBold
                    font.pointSize: Kirigami.Theme.smallFont.pointSize
                }
            }
        }
        UqLabel {
            objectName: "packLicence"
            text: "Licence: " + String(tile.pack.licence)
            color: Kirigami.Theme.disabledTextColor
            font.pointSize: Kirigami.Theme.smallFont.pointSize
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
        UqLabel {
            text: String(tile.pack.blurb)
            wrapMode: Text.Wrap
            maximumLineCount: 3
            elide: Text.ElideRight
            Layout.fillWidth: true
            Layout.preferredHeight: Kirigami.Units.gridUnit * 2.6
            verticalAlignment: Text.AlignTop
        }

        // Six of its icons, or room for them.
        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: Kirigami.Units.iconSizes.medium

            Row {
                visible: tile.installed
                spacing: Kirigami.Units.smallSpacing
                Repeater {
                    model: tile.pack.samples || []
                    delegate: Image {
                        required property var modelData
                        source: String(modelData)
                        width: Kirigami.Units.iconSizes.medium
                        height: width
                        sourceSize.width: width * 2
                        sourceSize.height: height * 2
                        fillMode: Image.PreserveAspectFit
                        asynchronous: false
                        smooth: true
                    }
                }
            }
            UqLabel {
                visible: !tile.installed && !tile.installing
                anchors.verticalCenter: parent.verticalCenter
                text: "Not installed"
                color: Kirigami.Theme.disabledTextColor
            }
            RowLayout {
                visible: tile.installing
                anchors.fill: parent
                QQC2.BusyIndicator {
                    running: tile.installing
                    Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                    Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                }
                UqLabel {
                    objectName: "packProgress"
                    text: tile.lastLine || "Bindle is starting…"
                    elide: Text.ElideRight
                    color: Kirigami.Theme.disabledTextColor
                    Layout.fillWidth: true
                }
            }
        }

        ErrorLine {
            objectName: "packError"
            visible: tile.failed
            text: "Couldn't install it: " + (tile.lastLine || "Bindle stopped")
            copyText: (tile.run.log || []).join("\n")
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        RowLayout {
            Layout.fillWidth: true

            Item {
                Layout.fillWidth: true
            }
            QQC2.Button {
                objectName: "usePack"
                visible: tile.installed && !tile.inUse
                text: "Use"
                icon.name: "dialog-ok-apply"
                onClicked: tile.use(String(tile.pack.preferred))
            }
            QQC2.Button {
                objectName: "packInUse"
                visible: tile.inUse
                enabled: false
                flat: true
                text: "In use"
                icon.name: "checkmark"
            }
            QQC2.Button {
                objectName: "packInstalling"
                visible: tile.installing
                enabled: false
                text: "Installing…"
                icon.name: "download"
            }
            QQC2.Button {
                objectName: "installPack"
                visible: !tile.installed && !tile.installing
                enabled: tile.canInstall && !tile.busyElsewhere
                text: "Install and use"
                icon.name: "download"
                QQC2.ToolTip.text: tile.canInstall ? "Bindle installs it and may ask for your password. It brings the system up to date first, as Arch needs." : "Bindle installs icon packs, and it isn't installed."
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: tile.install(String(tile.pack.id))
            }
        }
    }
}
