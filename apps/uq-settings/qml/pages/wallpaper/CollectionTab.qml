// The Wallpaper page's "Collection" tab: uQ's own wallpapers (the uq-wallpapers package, all free
// to use: CC0), as previews grouped by collection. A click puts a picture on the display picked
// at the top; "Use as a slideshow" shows a whole collection in turn. Each picture names its
// author and source.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"
import "../../components/plain.js" as Plain

SettingsTab {
    id: tab

    // Passed in from WallpaperPage.qml.
    property var wallPage
    property var wallModel

    readonly property var pack: {
        try {
            return JSON.parse(wallModel.collectionJson());
        } catch (e) {
            return {};
        }
    }
    readonly property bool installed: Array.isArray(pack.pictures) && pack.pictures.length > 0
    /// The collection on show ("" = every picture).
    property string chosen: ""
    readonly property var collection: (pack.collections || []).find(c => c.id === tab.chosen) || null
    readonly property var shown: installed ? pack.pictures.filter(p => tab.chosen === "" || (p.collections || []).indexOf(tab.chosen) >= 0) : []
    readonly property string currentImage: wallPage.shown.folder ? "" : (wallPage.shown.image || "")
    readonly property string currentFolder: wallPage.shown.folder || ""

    function patch(p) {
        wallModel.patchEntry(wallPage.selected, JSON.stringify(p));
    }

    title: "Collection"
    iconName: "folder-image"

    SettingsCard {
        title: "uQ's wallpapers"
        iconName: "folder-image"
        help: "Photos, paintings and uQ's own drawings, all free for anyone to use (CC0). uQ's own come in your theme's colours and change with it. Click one to use it."
        wide: true

        DisplayPicker {
            wallPage: tab.wallPage
            wallModel: tab.wallModel
            primary: false
        }

        UqLabel {
            objectName: "notInstalled"
            visible: !tab.installed
            text: "uQ's wallpaper collection isn't installed. Install the uq-wallpapers package to get it."
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        // The collections as chips, then the button for the chosen one.
        SettingRow {
            settingId: "wallpaper-collection"
            iconName: "view-filter"
            label: "Collection"
            highlight: App.highlight
            visible: tab.installed
            enabled: tab.wallPage.ready
            wideControls: true
            Layout.fillWidth: true
            Flow {
                spacing: Kirigami.Units.smallSpacing
                Layout.fillWidth: true
                Repeater {
                    model: [{ id: "", name: "All" }].concat(tab.pack.collections || [])
                    QQC2.Button {
                        // Same padding as ChoiceButton, so the text never touches the frame.
                        leftPadding: Kirigami.Units.largeSpacing * 1.5
                        rightPadding: Kirigami.Units.largeSpacing * 1.5
                        id: chip
                        required property var modelData
                        objectName: "collection-" + (modelData.id || "all")
                        checkable: true
                        checked: tab.chosen === modelData.id
                        Accessible.name: modelData.name
                        contentItem: UqLabel {
                            text: chip.modelData.name
                            font.bold: chip.checked
                        }
                        onClicked: {
                            tab.chosen = modelData.id;
                            checked = Qt.binding(() => tab.chosen === modelData.id);
                        }
                    }
                }
            }
        }
        RowLayout {
            visible: tab.collection !== null
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            UqLabel {
                text: tab.collection && tab.currentFolder === tab.collection.folder ? "This collection is the slideshow now." : "Show every picture here in turn."
                opacity: 0.7
                Layout.fillWidth: true
            }
            QQC2.Button {
                objectName: "useCollection"
                text: "Use as a slideshow"
                icon.name: "media-playlist-shuffle"
                enabled: tab.wallPage.ready && tab.collection !== null && tab.currentFolder !== tab.collection.folder
                onClicked: tab.patch({ folder: tab.collection.folder, image: null })
            }
        }

        Flow {
            id: grid
            objectName: "pictures"
            visible: tab.installed
            readonly property real tileWidth: Kirigami.Units.gridUnit * 10
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.smallSpacing

            Repeater {
                model: tab.shown
                QQC2.ItemDelegate {
                    id: tile
                    required property var modelData
                    readonly property bool inUse: tab.currentImage === modelData.file
                    objectName: "picture-" + modelData.id
                    padding: Kirigami.Units.smallSpacing
                    width: grid.tileWidth
                    Accessible.name: modelData.title + ", by " + modelData.author
                    Accessible.description: modelData.license
                    QQC2.ToolTip.visible: hovered
                    QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                    QQC2.ToolTip.text: Plain.plain(modelData.title + "\n" + modelData.author + " · " + modelData.license)
                    background: UqPick {
                        selected: tile.inUse
                        hovered: tile.hovered
                        focused: tile.visualFocus
                    }
                    contentItem: ColumnLayout {
                        spacing: Kirigami.Units.smallSpacing / 2
                        Image {
                            source: "file://" + tile.modelData.thumb.split("/").map(encodeURIComponent).join("/")
                            asynchronous: true
                            fillMode: Image.PreserveAspectCrop
                            sourceSize.width: grid.tileWidth * 2
                            Layout.fillWidth: true
                            Layout.preferredHeight: width * 9 / 16
                        }
                        UqLabel {
                            text: tile.modelData.title
                            elide: Text.ElideRight
                            highlighted: tile.inUse
                            font.pointSize: Kirigami.Theme.smallFont.pointSize
                            Layout.fillWidth: true
                        }
                        UqLabel {
                            text: tile.modelData.author
                            elide: Text.ElideRight
                            highlighted: tile.inUse
                            opacity: 0.7
                            font.pointSize: Kirigami.Theme.smallFont.pointSize
                            Layout.fillWidth: true
                        }
                    }
                    onClicked: tab.patch({ image: modelData.file, folder: null })
                }
            }
        }
        RowLayout {
            visible: tab.installed
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true
            Kirigami.Icon {
                source: "documentinfo"
                implicitWidth: Kirigami.Units.iconSizes.small
                implicitHeight: Kirigami.Units.iconSizes.small
                Accessible.ignored: true
            }
            UqLabel {
                text: "Where each picture comes from is listed in /usr/share/uq/wallpapers/CREDITS.md."
                opacity: 0.7
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
        }
    }
}
