// Wallpaper: an image or a folder slideshow, how it fits, and the background colour, for all
// displays or for one (picked from a row of display chips), beside a large preview; uQ's own
// collection (Collection tab); and how a slideshow changes and the rules that swap the picture
// (Changes tab). Everything is read from and written to uqd through WallpaperModel; a
// refused change shows uqd's message and the controls go back to the last good value.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../components"
import "wallpaper"

SettingsPage {
    id: page

    // Shown again (back from another page, or the window came to the front): read again.
    function refresh() {
        wm.refresh();
    }

    readonly property var snap: {
        try {
            return JSON.parse(wm.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property var outputs: snap.outputs || {}
    readonly property var problems: snap.problems || {}
    readonly property bool ready: App.uqdUp
    /// The display being edited ("*" = all displays).
    property string selected: "*"
    /// "All displays", the connected screens, then saved entries for displays that aren't connected.
    readonly property var displays: {
        const list = [{ name: "*", title: "All displays", connected: true }];
        const seen = { "*": true };
        for (const s of Qt.application.screens) {
            if (!seen[s.name]) {
                seen[s.name] = true;
                list.push({ name: s.name, title: s.name || "Display " + list.length, connected: true });
            }
        }
        for (const name of Object.keys(outputs).sort()) {
            if (!seen[name]) {
                seen[name] = true;
                list.push({ name: name, title: name, connected: false });
            }
        }
        return list.map(d => Object.assign(d, { own: d.name !== "*" && outputs[d.name] !== undefined }));
    }
    readonly property bool hasOwn: outputs[selected] !== undefined
    /// The selected display's shape (the first screen's for All displays or one not connected).
    readonly property real aspect: {
        const screens = Qt.application.screens;
        const s = screens.find(x => x.name === page.selected) || screens[0];
        return s && s.height > 0 ? s.width / s.height : 16 / 9;
    }
    /// The theme's background, what the wallpaper shows without a colour of its own.
    readonly property var tokens: {
        try {
            return JSON.parse(App.themeJson || "{}");
        } catch (e) {
            return {};
        }
    }
    /// What the editor shows: the display's own entry, else the one for all displays.
    readonly property var shown: outputs[selected] || (selected !== "*" ? outputs["*"] : undefined) || {}

    Component.onCompleted: wm.refresh()

    WallpaperModel {
        id: wm
    }

    Connections {
        target: App
        function onUqdUpChanged() {
            if (App.uqdUp)
                wm.refresh();
        }
    }

    banners: [
        ErrorCard {
            objectName: "uqdDown"
            visible: !page.ready
            title: "uQ's settings service isn't running"
            detail: "Start the uQ desktop service to change these settings."
            Layout.fillWidth: true
        },
        ErrorCard {
            objectName: "changeError"
            visible: wm.error !== ""
            title: "That change wasn't applied"
            detail: wm.error
            Layout.fillWidth: true
        }
    ]

    SettingsTab {
        title: "Wallpaper"
        iconName: "preferences-desktop-wallpaper"

        SettingsCard {
            id: wallCard
            wide: true

            DisplayPicker {
                wallPage: page
                wallModel: wm
            }

            WallpaperEntryEditor {
                objectName: "editor"
                output: page.selected
                entry: page.shown
                aspect: page.aspect
                themeBackground: (page.tokens.colors && page.tokens.colors.bg) || Kirigami.Theme.backgroundColor
                problem: page.problems[page.selected] || (page.selected !== "*" && !page.hasOwn ? page.problems["*"] || "" : "")
                highlight: App.highlight
                error: wm.error
                enabled: page.ready
                toPath: url => wm.localPath(url)
                showPath: path => wm.themedPath(path)
                onChanged: patch => wm.patchEntry(page.selected, JSON.stringify(patch))
                Layout.fillWidth: true
                Layout.topMargin: Kirigami.Units.smallSpacing
            }
        }
    }

    CollectionTab {
        wallPage: page
        wallModel: wm
    }

    ChangesTab {
        wallPage: page
        wallModel: wm
    }
}
