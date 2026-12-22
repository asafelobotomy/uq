// Stocks, news, world clock and the clock's calendars: an ordered list.
import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../core"
import "../../logic/barlayout.js" as L
import "../../logic/ticker.js" as T
import "../../logic/weather.js" as Weather
import "../../logic/work.js" as Work
import "../islands"

ColumnLayout {
    id: listBox
    // Passed in from IslandForm.qml.
    property var pop

    // What each island's list holds: its option, title and size, what the field asks for, how a
    // typed entry is cleaned (null: refused, with `wrong`), the call that tries it first, and
    // the line about where it is asked.
    readonly property var kinds: ({
        stocks: { key: "symbols", title: "Symbols", max: 12, ask: "Add a symbol, e.g. AAPL, ^GSPC, BTC-USD",
            clean: T.cleanSymbol, wrong: "That isn't a ticker symbol",
            note: "Quotes may be delayed. Only the symbols are sent." },
        news: { key: "feeds", title: "Feeds", max: 8, ask: "https://… feed address", length: 512,
            clean: t => T.validFeed(t) ? t.trim() : null, wrong: "Use the feed's https:// address",
            check: "PreviewFeed", bad: "That address isn't a feed uQ can read",
            note: "uQ asks only these sites for their headlines." },
        worldclock: { key: "zones", title: "Time zones", max: 4, ask: "Time zone, e.g. Europe/Paris",
            clean: T.cleanZone, wrong: "Use a zone name like Europe/Paris" },
        clock: { key: "calendars", title: "Calendars", max: 8, ask: "https://… address ending in .ics", length: 512,
            clean: T.cleanCalendar, wrong: "Use the calendar's https:// address",
            check: "PreviewCalendar", bad: "That address isn't a calendar uQ can read",
            note: "Their events show under the month. Your calendar's site gives the address (Google: Settings, Secret address in iCal format). uQ only reads them, and asks only these sites." }
    })
    readonly property var kind: kinds[pop.island] || null
    readonly property string listKey: kind ? kind.key : ""
    readonly property var list: pop.opts[listKey] || []
    readonly property int max: kind ? kind.max : 0
    visible: kind !== null
    spacing: 2
    Layout.fillWidth: true
    Layout.topMargin: Theme.gapIn

    function label(v) {
        if (pop.island === "clock")
            return calendarName(v);
        if (pop.island !== "news")
            return pop.island === "worldclock" ? v.split("/").pop().replace(/_/g, " ") : v;
        var info = Bridge.news && Array.isArray(Bridge.news.feeds) ? Bridge.news.feeds : [];
        for (var i = 0; i < info.length; i++)
            if (info[i] && info[i].url === v && typeof info[i].title === "string" && info[i].title !== "")
                return info[i].title.slice(0, 80) + (info[i].ok === false ? " (can't be read)" : "");
        for (var j = 0; j < T.PRESET_FEEDS.length; j++)
            if (T.PRESET_FEEDS[j].url === v)
                return T.PRESET_FEEDS[j].name;
        return v;
    }
    // A calendar's own name; its address holds its secret, so only the site stands in for it.
    function calendarName(v) {
        var info = Bridge.calendar && Array.isArray(Bridge.calendar.calendars) ? Bridge.calendar.calendars : [];
        var c = info[listBox.list.indexOf(v)] || {};
        return (c.name ? String(c.name).slice(0, 80) : v.split("/")[2]) + (c.ok === false ? " (can't be read)" : "");
    }
    function put(v) {
        pop.addError = "";
        pop.setList(listKey, list.concat([v]));
        addInput.clear();
    }
    function add(text) {
        var v = kind.clean(text);
        if (v === null) {
            pop.addError = kind.wrong;
            return;
        }
        if (list.indexOf(v) >= 0 || list.length >= max) {
            pop.addError = list.length >= max ? "The list is full" : "Already on the list";
            return;
        }
        if (!kind.check) {
            listBox.put(v);
            return;
        }
        var k = kind;
        pop.addError = "Checking…";
        Bridge.call(k.check, [v]).then(function () {
            listBox.put(v);
        }).catch(function () {
            pop.addError = k.bad;
        });
    }

    UqText {
        text: listBox.kind ? listBox.kind.title : ""
        color: Theme.textMuted
    }
    UqText {
        visible: listBox.list.length === 0
        text: "None yet."
        color: Theme.textMuted
    }
    Repeater {
        model: listBox.visible ? listBox.list : []
        delegate: RowLayout {
            id: lrow
            required property string modelData
            required property int index
            spacing: 2
            Layout.fillWidth: true
            UqText {
                text: listBox.label(lrow.modelData)
                Layout.fillWidth: true
            }
            MenuRow {
                text: "Move up"
                icon: "go-up"
                enabled: lrow.index > 0
                opacity: enabled ? 1 : 0.4
                Accessible.name: "Move " + listBox.label(lrow.modelData) + " up"
                onActivated: pop.setList(listBox.listKey, pop.listMove(listBox.list, lrow.index, -1))
            }
            MenuRow {
                text: "Move down"
                icon: "go-down"
                enabled: lrow.index < listBox.list.length - 1
                opacity: enabled ? 1 : 0.4
                Accessible.name: "Move " + listBox.label(lrow.modelData) + " down"
                onActivated: pop.setList(listBox.listKey, pop.listMove(listBox.list, lrow.index, 1))
            }
            MenuRow {
                text: "Remove"
                icon: "list-remove"
                Accessible.name: "Remove " + listBox.label(lrow.modelData)
                onActivated: pop.setList(listBox.listKey, listBox.list.filter(function (x) { return x !== lrow.modelData; }))
            }
        }
    }
    RowLayout {
        spacing: Theme.gapIn
        Layout.fillWidth: true
        UqInput {
            id: addInput
            Layout.fillWidth: true
            maximumLength: listBox.kind && listBox.kind.length ? listBox.kind.length : 64
            placeholder: listBox.kind ? listBox.kind.ask : ""
            Accessible.name: placeholder
            onAccepted: listBox.add(text)
        }
        MenuRow {
            text: "Add"
            onActivated: listBox.add(addInput.text)
        }
    }
    UqText {
        visible: pop.addError !== ""
        text: pop.addError
        color: Theme.textMuted
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }
    Flow {
        visible: (pop.island === "news" || pop.island === "worldclock") && listBox.list.length < listBox.max
        spacing: 2
        Layout.fillWidth: true
        Repeater {
            model: pop.island === "news"
                ? T.PRESET_FEEDS.filter(function (p) { return listBox.list.indexOf(p.url) < 0; })
                : (pop.island === "worldclock"
                   ? pop.suggestedZones.filter(function (z) { return listBox.list.indexOf(z) < 0; })
                       .map(function (z) { return { name: z.split("/").pop().replace(/_/g, " "), url: z }; })
                   : [])
            delegate: MenuRow {
                required property var modelData
                text: "+ " + modelData.name
                Accessible.name: "Add " + modelData.name
                onActivated: pop.setList(listBox.listKey, listBox.list.concat([modelData.url]))
            }
        }
    }
    UqText {
        visible: text !== ""
        text: listBox.kind && listBox.kind.note ? listBox.kind.note : ""
        color: Theme.textMuted
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }
}
