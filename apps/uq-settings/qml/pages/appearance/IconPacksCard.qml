// The Cursor and icons tab's icon pack gallery (AppearanceModel's `iconPacks`): uQ's own packs
// (CC0, in the theme's colours) and popular packs Bindle installs, each with its licence. Tango
// is public domain (tagged CC0); the others use
// free licences and come as their own packages. Install and use installs a pack, then uses the
// folder that suits the current light or dark look once it's there.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "../../components"

SettingsCard {
    id: card

    property var am
    property var page

    readonly property var packs: card.page.snap.iconPacks || []
    readonly property var run: card.page.snap.packRun || ({})
    readonly property string current: String(card.page.appearance.icon_theme || (card.page.tokens.icons && card.page.tokens.icons.theme) || "")
    /// The pack Install and use was pressed for: used when its run ends well.
    property string wanted: ""

    function useWanted() {
        if (card.wanted === "" || card.run.kind !== card.wanted || card.run.state === "running")
            return;
        const id = card.wanted;
        card.wanted = "";
        if (card.run.state !== "done")
            return;
        const p = card.packs.find(x => x.id === id);
        if (p && p.preferred)
            card.page.field("icon_theme", String(p.preferred));
    }

    onRunChanged: card.useWanted()
    onPacksChanged: card.useWanted()
    objectName: "iconPacks"
    wide: true
    title: "Icon packs"
    iconName: "preferences-desktop-icons"
    help: "uQ's own icon packs, which take your theme's colours and change with it, and popular icon packs, each with its licence. uQ's packs are CC0 and Tango is in the public domain; the others use free licences (GPL, LGPL or CC-BY-SA) and install as their own packages. Bindle installs them."

    GridLayout {
        columns: Math.max(1, Math.floor(width / (Kirigami.Units.gridUnit * 13)))
        columnSpacing: Kirigami.Units.largeSpacing
        rowSpacing: Kirigami.Units.largeSpacing
        Layout.fillWidth: true

        Repeater {
            model: card.packs
            delegate: IconPackTile {
                required property var modelData
                pack: modelData
                current: card.current
                run: card.run
                canInstall: card.page.snap.bindle === true && card.page.ready
                Layout.fillWidth: true
                Layout.preferredWidth: Kirigami.Units.gridUnit * 13
                onUse: name => card.page.field("icon_theme", name)
                onInstall: id => {
                    card.wanted = id;
                    card.am.installIconPack(id);
                }
            }
        }
    }
}
