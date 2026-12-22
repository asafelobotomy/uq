// Loads a plugin's page file, only when this item is created (the page is first shown). A QML
// error in the plugin shows an ErrorCard instead of taking the app down. Free of the `App` singleton:
// everything comes in as properties. The page's root item gets `ctx` (PluginContext: theme,
// command, dbus) and, as in Phase 3, `theme` and `highlight`, each if it declares them.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "components"

Item {
    id: page

    /// The plugin's page file (absolute file URL).
    property url source
    /// The design tokens handed to the plugin page (a `theme` property on its root item, if it
    /// declares one).
    property var theme: ({})
    /// The row to flash, for pages that have `SettingRow`s.
    property string highlight
    /// The page's id (page.toml), which its commands and D-Bus requests are checked against.
    property string pageId
    /// The PluginHost singleton; null (as in tests) makes every request fail with an error.
    property var host: null
    readonly property alias context: context
    readonly property bool failed: loader.status === Loader.Error
    readonly property string errorText: failed ? describe() : ""
    /// Whether Settings keeps the page alive, hidden, after another page is shown (PageCache).
    /// Not a page that failed, so the next visit tries it again, nor one whose root item says
    /// `keepAlive: false`.
    readonly property bool keepAlive: !failed && !(loader.item && loader.item.keepAlive === false)
    /// The page is still waiting for answers from its app (PageCache shows it once it has them).
    readonly property bool loading: loader.status === Loader.Loading || context.inFlight > 0
    /// Made in the background (PageWarmer): the page file is compiled across frames too.
    property bool background: false

    /// Which of the page's settings aren't at their default, by setting id: what its root item
    /// declares as `changedSettings`. SettingRow stops looking here, so an app's row never takes
    /// a mark from a setting of uQ's with the same id.
    readonly property var changedSettings: (loader.item && loader.item.changedSettings) || ({})
    function resetSetting(id) {
        if (loader.item && typeof loader.item.resetSetting === "function")
            loader.item.resetSetting(id);
    }

    /// Settings shows the page again (from the kept pages, or the window came back to the
    /// front): the page's own `refresh()`, if its root item has one, reads again.
    function refresh() {
        context.catchUp();
        if (loader.item && typeof loader.item.refresh === "function")
            loader.item.refresh();
    }

    function describe() {
        const component = loader.sourceComponent;
        const text = component ? component.errorString() : "";
        return text !== "" ? text : "The page's QML file couldn't be loaded: " + source;
    }

    Component.onCompleted: loader.setSource(source)

    Loader {
        id: loader
        anchors.fill: parent
        asynchronous: page.background
        visible: status === Loader.Ready
        onLoaded: {
            // Bound, so a theme change while the page is open reaches it.
            if (item && "theme" in item)
                item.theme = Qt.binding(() => page.theme);
            if (item && "highlight" in item)
                item.highlight = Qt.binding(() => page.highlight);
            if (item && "ctx" in item)
                item.ctx = Qt.binding(() => context.ctx);
        }
    }

    PluginContext {
        id: context
        host: page.host
        pageId: page.pageId
        theme: page.theme
        active: page.visible
        onConfirmNeeded: (request, text, plan) => confirmDialog.ask(request, text, plan)
    }

    CommandConfirmDialog {
        id: confirmDialog
        objectName: "commandConfirm"
        onAnswered: (request, confirmed) => context.answer(request, confirmed)
    }

    ErrorCard {
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: Kirigami.Units.largeSpacing
        visible: page.failed
        title: "This page couldn't load"
        detail: page.errorText
    }
}
