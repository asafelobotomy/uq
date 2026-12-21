import QtQuick
import QtTest
import "../../apps/uq-settings/qml/pages/problems/drives.js" as DH

// The words on Problems › Drive health.
TestCase {
    name: "driveHealth"

    function test_sizes_as_drives_are_sold() {
        compare(DH.sizeText(256060514304), "256 GB");
        compare(DH.sizeText(1000204886016), "1.0 TB");
    }

    function test_time_switched_on_data() {
        return [
            { tag: "one", hours: 1, text: "1 hour" },
            { tag: "hours", hours: 47, text: "47 hours" },
            { tag: "days", hours: 240, text: "10 days" },
            { tag: "months", hours: 8760, text: "12 months" },
            { tag: "years", hours: 21900, text: "2.5 years" }
        ];
    }
    function test_time_switched_on(d) {
        compare(DH.hoursText(d.hours), d.text);
    }

    function test_what_a_drive_holds() {
        const d = { size: 256060514304, kind: "ssd", holds: ["/"] };
        compare(DH.placeText(d), "256 GB SSD · holds the system");
        d.holds = ["/", "/home", "/swap", "/var/log"];
        compare(DH.placeText(d), "256 GB SSD · holds the system, /home, /swap and 1 more");
        compare(DH.placeText({ size: 16e9, kind: "other", holds: [] }), "16 GB drive");
    }

    function test_facts_leave_out_what_is_not_known() {
        compare(DH.factsText({ temp_c: null, hours: null, percent_used: null, bad_sectors: null }), "");
        compare(DH.factsText({ temp_c: 0, hours: 1, percent_used: 0, bad_sectors: 0 }),
            "0 °C · switched on for 1 hour in all · 0% of its life used · no bad spots");
        // Bad spots are a finding of their own.
        compare(DH.factsText({ bad_sectors: 8 }), "");
    }

    function test_every_verdict_has_a_word() {
        compare(["failing", "watch", "good", "unknown"].map(DH.levelText),
            ["Failing", "Needs a look", "Healthy", "Not known"]);
    }
}
