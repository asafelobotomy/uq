pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../../../core"
import "../../../logic/calendar.js" as C
import ".."

// The clock's popup: a month, today framed, its weeks starting on Monday (UK) or Sunday (US);
// the events of the chosen day from the subscribed calendars; timers and alarms; and the 12-hour / 24-hour switch. The arrows, PageUp and PageDown
// or the wheel step through the months; a click on the month's name goes back to this one.
ColumnLayout {
    id: root

    required property date date
    required property bool h24
    /// ShellPrefs.datePatterns(): `full` and `long`.
    required property var dates
    readonly property var weekLocale: Qt.locale(dates.locale)
    required property string timeFormat
    /// How many calendars are chosen in the clock's settings.
    property int calendars: 0
    signal clock24(bool on)
    signal editCalendars()

    readonly property string today: C.key(date)
    /// The day whose events are listed; "" is today, so it moves on at midnight.
    property string picked: ""
    readonly property string day: picked === "" ? today : picked
    // The grid shows six weeks at most, from up to a week before the month.
    readonly property var busy: C.busy(C.events(Bridge.calendar),
        C.key(new Date(shown.getFullYear(), shown.getMonth(), -7)), C.key(new Date(shown.getFullYear(), shown.getMonth() + 1, 14)))

    /// Months from this one: 0 is now, so it moves on by itself at the end of the month.
    property int offset: 0
    readonly property date shown: new Date(date.getFullYear(), date.getMonth() + offset, 1)

    function step(by) {
        // A hundred years either way is plenty, and keeps the date valid.
        root.offset = Math.max(-1200, Math.min(1200, root.offset + by));
    }

    /// List the day `by` days after `key`, and turn to its month. The arrow keys follow it there.
    function go(key, by) {
        const d = C.day(key);
        d.setDate(d.getDate() + by);
        const to = C.key(d);
        root.picked = to === root.today ? "" : to;
        root.offset = (d.getFullYear() - root.date.getFullYear()) * 12 + d.getMonth() - root.date.getMonth();
        if (by === 0)
            return;
        // Next turn: another month's days are being laid out.
        Qt.callLater(function () {
            for (const item of grid.contentItem.children)
                if (item.key === to)
                    item.forceActiveFocus();
        });
    }

    spacing: Theme.gapIn
    width: Theme.fontSize * 22
    // PageUp and PageDown work as soon as it opens.
    Component.onCompleted: forceActiveFocus()
    Keys.onPressed: event => {
        if (event.key !== Qt.Key_PageUp && event.key !== Qt.Key_PageDown)
            return;
        root.step(event.key === Qt.Key_PageUp ? -1 : 1);
        event.accepted = true;
    }

    UqText {
        Layout.alignment: Qt.AlignHCenter
        text: Qt.formatDate(root.date, root.dates.full)
        color: Theme.textMuted
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: Theme.gapIn
        UqChip {
            bold: true
            rest: "transparent"
            objectName: "monthBack"
            label: "‹"
            said: "The month before"
            onActivated: root.step(-1)
        }
        Item { Layout.fillWidth: true }
        UqChip {
            bold: true
            rest: "transparent"
            objectName: "monthName"
            label: Qt.formatDate(root.shown, "MMMM yyyy")
            said: root.offset === 0 ? label : label + ", back to this month"
            onActivated: {
                root.offset = 0;
                root.picked = "";
            }
        }
        Item { Layout.fillWidth: true }
        UqChip {
            bold: true
            rest: "transparent"
            objectName: "monthNext"
            label: "›"
            said: "The month after"
            onActivated: root.step(1)
        }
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
        id: grid
        objectName: "monthGrid"
        Layout.fillWidth: true
        month: root.shown.getMonth()
        year: root.shown.getFullYear()
        locale: root.weekLocale
        WheelHandler {
            // One notch, one month; a touchpad's small steps add up to a notch first.
            property real turned: 0
            acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
            onWheel: event => {
                turned += event.angleDelta.y;
                if (Math.abs(turned) < 120)
                    return;
                root.step(turned > 0 ? -1 : 1);
                turned = 0;
            }
        }
        // Today sits in a frame in the accent colour; days of the months either side are muted.
        delegate: UqPick {
            id: day
            required property var model
            // The grid's dates are at midnight UTC.
            readonly property string key: C.key(new Date(model.year, model.month, model.day))
            // From the clock, not the model's `today`, so it moves on at midnight.
            readonly property bool today: model.day === root.date.getDate()
                && model.month === root.date.getMonth() && model.year === root.date.getFullYear()
            implicitWidth: dayText.implicitWidth + 8
            implicitHeight: dayText.implicitHeight + 6
            readonly property bool has: root.busy[key] === true
            // Without a calendar there is nothing to choose a day for.
            usable: root.calendars > 0
            hovered: dayMouse.containsMouse
            selected: usable && !today && root.day === key
            activeFocusOnTab: usable && (root.day === key || activeFocus)
            objectName: "day-" + key
            Accessible.role: usable ? Accessible.Button : Accessible.StaticText
            Accessible.name: (today ? "Today, " : "") + Qt.formatDate(C.day(key), root.dates.long) + (has ? ", has events" : "")
            Accessible.onPressAction: pick()
            Keys.onPressed: event => {
                const by = { [Qt.Key_Left]: -1, [Qt.Key_Right]: 1, [Qt.Key_Up]: -7, [Qt.Key_Down]: 7 }[event.key];
                if (by === undefined || !usable)
                    return;
                root.go(key, by);
                event.accepted = true;
            }
            function pick() {
                if (usable)
                    root.go(key, 0);
            }
            MouseArea {
                id: dayMouse
                anchors.fill: parent
                enabled: day.usable
                hoverEnabled: true
                onClicked: day.pick()
            }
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
                color: day.today ? Theme.accent : (day.model.month === grid.month ? day.ink : day.inkMuted)
                baseBold: day.today
            }
            Rectangle {
                visible: day.has
                anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 1 }
                width: 4
                height: 4
                radius: 2
                color: day.selected ? day.ink : Theme.accent
            }
        }
    }

    DayEvents {
        Layout.fillWidth: true
        Layout.topMargin: Theme.gapIn
        day: root.day
        today: root.today
        dateFormat: root.dates.long
        timeFormat: root.timeFormat
        calendars: root.calendars
        onEditCalendars: root.editCalendars()
    }
    Rectangle {
        Layout.fillWidth: true
        Layout.topMargin: Theme.gapIn
        implicitHeight: 1
        color: Theme.border
    }
    TimerPanel {
        Layout.fillWidth: true
        h24: root.h24
    }
    Rectangle {
        Layout.fillWidth: true
        Layout.topMargin: Theme.gapIn
        implicitHeight: 1
        color: Theme.border
    }

    // 12-hour or 24-hour, each drawn as the time now.
    ClockChoice {
        Layout.fillWidth: true
        Layout.topMargin: Theme.gapIn
        date: root.date
        h24: root.h24
        onChosen: function (on) { root.clock24(on); }
    }
}
