// uqpad's Settings page: game controllers on the desktop, and the on-screen keyboard.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic

SettingsPage {
    id: page
    pageId: "uqpad"

    property var ctx
    property string highlight
    property var config: null
    property var status: null
    property string problem: ""

    function refresh() {
        if (!page.ctx)
            return;
        page.ctx.command.run("status", [], r => {
            page.status = r && !r.error ? r.output : null;
        });
    }

    function done(r) {
        page.problem = Logic.problemOf(r);
        page.refresh();
    }

    /// The rows that aren't at their default: Settings marks them, and puts one back.
    readonly property var changedSettings: Logic.changed(page.config)
    function resetSetting(id) {
        if (id === "radial")
            page.ctx.command.run("radial-reset", [], page.done);
        else
            page.setValue(id, Logic.defaultOf(page.config, id));
    }

    function setValue(key, value) {
        page.ctx.command.run("set", [key, String(value)], page.done);
    }

    onCtxChanged: {
        if (!page.ctx)
            return;
        page.ctx.command.watch("config", r => {
            if (r && !r.error)
                page.config = r.output;
            page.refresh();
        });
    }

    // A controller plugged in while the page is open shows up without a click.
    Timer {
        interval: 3000
        running: page.visible && !!page.ctx
        repeat: true
        onTriggered: page.refresh()
    }

    banners: [
        ErrorCard {
            visible: page.problem !== ""
            title: "That didn't work"
            detail: page.problem
        }
    ]

    SettingsTab {
        title: "Controller"
        iconName: "input-gaming"

        SettingsCard {
            title: "Game controller"
            iconName: "input-gaming"
            help: "An Xbox, PlayStation, Switch or other controller moves around the whole desktop: windows, the bar, menus and Settings. Nothing to set up; it works when plugged in or paired."
            UqLabel {
                text: Logic.describe(page.status)
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            SwitchRow {
                settingId: "enabled"
                label: "Use a game controller on the desktop"
                iconName: "input-gaming"
                highlight: page.highlight
                value: page.config ? page.config.enabled !== false : true
                onChosen: v => page.setValue("enabled", v ? "true" : "false")
            }
            SettingRow {
                settingId: "pause"
                label: "Pause"
                iconName: "media-playback-pause"
                highlight: page.highlight
                QQC2.Button {
                    text: Logic.pausedByHand(page.status) ? "Use the controller again" : "Pause the controller"
                    enabled: page.status !== null && page.status.why !== "off"
                    onClicked: page.ctx.command.run(Logic.pausedByHand(page.status) ? "resume" : "pause", [], page.done)
                }
            }
        }

        SettingsCard {
            title: "On-screen keyboard"
            iconName: "input-keyboard"
            help: "A floating keyboard for typing with a controller, a mouse or a touch screen. Drag its top edge to move it. X on the controller opens it."
            SettingRow {
                settingId: "osk"
                label: "On-screen keyboard"
                iconName: "input-keyboard-virtual"
                highlight: page.highlight
                QQC2.Button {
                    text: "Show or hide"
                    onClicked: page.ctx.command.run("osk-toggle", [], page.done)
                }
            }
            SettingRow {
                settingId: "osk_auto"
                label: "Open it by itself"
                iconName: "input-keyboard-virtual"
                highlight: page.highlight
                UqComboBox {
                    model: Logic.OSK_AUTO_LABELS
                    currentIndex: Logic.oskAutoIndex(page.config)
                    onActivated: i => page.setValue("osk_auto", Logic.OSK_AUTO[i])
                }
            }
        }
    }

    RadialTab {
        page: page
    }

    SettingsTab {
        title: "Games"
        iconName: "applications-games"

        SettingsCard {
            title: "While a game has focus"
            iconName: "applications-games"
            help: "A game reads the controller itself, so uQ stands back while one has focus and takes over again when you leave it. Steam games, emulators and anything that opens the controller are recognised. Hold both stick clicks to switch by hand."
            SwitchRow {
                settingId: "pause_in_games"
                label: "Leave the controller to games"
                iconName: "applications-games"
                highlight: page.highlight
                value: page.config ? page.config.pause_in_games !== false : true
                onChosen: v => page.setValue("pause_in_games", v ? "true" : "false")
            }
        }

        SettingsCard {
            title: "Always a game"
            iconName: "list-add"
            help: "For a game uQ doesn't recognise. The window class is shown by `hyprctl activewindow`."
            Repeater {
                model: Logic.classes(page.config ? page.config.games : [])
                delegate: SettingRow {
                    required property string modelData
                    label: modelData
                    iconName: "applications-games"
                    QQC2.Button {
                        text: "Remove"
                        onClicked: page.ctx.command.run("game-remove", [modelData], page.done)
                    }
                }
            }
            SettingRow {
                settingId: "games"
                label: "Add a window"
                iconName: "list-add"
                highlight: page.highlight
                QQC2.TextField {
                    id: gameName
                    placeholderText: "Window class"
                    maximumLength: 128
                    onAccepted: addGame.clicked()
                }
                QQC2.Button {
                    id: addGame
                    text: "Add"
                    enabled: Logic.validClass(gameName.text)
                    onClicked: {
                        page.ctx.command.run("game-add", [gameName.text.trim()], page.done);
                        gameName.text = "";
                    }
                }
            }
        }

        SettingsCard {
            title: "Never a game"
            iconName: "list-remove"
            help: "For a program uQ wrongly leaves the controller to."
            Repeater {
                model: Logic.classes(page.config ? page.config.not_games : [])
                delegate: SettingRow {
                    required property string modelData
                    label: modelData
                    iconName: "window"
                    QQC2.Button {
                        text: "Remove"
                        onClicked: page.ctx.command.run("not-game-remove", [modelData], page.done)
                    }
                }
            }
            SettingRow {
                settingId: "not_games"
                label: "Add a window"
                iconName: "list-add"
                highlight: page.highlight
                QQC2.TextField {
                    id: appName
                    placeholderText: "Window class"
                    maximumLength: 128
                    onAccepted: addApp.clicked()
                }
                QQC2.Button {
                    id: addApp
                    text: "Add"
                    enabled: Logic.validClass(appName.text)
                    onClicked: {
                        page.ctx.command.run("not-game-add", [appName.text.trim()], page.done);
                        appName.text = "";
                    }
                }
            }
        }
    }

    SettingsTab {
        title: "Feel"
        iconName: "preferences-system"

        SettingsCard {
            title: "Sticks"
            iconName: "input-mouse"
            ValueSlider {
                settingId: "pointer_speed"
                label: "Pointer speed"
                iconName: "input-mouse"
                highlight: page.highlight
                from: 0.4
                to: 3
                stepSize: 0.1
                lowLabel: "Slow"
                highLabel: "Fast"
                value: page.config ? page.config.pointer_speed : 1
                onChosen: v => page.setValue("pointer_speed", Logic.number(v))
            }
            ValueSlider {
                settingId: "scroll_speed"
                label: "Scroll speed"
                iconName: "input-mouse"
                highlight: page.highlight
                from: 0.4
                to: 3
                stepSize: 0.1
                lowLabel: "Slow"
                highLabel: "Fast"
                value: page.config ? page.config.scroll_speed : 1
                onChosen: v => page.setValue("scroll_speed", Logic.number(v))
            }
            ValueSlider {
                settingId: "deadzone"
                label: "Stick dead zone"
                iconName: "transform-move"
                highlight: page.highlight
                from: 0.05
                to: 0.5
                stepSize: 0.01
                lowLabel: "Small"
                highLabel: "Large"
                value: page.config ? page.config.deadzone : 0.18
                onChosen: v => page.setValue("deadzone", Logic.number(v))
            }
            UqLabel {
                text: "Raise the dead zone if the pointer drifts on its own."
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
        }

        SettingsCard {
            title: "Buttons"
            iconName: "input-gaming"
            SettingRow {
                settingId: "confirm"
                label: "Confirm with"
                iconName: "dialog-ok"
                highlight: page.highlight
                UqComboBox {
                    model: Logic.CONFIRM_LABELS
                    currentIndex: Logic.confirmIndex(page.config)
                    onActivated: i => page.setValue("confirm", Logic.CONFIRM[i])
                }
            }
        }
    }

    SettingsTab {
        title: "Buttons"
        iconName: "help-contents"

        Repeater {
            model: Logic.BUTTONS
            delegate: SettingsCard {
                id: group
                required property var modelData
                required property int index
                title: modelData[0]
                iconName: "input-gaming"
                Repeater {
                    model: group.modelData[1]
                    delegate: SettingRow {
                        required property var modelData
                        settingId: group.index === 0 && index === 0 ? "buttons" : ""
                        required property int index
                        highlight: page.highlight
                        label: modelData[0]
                        UqLabel {
                            text: modelData[1]
                            wrapMode: Text.Wrap
                            horizontalAlignment: Text.AlignRight
                            Layout.maximumWidth: 420
                        }
                    }
                }
            }
        }
    }
}
