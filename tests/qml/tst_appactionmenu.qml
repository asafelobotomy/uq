import QtQuick
import QtTest
import "../../shell/core"
import "../../shell/launcher"

// The right-click menu of an app (AppActionMenu): Open, the app's own actions, other apps'
// actions, favourites and Uninstall… (once the bridge says the app can go). Choosing asks the
// bridge and closes. Row logic is in tst_appcontext.qml.
TestCase {
    id: tc
    name: "appactionmenu"
    when: windowShown
    visible: true
    width: 400
    height: 400

    // Stands in for the bridge: `call`, answered on the next turn.
    QtObject {
        id: fake
        property var calls: []
        function call(name, args) {
            var c = calls.slice();
            c.push({ call: name, args: args });
            calls = c;
            var h = Bridge.makeCall();
            Qt.callLater(function () { h._resolve(null); });
            return h;
        }
    }
    // Stands in for Widgets: other apps' actions for the row, and running one.
    QtObject {
        id: fakeRegistry
        property var ran: []
        function actionsFor(id) {
            return id.indexOf("appofholding-") === 0 ? [{ id: "upd", name: "Check for update" }] : [];
        }
        function runAction(action, id) {
            ran = ran.concat([{ action: action.id, id: id }]);
            return true;
        }
    }
    Component {
        id: menuComp
        Item {
            width: 300
            height: 300
            property alias menu: m
            AppActionMenu {
                id: m
                registry: fakeRegistry
                bridge: fake
                actionsOf: function (id) { return [{ id: "new", name: "New Canvas" }]; }
            }
        }
    }
    Component {
        id: spyComp
        SignalSpy {}
    }

    function init() {
        fake.calls = [];
        fakeRegistry.ran = [];
        Bridge.locked = false;
    }

    function test_menu_rows_and_choices() {
        var holder = createTemporaryObject(menuComp, tc);
        var m = holder.menu;
        var done = createTemporaryObject(spyComp, tc, { target: m, signalName: "done" });
        var opened = createTemporaryObject(spyComp, tc, { target: m, signalName: "openRequested" });
        verify(!m.openAt(holder, 10, 10, { id: "" }), "no app: no menu");
        verify(!m.open);
        verify(m.openAt(holder, 290, 290, { id: "appofholding-krita", name: "Krita" }));
        verify(m.open);
        compare(fake.calls[0], { call: "AppOwner", args: ["appofholding-krita"] });
        var kinds = m.rows.map(function (r) { return r.kind; });
        compare(kinds.slice(0, 3), ["open", "desktop", "integration"]);
        compare(m.rows[1].text, "New Canvas");
        wait(20);
        // The owner's answer adds Uninstall….
        m.owner = { kind: "package", name: "krita", removable: true };
        compare(m.rows[m.rows.length - 1].kind, "uninstall");
        // Other apps' actions run through the registry and close the launcher.
        m.choose(m.rows[2]);
        verify(!m.open);
        compare(done.count, 1);
        compare(fakeRegistry.ran, [{ action: "upd", id: "appofholding-krita" }]);
        // Open hands the app back to the parent, which launches it.
        verify(m.openAt(holder, 20, 20, { id: "appofholding-krita", name: "Krita" }));
        m.choose(m.rows[0]);
        compare(opened.count, 1);
        compare(opened.signalArguments[0][0].id, "appofholding-krita");
        // A desktop action is a Launch with the action's id.
        verify(m.openAt(holder, 20, 20, { id: "appofholding-krita", name: "Krita" }));
        m.choose(m.rows[1]);
        compare(fake.calls[fake.calls.length - 1],
                { call: "Launch", args: [{ desktop_id: "appofholding-krita", desktop_action: "new" }] });
    }

    function test_a_flatpak_asks_first() {
        var holder = createTemporaryObject(menuComp, tc);
        var m = holder.menu;
        verify(m.openAt(holder, 20, 20, { id: "org.x.Paint", name: "Paint" }));
        wait(20);
        m.owner = { kind: "flatpak", name: "org.x.Paint", removable: true };
        var n = fake.calls.length;
        m.choose(m.rows[m.rows.length - 1]);
        verify(m.open && m.confirming, "the first choice only asks");
        compare(fake.calls.length, n);
        m.activate(1);
        verify(!m.open, "Cancel closes");
        compare(fake.calls.length, n);
        verify(m.openAt(holder, 20, 20, { id: "org.x.Paint", name: "Paint" }));
        wait(20);
        m.owner = { kind: "flatpak", name: "org.x.Paint", removable: true };
        m.choose(m.rows[m.rows.length - 1]);
        m.activate(0);
        verify(!m.open);
        compare(fake.calls[fake.calls.length - 1], { call: "Uninstall", args: ["org.x.Paint"] });
    }

    function test_locked_opens_nothing() {
        var holder = createTemporaryObject(menuComp, tc);
        Bridge.locked = true;
        verify(!holder.menu.openAt(holder, 20, 20, { id: "appofholding-krita" }));
        Bridge.locked = false;
    }
}
