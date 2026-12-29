import QtQuick
import QtTest
import "../../apps/uq-settings/qml/pages"

// The Bluetooth and Printers pages draw one card per device from a delegate, and hand it the page,
// its model and its dialogs. A card that doesn't get them shows no state and its buttons do nothing.
Item {
    width: 1000
    height: 800

    Component { id: bluetooth; BluetoothPage { width: 1000; height: 800 } }
    Component { id: printers; PrintersPage { width: 1000; height: 800 } }

    TestCase {
        name: "deviceCards"
        when: windowShown

        // Every object under `item` (its data, so dialogs' and layouts' too), each once.
        function all(item, seen) {
            if (!item || seen.indexOf(item) >= 0)
                return seen;
            seen.push(item);
            for (const k of ["children", "data", "resources"])
                for (let i = 0; item[k] && i < item[k].length; i++)
                    all(item[k][i], seen);
            return seen;
        }
        // The button with that text on the page's card for device number `card`.
        function button(page, text, card) {
            return all(page, []).filter(o => o.text === text && typeof o.clicked === "function")[card || 0];
        }
        function model(page) {
            return all(page, []).find(o => o.calls !== undefined && o.stateJson !== undefined);
        }

        function test_bluetooth_buttons_reach_the_device() {
            const page = createTemporaryObject(bluetooth, this);
            verify(page);
            tryVerify(() => button(page, "Connect"));
            verify(button(page, "Connect").enabled);
            button(page, "Connect").clicked();
            compare(model(page).calls, [["connect", "/dev/1"]]);
            button(page, "Pair", 1).clicked();
            compare(model(page).calls[1], ["pair", "/dev/2"]);
        }

        function test_printer_buttons_reach_the_printer() {
            const page = createTemporaryObject(printers, this);
            verify(page);
            tryVerify(() => button(page, "Print a test page"));
            verify(button(page, "Pause").enabled);
            button(page, "Pause").clicked();
            button(page, "Print a test page").clicked();
            compare(model(page).calls, [["pause", "office"], ["test", "office"]]);
        }
    }
}
