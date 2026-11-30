import QtQuick
import QtTest
import "../../shell/logic/quickui.js" as U

// The parts of quickui.js the Status island's dropdowns added: inputs, the battery to show,
// and the Settings links.
TestCase {
    name: "quickui_links"

    function test_source_nodes() {
        var mic = { name: "mic", isSink: false, isStream: false, audio: {} };
        var nodes = [
            { name: "speakers", isSink: true, isStream: false, audio: {} },
            mic,
            { name: "a recorder", isSink: false, isStream: true, audio: {} },
            { name: "a camera", isSink: false, isStream: false, audio: null },
            null
        ];
        compare(U.sourceNodes(nodes), [mic]);
        compare(U.sourceNodes(null), []);
        compare(U.sourceNodes([]), []);
    }

    function test_laptop_battery() {
        var bat = { isLaptopBattery: true, isPresent: true };
        var mouse = { isLaptopBattery: false, isPresent: true };
        compare(U.laptopBattery(bat, [mouse]), bat);
        // A display device with no power supply: the first real battery stands in.
        compare(U.laptopBattery({ isLaptopBattery: false, isPresent: false }, [mouse, bat]), bat);
        compare(U.laptopBattery(null, [mouse]), null);
        compare(U.laptopBattery(null, null), null);
        compare(U.laptopBattery(undefined, [{ isLaptopBattery: true, isPresent: false }]), null);
    }

    // Only a page from the fixed list reaches the argv; anything else opens plain Settings.
    function test_settings_argv() {
        compare(U.settingsArgv("sound"), ["uqctl", "settings", "sound"]);
        compare(U.settingsArgv("bluetooth"), ["uqctl", "settings", "bluetooth"]);
        compare(U.settingsArgv(""), ["uqctl", "settings"]);
        compare(U.settingsArgv(undefined), ["uqctl", "settings"]);
        compare(U.settingsArgv("--help"), ["uqctl", "settings"]);
        compare(U.settingsArgv("sound; reboot"), ["uqctl", "settings"]);
        for (var i = 0; i < U.SETTINGS_PAGES.length; i++)
            compare(U.settingsArgv(U.SETTINGS_PAGES[i]).length, 3);
    }

    function test_tab_settings() {
        compare(U.tabSettings("sound"), { label: "Sound settings…", page: "sound" });
        compare(U.tabSettings("network"), { label: "Network settings…", page: "network" });
        compare(U.tabSettings("display"), { label: "Display settings…", page: "displays" });
        compare(U.tabSettings("system"), { label: "Power settings…", page: "power" });
        compare(U.tabSettings("apps"), { label: "Settings…", page: "" });
        compare(U.tabSettings(undefined), { label: "Settings…", page: "" });
        // Every tab's page is one Settings really has.
        ["sound", "network", "display", "system"].forEach(function (t) {
            verify(U.SETTINGS_PAGES.indexOf(U.tabSettings(t).page) >= 0);
        });
    }
}
