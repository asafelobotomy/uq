// The Wallpaper page's "Changes" tab: how a slideshow moves on (shuffle, a timer, and at login,
// after waking or when the screen locks) and the rules that show another picture or folder at a
// time of day, on dates or days, or while the theme is dark, on battery or Do not disturb is on.
// Edits the display picked at the top, through the page's WallpaperModel.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "../../components"
import "rules.js" as RJ

SettingsTab {
    id: tab

    // Passed in from WallpaperPage.qml.
    property var wallPage
    property var wallModel

    readonly property var entry: wallPage.shown
    readonly property var rules: Array.isArray(entry.rules) ? entry.rules : []
    readonly property var changeOn: Array.isArray(entry.change_on) ? entry.change_on : []
    readonly property bool timed: entry.interval !== 0
    readonly property var presets: {
        try {
            return JSON.parse(wallModel.presetsJson());
        } catch (e) {
            return [];
        }
    }
    property var pendingPreset: null

    function patch(p) {
        wallModel.patchEntry(wallPage.selected, JSON.stringify(p));
    }
    function setEvent(ev, on) {
        const rest = changeOn.filter(e => e !== ev);
        patch({ change_on: on ? rest.concat([ev]) : rest });
    }
    function usePreset(p) {
        if (rules.length > 0) {
            tab.pendingPreset = p;
            replaceDialog.open();
        } else {
            patch({ rules: p.rules });
        }
    }

    title: "Changes"
    iconName: "media-playlist-shuffle"

    component EventBox: QQC2.CheckBox {
        id: box
        property string event
        objectName: "changeOn-" + event
        checked: tab.changeOn.indexOf(event) >= 0
        onToggled: {
            tab.setEvent(event, checked);
            checked = Qt.binding(() => tab.changeOn.indexOf(box.event) >= 0);
        }
    }

    RuleDialog {
        id: ruleDialog
        toPath: url => tab.wallModel.localPath(url)
        onRuleChosen: (i, rule) => tab.patch({ rules: RJ.withRule(tab.rules, i, rule) })
    }
    Kirigami.PromptDialog {
        id: replaceDialog
        title: "Replace the rules?"
        subtitle: "These rules take the place of the ones there now. Undo in History brings them back."
        standardButtons: Kirigami.Dialog.Cancel
        customFooterActions: [
            Kirigami.Action {
                text: "Replace"
                icon.name: "edit-paste"
                onTriggered: {
                    tab.patch({ rules: tab.pendingPreset.rules });
                    replaceDialog.close();
                }
            }
        ]
    }

    SettingsCard {
        title: "Slideshow"
        iconName: "folder-pictures"
        help: "For a slideshow folder, on the Wallpaper tab or in a rule."

        DisplayPicker {
            wallPage: tab.wallPage
            wallModel: tab.wallModel
            primary: false
        }
        SwitchRow {
            settingId: "wallpaper-shuffle"
            iconName: "media-playlist-shuffle"
            label: "Shuffle"
            help: "Show the pictures in a random order instead of by name."
            highlight: App.highlight
            enabled: tab.wallPage.ready
            value: tab.entry.shuffle === true
            onChosen: v => tab.patch({ shuffle: v })
            Layout.fillWidth: true
        }
        SwitchRow {
            settingId: "wallpaper-timer"
            iconName: "chronometer"
            label: "Change on a timer"
            help: "Off: the picture changes only at the moments below. The time is set on the Wallpaper tab."
            highlight: App.highlight
            enabled: tab.wallPage.ready
            value: tab.timed
            onChosen: v => tab.patch({ interval: v ? 300 : 0 })
            Layout.fillWidth: true
        }
        SettingRow {
            settingId: "wallpaper-change-on"
            iconName: "view-refresh"
            label: "Also change the picture"
            highlight: App.highlight
            enabled: tab.wallPage.ready
            wideControls: true
            Layout.fillWidth: true
            Flow {
                spacing: Kirigami.Units.largeSpacing
                Layout.fillWidth: true
                EventBox {
                    event: "login"
                    text: "Each time you log in"
                }
                EventBox {
                    event: "wake"
                    text: "After waking from sleep"
                }
                EventBox {
                    event: "lock"
                    text: "When the screen locks"
                }
            }
        }
    }

    SettingsCard {
        title: "Rules"
        iconName: "view-calendar-time-spent"
        help: "Show another picture or slideshow at certain times, on certain dates or days, or while something is true. The first rule that fits wins; with none, the Wallpaper tab's choice shows."

        SettingRow {
            settingId: "wallpaper-presets"
            iconName: "games-config-theme"
            label: "Ready-made"
            help: "Rules over uQ's own collection (the Collection tab)."
            highlight: App.highlight
            visible: tab.presets.length > 0
            enabled: tab.wallPage.ready
            wideControls: true
            Layout.fillWidth: true
            Flow {
                spacing: Kirigami.Units.smallSpacing
                Layout.fillWidth: true
                Repeater {
                    model: tab.presets
                    QQC2.Button {
                        // Same padding as ChoiceButton, so the text never touches the frame.
                        leftPadding: Kirigami.Units.largeSpacing * 1.5
                        rightPadding: Kirigami.Units.largeSpacing * 1.5
                        id: presetButton
                        required property var modelData
                        objectName: "preset-" + modelData.id
                        Accessible.name: modelData.name
                        Accessible.description: modelData.about
                        QQC2.ToolTip.visible: hovered
                        QQC2.ToolTip.text: modelData.about
                        readonly property string iconName: ({ "time-of-day": "clock", "seasons": "view-calendar", "seasons-south": "view-calendar", "light-dark": "weather-clear-night" })[modelData.id] || "games-config-theme"
                        contentItem: RowLayout {
                            spacing: Kirigami.Units.smallSpacing
                            Kirigami.Icon {
                                source: presetButton.iconName
                                implicitWidth: Kirigami.Units.iconSizes.small
                                implicitHeight: Kirigami.Units.iconSizes.small
                                Accessible.ignored: true
                            }
                            UqLabel {
                                text: presetButton.modelData.name
                            }
                        }
                        onClicked: tab.usePreset(modelData)
                    }
                }
            }
        }

        Repeater {
            model: tab.rules
            RowLayout {
                id: ruleRow
                required property var modelData
                required property int index
                objectName: "rule-" + index
                spacing: Kirigami.Units.smallSpacing
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing

                Kirigami.Icon {
                    source: ruleRow.modelData.folder ? "folder-pictures" : "image-x-generic"
                    implicitWidth: Kirigami.Units.iconSizes.smallMedium
                    implicitHeight: Kirigami.Units.iconSizes.smallMedium
                    Accessible.ignored: true
                }
                ColumnLayout {
                    spacing: 0
                    Layout.fillWidth: true
                    UqLabel {
                        text: ruleRow.modelData.name || RJ.whenText(ruleRow.modelData)
                        font.bold: true
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                    UqLabel {
                        text: (ruleRow.modelData.name ? RJ.whenText(ruleRow.modelData) + " · " : "") + RJ.showText(ruleRow.modelData)
                        opacity: 0.7
                        elide: Text.ElideMiddle
                        Layout.fillWidth: true
                    }
                }
                Repeater {
                    model: [
                        { icon: "go-up", tip: "Move up", act: "up" },
                        { icon: "go-down", tip: "Move down", act: "down" },
                        { icon: "document-edit", tip: "Change", act: "edit" },
                        { icon: "edit-delete", tip: "Remove", act: "remove" }
                    ]
                    QQC2.ToolButton {
                        required property var modelData
                        objectName: "rule-" + ruleRow.index + "-" + modelData.act
                        icon.name: modelData.icon
                        display: QQC2.AbstractButton.IconOnly
                        enabled: tab.wallPage.ready && !(modelData.act === "up" && ruleRow.index === 0)
                            && !(modelData.act === "down" && ruleRow.index === tab.rules.length - 1)
                        Accessible.name: modelData.tip
                        QQC2.ToolTip.visible: hovered
                        QQC2.ToolTip.text: modelData.tip
                        onClicked: {
                            const i = ruleRow.index;
                            if (modelData.act === "edit")
                                ruleDialog.start(i, ruleRow.modelData);
                            else if (modelData.act === "remove")
                                tab.patch({ rules: RJ.without(tab.rules, i) });
                            else
                                tab.patch({ rules: RJ.moved(tab.rules, i, modelData.act === "up" ? -1 : 1) });
                        }
                    }
                }
            }
        }
        UqLabel {
            objectName: "noRules"
            visible: tab.rules.length === 0
            text: "No rules yet."
            opacity: 0.7
            Layout.leftMargin: Kirigami.Units.largeSpacing
        }
        QQC2.Button {
            objectName: "addRule"
            text: "Add a rule…"
            icon.name: "list-add"
            enabled: tab.wallPage.ready && tab.rules.length < 32
            onClicked: ruleDialog.start(-1, null)
            Layout.leftMargin: Kirigami.Units.largeSpacing
        }
    }
}
