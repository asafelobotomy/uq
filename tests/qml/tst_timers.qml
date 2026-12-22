import QtQuick
import QtTest
import "../../shell/core"
import "../../shell/timers"
import "../../shell/bar/islands/clock"
import "../../shell/logic/timers.js" as T
import "../../shell/logic/calendar.js" as C

// Timers and alarms: what the clock, its popup and the ringing card make of uqd's list, and the
// popup's calendar.
TestCase {
    id: tc
    name: "timers"
    visible: true
    when: windowShown
    width: 500
    height: 700

    property var changes: []

    function entry(o) {
        return Object.assign({ id: "a", name: "", at: 1000, seconds: 60 }, o);
    }
    function alarm(o) {
        return entry(Object.assign({ time: "07:30", seconds: 0 }, o));
    }
    function cleanup() {
        Timers.all = [];
        Bridge.calendar = null;
        tc.changes = [];
    }

    Component {
        id: card
        RingBody {
            onChanged: function (id, what) { tc.changes = tc.changes.concat([id + " " + what]); }
        }
    }
    Component {
        id: popup
        CalendarPopup {
            date: new Date(2026, 11, 22, 9, 30)
            h24: true
            timeFormat: "HH:mm"
            dates: ({ full: "dddd d MMMM yyyy", long: "d MMMM", short: "d MMM", locale: "en_GB" })
        }
    }

    function test_countdown() {
        compare(T.countdown(5), "0:05");
        compare(T.countdown(605), "10:05");
        compare(T.countdown(3729), "1:02:09");
        compare(T.left(entry({ at: 100 }), 98.2), 2);
        compare(T.left(entry({ at: 100 }), 200), 0);
        compare(T.left(entry({ paused: 42 }), 9999), 42);
    }
    function test_words() {
        compare(T.clock("07:30", true), "07:30");
        compare(T.clock("00:05", false), "12:05 am");
        compare(T.clock("19:30", false), "7:30 pm");
        compare(T.days([1, 2, 3, 4, 5]), "Weekdays");
        compare(T.days([1, 3]), "Mon, Wed");
        compare(T.title(alarm({})), "Alarm");
        compare(T.detail(alarm({})), "Once");
        compare(T.detail(alarm({ off: true, days: [6, 7] })), "Off");
    }
    function test_a_row_says_it_in_one_line() {
        compare(T.line({ time: "07:30", days: [1, 2, 3, 4, 5] }), "Weekdays");
        compare(T.line({ time: "07:30", name: "Bins", days: [1] }), "Bins (mon)");
        compare(T.line({ seconds: 60, name: "Tea", paused: 12 }), "Tea (paused)");
        compare(T.line({ seconds: 60, name: "" }), "Timer");
    }

    // A row's copy of the list isn't an Array to JavaScript.
    function test_days_of_a_rows_own_copy() {
        compare(T.days({ length: 5, 0: 1, 1: 2, 2: 3, 3: 4, 4: 5 }), "Weekdays");
        compare(T.days(undefined), "");
    }

    function test_what_was_typed() {
        compare(T.request("10 min tea"), "timer 10 min tea");
        compare(T.request("7:30 weekdays"), "alarm 7:30 weekdays");
        compare(T.request("7 am"), "alarm 7 am");
        compare(T.request("alarm 7"), "alarm 7");
        compare(T.request("5 minute timer"), "5 minute timer");
        compare(T.request("  "), "");
    }
    function test_order_and_soonest() {
        var all = [alarm({ id: "al" }), entry({ id: "late", at: 50 }), entry({ id: "soon", at: 20 }),
            entry({ id: "held", at: 1, paused: 9 }), alarm({ id: "rings", ringing: true })];
        compare(T.soonest(all).id, "soon");
        compare(T.soonest([alarm({})]), null);
        compare(T.ordered(all).map(e => e.id), ["rings", "held", "soon", "late", "al"]);
        compare(T.list({}), []);
        compare(T.list([null, { id: 1 }, entry({})]).length, 1);
    }
    function test_the_list_follows_uqd() {
        Bridge.event("TimersChanged", [entry({ at: Date.now() / 1000 + 90 }), alarm({ id: "b", ringing: true })]);
        compare(Timers.all.length, 2);
        compare(Timers.ringing.length, 1);
        verify(Timers.tick.running);
        Bridge.event("TimersChanged", []);
        verify(!Timers.tick.running);
    }
    function test_the_card_answers() {
        var c = createTemporaryObject(card, tc, { entries: [entry({ name: "Tea", ringing: true })] });
        verify(waitForRendering(c));
        mouseClick(findChild(c, "snooze"));
        findChild(c, "stop").forceActiveFocus();
        keyClick(Qt.Key_Return);
        compare(tc.changes, ["a snooze", "a stop"]);
    }
    function test_the_calendar_steps() {
        var p = createTemporaryObject(popup, tc);
        verify(waitForRendering(p));
        var grid = findChild(p, "monthGrid");
        compare(grid.month, 11);
        mouseClick(findChild(p, "monthNext"));
        compare(grid.month, 0);
        compare(grid.year, 2027);
        keyClick(Qt.Key_PageUp);
        compare(grid.month, 11);
        mouseWheel(grid, 40, 40, 0, 120);
        compare(grid.month, 10);
        mouseClick(findChild(p, "monthName"));
        compare(grid.month, 11);
        compare(p.offset, 0);
    }
    function test_the_popup_lists_them() {
        Timers.all = [entry({ paused: 65, name: "Pasta" }), alarm({ id: "b" })];
        var p = createTemporaryObject(popup, tc);
        verify(waitForRendering(p));
        var hold = findChild(p, "hold");
        verify(hold !== null);
        compare(hold.label, "Go on");
    }

    function happening(o) {
        return Object.assign({ title: "X", from: "2026-12-24", to: "2026-12-24", start: 0, end: 0 }, o);
    }
    function test_days_with_events() {
        var all = C.events({ events: [happening({ to: "2026-12-26", all_day: true }), happening({ title: "Y", start: 5, end: 5 }), { title: 3 }] });
        compare(all.length, 2);
        compare(C.on(all, "2026-12-24").map(e => e.title), ["X", "Y"]);
        compare(C.on(all, "2026-12-27").length, 0);
        compare(Object.keys(C.busy(all, "2026-12-25", "2027-01-10")), ["2026-12-25", "2026-12-26"]);
        compare(C.note({ calendars: [{ name: "Work", ok: false }, { name: "Home", ok: true }] }), "Couldn't read Work just now");
        compare(C.note(null), "");
    }
    function test_when_a_thing_is_on() {
        var at = (d, h, m) => new Date(2026, 11, d, h, m).getTime() / 1000;
        compare(C.when(happening({ start: at(24, 9, 0), end: at(24, 9, 30) }), "2026-12-24", "HH:mm"), "09:00 to 09:30");
        var night = happening({ to: "2026-12-26", start: at(24, 22, 0), end: at(26, 2, 0) });
        compare(C.when(night, "2026-12-24", "HH:mm"), "from 22:00");
        compare(C.when(night, "2026-12-25", "HH:mm"), "All day");
        compare(C.when(night, "2026-12-26", "HH:mm"), "until 02:00");
    }
    function test_a_day_shows_its_events() {
        Bridge.calendar = { events: [happening({ title: "Party", all_day: true })] };
        var p = createTemporaryObject(popup, tc, { calendars: 1 });
        verify(waitForRendering(p));
        compare(p.day, "2026-12-22");
        compare(findChild(p, "dayEvent"), null);
        var cell = findChild(p, "day-2026-12-24");
        verify(cell.has);
        mouseClick(cell);
        compare(p.day, "2026-12-24");
        tryVerify(() => findChild(p, "dayEvent") !== null);
        cell.forceActiveFocus();
        keyClick(Qt.Key_Down);
        compare(p.day, "2026-12-31");
        tryVerify(() => findChild(p, "day-2026-12-31").activeFocus);
        keyClick(Qt.Key_Right);
        compare(p.day, "2027-01-01");
        compare(findChild(p, "monthGrid").month, 0);
        tryVerify(() => findChild(p, "day-2027-01-01").activeFocus);
    }
}
