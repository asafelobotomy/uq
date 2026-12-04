import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import Quickshell
import "../../core"
import "../../logic/shellprefs.js" as ShellPrefs
import "../../logic/clockface.js" as Face
import ".."
import "clock"

// The clock (`clock`). Icon: the hour over the minutes. Small: the time. Medium: the time and
// the short date. Large: the time and the date as chosen (shell.bar.options.clock: seconds, and
// no, short or long date). The time is drawn in the chosen style (shell.bar.options.clock.style,
// see clock/ClockTime.qml): figures, figures with a blinking colon, flip cards, a clock face
// (also at Icon), words (Medium, without the date, and Large) or binary dots. A click shows this month's calendar, today framed, its weeks starting
// on Monday (UK) or Sunday (US), and under it the 12-hour / 24-hour switch (shell.clock_24h, also
// in the island's own settings and in Settings > Date and time, where UK/US dates
// (shell.date_format) are set too).
Island {
    id: root

    readonly property var opts: BarLayout.options.clock || ({})
    readonly property bool seconds: opts.seconds === true && !isIcon
    // Words need room: Small falls back to figures, and Medium has no room left for the date.
    readonly property string style: {
        var s = Face.style(opts);
        return s === "words" && size === "small" ? "digital" : s;
    }
    readonly property bool faceIcon: isIcon && style === "analog"
    readonly property string dateStyle: (size === "icon" || size === "small") ? "none"
        : (style === "words" && size === "medium") ? "none"
        : (opts.date === "none" ? "none" : (size === "medium" ? "short" : (opts.date === "long" ? "long" : "short")))
    readonly property var dates: ShellPrefs.datePatterns(Settings.values.shell)
    readonly property var weekLocale: Qt.locale(dates.locale)
    readonly property bool h24: ShellPrefs.clock24(Settings.values.shell)
    // The 12/24-hour clock: saved by uqd, which sends the settings back to every clock.
    function setClock24(on) {
        if (on === root.h24)
            return;
        Bridge.call("SetSetting", ShellPrefs.clock24Args(on)).catch(function (e) {
            console.warn("uq[QUICK-001] 12/24-hour clock: " + e);
        });
    }
    readonly property string timeFormat: {
        var f = ShellPrefs.clockFormat(Settings.values.shell);
        return seconds ? f.replace("mm", "mm:ss") : f;
    }

    Accessible.role: Accessible.Button
    Accessible.name: Qt.formatDateTime(clock.date, dates.long) + ", " + Qt.formatDateTime(clock.date, timeFormat)

    SystemClock {
        id: clock
        precision: Face.ticks(root.style, root.seconds, Settings.reduceMotion) && !root.isIcon
            ? SystemClock.Seconds : SystemClock.Minutes
    }

    // Icon: two short lines, so they stay readable in a square.
    Column {
        visible: root.isIcon && !root.faceIcon
        anchors.centerIn: parent
        spacing: -2
        UqText {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatDateTime(clock.date, root.h24 ? "HH" : "h")
            baseBold: true
        }
        UqText {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatDateTime(clock.date, "mm")
            color: Theme.textMuted
        }
    }

    // Icon, as a clock face: the face fills the square.
    Loader {
        active: root.faceIcon
        anchors.centerIn: parent
        sourceComponent: AnalogFace {
            date: clock.date
            side: Math.min(root.room, root.height - Theme.gapIn * 2)
        }
    }

    RowLayout {
        visible: !root.isIcon
        anchors.centerIn: parent
        width: Math.min(implicitWidth, root.room)
        spacing: Theme.gapIn

        ClockTime {
            objectName: "clockTime"
            style: root.style
            date: clock.date
            h24: root.h24
            seconds: root.seconds
            room: root.height - Theme.gapIn * 2
            compact: root.size === "small"
            Layout.minimumWidth: implicitWidth
            Layout.alignment: Qt.AlignVCenter
        }
        UqText {
            visible: root.dateStyle !== "none"
            text: Qt.formatDateTime(clock.date, root.dateStyle === "long" ? root.dates.long : root.dates.short)
            color: Theme.textMuted
            Layout.fillWidth: true
        }
    }

    MouseArea {
        anchors.fill: parent
        onClicked: {
            if (popup.open && popup.anchorItem === root)
                popup.hide();
            else
                popup.show(root, calendar);
        }
    }

    LazyPopup {
        id: popup
    }

    Component {
        id: calendar
        ColumnLayout {
            spacing: Theme.gapIn
            width: Theme.fontSize * 22

            UqText {
                Layout.alignment: Qt.AlignHCenter
                text: Qt.formatDate(clock.date, root.dates.full)
            }
            DayOfWeekRow {
                Layout.fillWidth: true
                locale: root.weekLocale
                delegate: UqText {
                    required property string shortName
                    horizontalAlignment: Text.AlignHCenter
                    text: shortName
                    color: Theme.textMuted
                }
            }
            MonthGrid {
                Layout.fillWidth: true
                month: clock.date.getMonth()
                year: clock.date.getFullYear()
                locale: root.weekLocale
                // Today sits in a frame in the accent colour; days of the months either side
                // are muted.
                delegate: Item {
                    id: day
                    required property var model
                    // From the clock, not the model's `today`, so it moves on at midnight.
                    readonly property bool today: model.day === clock.date.getDate()
                        && model.month === clock.date.getMonth() && model.year === clock.date.getFullYear()
                    implicitWidth: dayText.implicitWidth + 8
                    implicitHeight: dayText.implicitHeight + 6
                    Accessible.role: Accessible.StaticText
                    Accessible.name: today ? "Today, " + Qt.formatDate(model.date, root.dates.long) : String(model.day)
                    Rectangle {
                        anchors.centerIn: parent
                        visible: day.today
                        width: Math.max(parent.height, dayText.implicitWidth + 8)
                        height: parent.height
                        radius: Math.min(Theme.radius, height / 2)
                        color: Qt.rgba(Theme.accent.r, Theme.accent.g, Theme.accent.b, 0.18)
                        border.color: Theme.accent
                        border.width: 2
                    }
                    UqText {
                        id: dayText
                        anchors.centerIn: parent
                        horizontalAlignment: Text.AlignHCenter
                        text: day.model.day
                        color: day.today ? Theme.accent : (day.model.month === clock.date.getMonth() ? Theme.text : Theme.textMuted)
                        baseBold: day.today
                    }
                }
            }
            // 12-hour or 24-hour, each drawn as the time now.
            ClockChoice {
                Layout.fillWidth: true
                Layout.topMargin: Theme.gapIn
                date: clock.date
                h24: root.h24
                onChosen: function (on) { root.setClock24(on); }
            }
        }
    }
}
