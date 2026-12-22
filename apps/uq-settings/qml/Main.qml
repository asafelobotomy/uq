// The Settings window: the category sidebar on the left, the current page on the right.
import QtCore as QtCore
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.uq.settings
import "components"

Kirigami.ApplicationWindow {
    id: root

    readonly property var pages: JSON.parse(App.pagesJson || "[]")
    /// The settings history (HistoryModel): entries, restore points, the last confirmation and a
    /// pending conflict.
    readonly property var history: {
        try {
            return JSON.parse(HistoryModel.stateJson);
        } catch (e) {
            return {};
        }
    }
    /// Settings that aren't at their default (ChangesModel): `{highlight, changed, pages}`.
    readonly property var changes: {
        try {
            return JSON.parse(ChangesModel.stateJson);
        } catch (e) {
            return {};
        }
    }
    readonly property bool markChanges: root.changes.highlight === true
    /// The pages with one, for the sidebar's dots: uQ's own, and each page made so far that keeps
    /// its own map (an app's; Power and Login screen, whose settings aren't uQ's).
    readonly property var changedPages: !root.markChanges ? [] : (root.changes.pages || []).concat(stack.entries.filter(e => Object.keys(e.item.changedSettings || {}).length > 0).map(e => e.key))
    /// The last confirmation and conflict shown, so each is shown once.
    property int noticeSeen: 0
    property int conflictSeen: 0
    /// A text field has the focus: Ctrl+Z and Ctrl+Shift+Z are its own undo and redo then.
    readonly property bool editingText: activeFocusItem !== null && activeFocusItem.cursorPosition !== undefined

    /// Whether the window was maximized (saved in `windowState`).
    property bool maximized: false
    /// The saved state has been applied; before that, the window's first show must not overwrite it.
    property bool stateRestored: false
    /// The window opened on Welcome (`--welcome`, the first login): Finish closes it.
    property bool welcomeAtStart: false
    /// Built-in pages that failed to load this run (see showCurrent).
    property var failedPages: []
    /// How often each page was opened (kept in `windowState`): PageWarmer makes those first.
    property var visits: {
        try {
            return JSON.parse(windowState.visits || "{}");
        } catch (e) {
            return {};
        }
    }
    /// `--bench-pages` (BenchWalker) and `--no-prewarm`: hidden flags for measuring page opening.
    readonly property bool benchRun: App.bench
    readonly property bool prewarm: App.screenshotDir === "" && !App.plainPages

    /// Welcome's Finish: close the window it opened, or go back to the pages.
    function finishWelcome() {
        if (root.welcomeAtStart)
            root.close();
        else
            App.closeWelcome();
    }

    /// Start on the page the window showed last time, unless `ShowPage` (or `--page`) named one.
    /// Returns true when it switched page (which shows it).
    function restorePage() {
        if (App.pageRequested || App.screenshotDir !== "")
            return false;
        const last = windowState.lastPage;
        if (!last || last === App.page || !root.pages.some(p => p.id === last))
            return false;
        App.showPage(last, "");
        return true;
    }

    /// The saved size (when the window was windowed), then maximized if it was. Not for
    /// `--screenshots`, which must not depend on the user's saved state.
    function restoreWindow() {
        if (App.screenshotDir !== "")
            return;
        if (windowState.width > 0 && windowState.height > 0) {
            root.width = Math.max(windowState.width, root.minimumWidth);
            root.height = Math.max(windowState.height, root.minimumHeight);
        }
        // Maximizing resizes the window: saving starts once it is maximized (see
        // onVisibilityChanged), so the screen's size is never taken for the normal size.
        if (root.maximized)
            root.showMaximized();
        else
            root.stateRestored = true;
    }

    /// The properties a plugin page is made with.
    function pluginProps(page, extra) {
        return Object.assign({ source: page.qml, pageId: page.id, host: PluginHost, theme: Qt.binding(() => JSON.parse(App.themeJson || "{}")), highlight: Qt.binding(() => App.highlight) }, extra || {});
    }

    /// Start making `page` in the background (PageWarmer): an incubator, or null when its file
    /// doesn't compile (it is then made, and its error shown, when it is opened).
    function makeIncubator(page, parent, props) {
        const comp = Qt.createComponent(Qt.resolvedUrl(page.plugin ? "PluginPage.qml" : page.qml));
        if (comp.status !== Component.Ready)
            return null;
        // Told its id: `App.page` is still the page on show, whose tab it would remember.
        const all = page.plugin ? root.pluginProps(page, Object.assign({ background: true }, props)) : Object.assign({ pageId: page.id }, props);
        return comp.incubateObject(parent, all, Qt.Asynchronous);
    }

    function showCurrent() {
        const page = root.pages.find(p => p.id === App.page);
        if (!page)
            return;
        // Being made in the background right now: finish that one instead of making a second.
        warmer.claim(page.id);
        root.visits[page.id] = (root.visits[page.id] || 0) + 1;
        // A plugin page is loaded by PluginPage, which turns a QML error into a card.
        if (page.plugin) {
            stack.show(page.id, page.qml, parent => {
                const comp = Qt.createComponent(Qt.resolvedUrl("PluginPage.qml"));
                return comp.createObject(parent, root.pluginProps(page));
            });
            return;
        }
        // Compiled first: a page that doesn't (a QML error, or a type the installed Kirigami
        // lacks) shows a card in its place instead of half a page.
        stack.show(page.id, page.qml, parent => {
            const comp = Qt.createComponent(Qt.resolvedUrl(page.qml));
            if (comp.status === Component.Ready)
                return comp.createObject(parent, { pageId: page.id });
            return root.pageFailed(page, comp.errorString(), parent);
        });
    }

    /// A built-in page that didn't load: say so in its place. `--screenshots` exits non-zero.
    function pageFailed(page, error, parent) {
        console.warn("uq-settings[SETTINGS-001] the " + page.id + " page didn't load: " + error);
        root.failedPages.push(page.id);
        // Not kept: the next visit tries the page again.
        return failedPage.createObject(parent, { pageName: page.name || page.id, error: error, keepAlive: false });
    }

    Component {
        id: failedPage
        Item {
            property string pageName
            property string error
            property bool keepAlive: false
            ErrorCard {
                objectName: "pageFailed"
                anchors.centerIn: parent
                width: Math.min(parent.width - Kirigami.Units.largeSpacing * 4, Kirigami.Units.gridUnit * 30)
                title: "The " + pageName + " page couldn't be shown"
                detail: "The other pages work. What went wrong: " + error.trim()
            }
        }
    }

    // A plugin page that went away (its app was uninstalled) or whose file changed is closed, so
    // it isn't shown from the kept pages; the page on show is then shown again from the list.
    onPagesChanged: {
        if (stack.retain((key, tag) => root.pages.some(p => p.id === key && p.qml === tag)))
            root.showCurrent();
        // New pages (an app installed meanwhile) are warmed too.
        if (warmer.started)
            warmer.begin(1500);
    }

    // Coming back to the window re-reads the page: user.lua or the live session may have changed
    // meanwhile, and the rows' sources should say so. Pages that read from uqd have `refresh()`.
    onActiveChanged: {
        if (root.active && App.screenshotDir === "")
            App.recheckPages();
        const page = stack.currentItem;
        if (root.active && page && typeof page.refresh === "function")
            page.refresh();
    }

    // The window's size, whether it was maximized and the page it was on, kept between runs.
    // GenericStateLocation needs Qt 6.7 or newer, which the Arch Linux target ships.
    QtCore.Settings {
        id: windowState
        location: QtCore.StandardPaths.writableLocation(QtCore.StandardPaths.GenericStateLocation) + "/uq/settings-app.conf"
        // The normal (windowed) size only: a maximized window would save the screen's size.
        property int width: 0
        property int height: 0
        property alias maximized: root.maximized
        property string lastPage
        /// `{pageId: times opened}`, as JSON.
        property string visits
    }

    onWidthChanged: {
        if (root.stateRestored && root.visibility === Window.Windowed)
            windowState.width = root.width;
    }
    onHeightChanged: {
        if (root.stateRestored && root.visibility === Window.Windowed)
            windowState.height = root.height;
    }
    onVisibilityChanged: {
        if (!root.stateRestored && root.maximized && root.visibility === Window.Maximized && App.screenshotDir === "")
            root.stateRestored = true;
        if (root.stateRestored && (root.visibility === Window.Maximized || root.visibility === Window.Windowed))
            root.maximized = root.visibility === Window.Maximized;
    }

    title: App.welcome ? "Welcome to uQ" : "uQ Settings"
    visible: true
    // --screenshots draws at the target size, 1920x1080, so the pages are judged as they will be;
    // `--shot-size WxH` picks another (to check them small).
    readonly property var shotSize: {
        const m = /^(\d+)x(\d+)$/.exec(App.screenshotSize);
        return m ? { w: Number(m[1]), h: Number(m[2]) } : { w: 1920, h: 1080 };
    }
    width: App.screenshotDir !== "" ? shotSize.w : Kirigami.Units.gridUnit * 50
    height: App.screenshotDir !== "" ? shotSize.h : Kirigami.Units.gridUnit * 34
    minimumWidth: Kirigami.Units.gridUnit * 30
    minimumHeight: Kirigami.Units.gridUnit * 20

    header: QQC2.ToolBar {
        visible: !App.welcome
        RowLayout {
            anchors.fill: parent
            SessionChanges {
                id: sessionChanges
                entries: root.history.entries || []
                sessionStart: root.history.session_start || 0
                profileNames: root.history.profiles || ({})
                enabled: App.uqdUp
                onUndoRequested: id => HistoryModel.undo(id, false)
            }
            Item {
                Layout.fillWidth: true
            }
            QQC2.ToolButton {
                objectName: "highlightChanged"
                text: "Highlight changed settings"
                icon.name: "draw-highlight"
                display: QQC2.AbstractButton.IconOnly
                checkable: true
                checked: root.markChanges
                enabled: App.uqdUp && !ChangesModel.busy
                Accessible.name: text
                QQC2.ToolTip.visible: hovered || activeFocus
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                QQC2.ToolTip.text: "Highlight changed settings: mark everything that isn't at its default, here and in uQ's apps"
                onToggled: {
                    ChangesModel.setHighlight(checked);
                    checked = Qt.binding(() => root.markChanges);
                }
            }
            Search {
                id: search
                searchFunction: query => App.search(query)
                onActivated: (pageId, settingId) => App.showPage(pageId, settingId)
                Layout.preferredWidth: Kirigami.Units.gridUnit * 18
            }
        }
    }

    // Undo and redo this app's own changes of this session (see pages::history). Not while a
    // history request is in flight: each press is its own task, so a quick undo then redo could
    // otherwise reach uqd in the other order.
    Shortcut {
        sequences: [StandardKey.Undo]
        enabled: !root.editingText && !HistoryModel.busy
        onActivated: HistoryModel.undoLast()
    }
    Shortcut {
        sequences: [StandardKey.Redo, "Ctrl+Shift+Z"]
        enabled: !root.editingText && !HistoryModel.busy
        onActivated: HistoryModel.redoLast()
        // StandardKey.Redo is often Ctrl+Shift+Z itself; the same key twice in one Shortcut is
        // reported as ambiguous instead of activated.
        onActivatedAmbiguously: HistoryModel.redoLast()
    }

    // uqd refused an undo (or a redo, which undoes an undo) because the setting changed again
    // since: ask before forcing it. uqd's message says what changed; the title and the button
    // ask the question.
    Kirigami.PromptDialog {
        id: conflictDialog

        property string entryId
        property bool redo: false

        title: conflictDialog.redo ? "Redo this change?" : "Undo this change?"
        standardButtons: Kirigami.Dialog.Cancel
        customFooterActions: [
            Kirigami.Action {
                text: conflictDialog.redo ? "Redo anyway" : "Undo anyway"
                icon.name: "edit-undo"
                onTriggered: {
                    HistoryModel.undo(conflictDialog.entryId, true);
                    conflictDialog.close();
                }
            }
        ]

        // uqd's message, as plain text (in place of the subtitle).
        UqLabel {
            id: conflictMessage
            objectName: "conflictMessage"
            wrapMode: Text.Wrap
        }
    }

    // Each history action's confirmation, and its error when one was refused.
    footer: ColumnLayout {
        spacing: 0

        Kirigami.InlineMessage {
            id: toast
            objectName: "historyToast"
            type: Kirigami.MessageType.Positive
            showCloseButton: true
            Layout.fillWidth: true
        }
        ErrorCard {
            objectName: "changesError"
            visible: ChangesModel.error !== ""
            title: "That setting wasn't put back"
            detail: ChangesModel.error
            Layout.fillWidth: true
        }
        ErrorCard {
            objectName: "historyError"
            visible: HistoryModel.error !== ""
            title: "That wasn't done"
            detail: HistoryModel.error
            Layout.fillWidth: true
        }
    }
    Timer {
        id: toastTimer
        // Long enough to read a longer notice, such as how to go back after a restore.
        interval: toast.text.length > 40 ? 12000 : 4000
        onTriggered: toast.visible = false
    }
    Connections {
        target: HistoryModel
        function onStateJsonChanged() {
            let h = {};
            try {
                h = JSON.parse(HistoryModel.stateJson);
            } catch (e) {
                return;
            }
            const notice = h.notice;
            if (notice && notice.seq > root.noticeSeen) {
                root.noticeSeen = notice.seq;
                // A fixed phrase from pages::history, not uqd's text.
                toast.text = notice.text;
                toast.visible = true;
                toastTimer.restart();
            }
            const conflict = h.conflict;
            if (conflict && conflict.seq > root.conflictSeen) {
                root.conflictSeen = conflict.seq;
                conflictDialog.entryId = conflict.id;
                conflictDialog.redo = conflict.redo === true;
                conflictMessage.text = conflict.message;
                conflictDialog.open();
            }
        }
    }

    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.None
    pageStack.initialPage: Kirigami.Page {
        padding: 0
        globalToolBarStyle: Kirigami.ApplicationHeaderStyle.None

        // Welcome (Phase 5 spec §5.1) in place of the sidebar and pages while it is on show.
        Loader {
            id: welcomeLoader
            objectName: "welcome"
            anchors.fill: parent
            active: App.welcome
            visible: active
            source: "welcome/WelcomeFlow.qml"
            onLoaded: item.finished.connect(root.finishWelcome)
        }

        RowLayout {
            anchors.fill: parent
            spacing: 0
            visible: !App.welcome

            Sidebar {
                id: sidebar
                Layout.fillHeight: true
                // Icons only in a narrow window, so the page keeps the room.
                compact: root.width < Kirigami.Units.gridUnit * 44
                Layout.preferredWidth: sidebar.wantedWidth
                pages: root.pages
                current: App.page
                changedPages: root.changedPages
                focus: true
                onChosen: pageId => App.showPage(pageId, "")
                onLeaning: pageId => warmer.prefetch(pageId)
            }
            Kirigami.Separator {
                Layout.fillHeight: true
            }
            // The page on show, and the pages shown recently kept alive behind it (PageCache):
            // going back to one shows what it last read at once while it reads again.
            PageCache {
                id: stack
                /// What the pages' rows read (SettingRow): which settings aren't at their
                /// default, whether to mark them, and how to put one back.
                readonly property var changedSettings: root.changes.changed || ({})
                readonly property bool markChanges: root.markChanges
                function resetSetting(id) {
                    ChangesModel.reset(id);
                }
                Layout.fillWidth: true
                Layout.fillHeight: true
                activeFocusOnTab: true
                Accessible.role: Accessible.Pane
                Accessible.name: "Page"
                // Every page stays once made (they are few, and each is a few MB at most);
                // `--screenshots` shows each page once, as it loads from scratch.
                // `--no-prewarm` measures the old way: 8 kept, no warming, no hold.
                keep: App.screenshotDir !== "" ? 1 : root.prewarm ? 64 : 8
                holdMs: root.prewarm ? 400 : 0
                // A page warmed a moment ago has just read; no need to read it again.
                freshMs: root.prewarm ? 4000 : 0
                Component.onCompleted: {
                    // A page named on the command line or by ShowPage has set
                    // `App.pageRequested` by now, and wins over the remembered one.
                    root.restoreWindow();
                    root.welcomeAtStart = App.welcome;
                    if (!root.restorePage())
                        root.showCurrent();
                    // After the first page has drawn and read, not in its way.
                    warmer.begin(800);
                }
            }
        }
    }

    Connections {
        target: App
        // Another page was asked for while Welcome was up: opened again later, its Finish goes
        // back to the pages instead of closing the window.
        function onWelcomeChanged() {
            if (!App.welcome)
                root.welcomeAtStart = false;
        }
        function onPageChanged() {
            sessionChanges.close(); // a page asked for from the bar isn't left under the sheet
            root.showCurrent();
            if (App.screenshotDir === "" && !root.benchRun) {
                windowState.lastPage = App.page;
                windowState.visits = JSON.stringify(root.visits);
            }
        }
        function onUqdUpChanged() {
            if (App.uqdUp) {
                HistoryModel.refresh();
                ChangesModel.refresh();
            }
        }
        function onRaiseRequested() {
            // show() on a window that is already up re-applies its window state, which on
            // Hyprland toggled maximized on every ShowPage (`uqctl settings <page>`, the shell's
            // links into Settings): only show a window that is hidden.
            if (!root.visible)
                root.show();
            root.raise();
            root.requestActivate();
        }
    }

    // The pages not opened yet are made in the background once the window has settled, the
    // ones opened most often first; the sidebar's pointer and keyboard bring a page forward.
    PageWarmer {
        id: warmer
        cache: stack
        pages: root.pages
        enabled: root.prewarm
        order: Object.keys(root.visits).sort((a, b) => root.visits[b] - root.visits[a])
        make: root.makeIncubator
    }
    // `--bench-pages`: see BenchWalker.
    BenchWalker {
        pages: root.pages
        stack: stack
        main: root
        warmer: warmer
        running: root.benchRun
    }

    // `--screenshots <dir>` (and `--shot-tabs`): see ShotWalker.
    ShotWalker {
        pages: root.pages
        stack: stack
        main: root
        dir: App.screenshotDir
        allTabs: App.screenshotTabs
        running: App.screenshotDir !== ""
    }
}
