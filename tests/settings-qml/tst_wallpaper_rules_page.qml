import QtQuick
import QtTest
import "../../apps/uq-settings/qml/pages/wallpaper/rules.js" as RJ

TestCase {
    name: "wallpaperRulesPage"

    function fields(extra) {
        return Object.assign({ name: "", useTime: false, timeFrom: "21:00", timeTo: "06:00", useDates: false,
            dateFrom: "12-01", dateTo: "12-31", days: [], state: "", isFolder: false, path: "/a.jpg" }, extra);
    }

    function test_build_takes_only_the_conditions_switched_on() {
        compare(RJ.build(fields({ useTime: true })).rule, { time_from: "21:00", time_to: "06:00", image: "/a.jpg" });
        compare(RJ.build(fields({ name: " Nights ", state: "dark", isFolder: true, path: "/n" })).rule,
            { name: "Nights", state: "dark", folder: "/n" });
        compare(RJ.build(fields({ days: [7, 6] })).rule, { days: [6, 7], image: "/a.jpg" });
        compare(RJ.build(fields({ useDates: true, dateFrom: "07-14", dateTo: "07-14" })).rule,
            { date_from: "07-14", date_to: "07-14", image: "/a.jpg" });
    }

    function test_build_explains_what_is_missing() {
        verify(RJ.build(fields({})).error.indexOf("Choose when") === 0);
        // Every day is no condition at all.
        verify(RJ.build(fields({ days: [1, 2, 3, 4, 5, 6, 7] })).error !== undefined);
        verify(RJ.build(fields({ useTime: true, timeFrom: "25:00" })).error.indexOf("hours and minutes") > 0);
        verify(RJ.build(fields({ useTime: true, timeFrom: "08:00", timeTo: "08:00" })).error !== undefined);
        compare(RJ.build(fields({ state: "dnd", path: "" })).error, "Choose a picture.");
        compare(RJ.build(fields({ state: "dnd", path: "x", isFolder: true })).error, "Choose a folder.");
    }

    function test_words() {
        compare(RJ.whenText({ days: [1, 2, 3, 4, 5], time_from: "09:00", time_to: "17:00", state: "plugged" }),
            "Weekdays, 09:00 to 17:00, plugged in");
        compare(RJ.whenText({ date_from: "12-24", date_to: "12-26" }), "24 Dec to 26 Dec");
        compare(RJ.whenText({ date_from: "07-14", date_to: "07-14" }), "On 14 Jul");
        compare(RJ.whenText({ days: [6, 7] }), "Weekends");
        compare(RJ.whenText({ days: [1, 3] }), "Mon, Wed");
        compare(RJ.whenText({ state: "dnd" }), "With do not disturb on");
        compare(RJ.showText({ folder: "/usr/share/uq/wallpapers/night" }), "Slideshow: night");
        compare(RJ.showText({ image: "/p/lake.jpg" }), "Picture: lake.jpg");
    }

    function test_list_edits() {
        compare(RJ.moved([1, 2, 3], 0, 1), [2, 1, 3]);
        compare(RJ.moved([1, 2, 3], 0, -1), [1, 2, 3]);
        compare(RJ.without([1, 2, 3], 1), [1, 3]);
        compare(RJ.withRule([1, 2], 1, 9), [1, 9]);
        compare(RJ.withRule([1, 2], -1, 9), [1, 2, 9]);
        compare(RJ.withRule(undefined, -1, 9), [9]);
        compare(RJ.mmdd(2, 31), "02-29");
        compare(RJ.mmdd(12, 5), "12-05");
    }
}
