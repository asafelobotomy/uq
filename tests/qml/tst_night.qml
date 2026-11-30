import QtQuick
import QtTest
import "../../shell/logic/night.js" as N

TestCase {
    name: "Night"

    function test_values_fill_in_defaults() {
        compare(N.values(undefined), { enabled: false, temperature: 4000, schedule: "sun",
                                       from: "20:00", to: "06:00" });
        compare(N.values({ enabled: true, temperature: 3200, schedule: "custom", from: "21:30",
                           to: "07:00" }),
                { enabled: true, temperature: 3200, schedule: "custom", from: "21:30", to: "07:00" });
        // Wrong kinds and out-of-range values never reach the slider.
        compare(N.values({ enabled: "yes", temperature: 99, schedule: "dusk" }).enabled, false);
        compare(N.values({ temperature: 99 }).temperature, 1000);
        compare(N.values({ temperature: "hot" }).temperature, 4000);
        compare(N.values({ schedule: "dusk" }).schedule, "sun");
    }

    function test_slider_is_warmest_at_the_right() {
        compare(N.warmth(6000), 0);
        compare(N.warmth(1000), 1);
        compare(N.warmth(3500), 0.5);
        compare(N.kelvin(0), 6000);
        compare(N.kelvin(1), 1000);
        compare(N.kelvin(0.5), 3500);
        // To the nearest 100 K, and never out of range.
        compare(N.kelvin(0.333), 4300);
        compare(N.kelvin(7), 1000);
    }

    function test_steps_stop_at_the_ends() {
        compare(N.stepped(4000, 1), 3750);
        compare(N.stepped(4000, -1), 4250);
        compare(N.stepped(1100, 1), 1000);
        compare(N.stepped(5900, -1), 6000);
    }

    function test_hours_in_words() {
        var n = N.values({ enabled: true });
        compare(N.hours(n, true), "Sunset to sunrise");
        // Sunset needs a place: without one the set hours apply.
        compare(N.hours(n, false), "20:00 to 06:00");
        compare(N.hours(N.values({ schedule: "always" }), true), "On all day");
        compare(N.hours(N.values({ schedule: "custom", from: "22:00", to: "05:30" }), true),
                "22:00 to 05:30");
    }
}
