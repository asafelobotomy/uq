pragma ComponentBehavior: Bound
import QtQuick
import Qt.labs.folderlistmodel
import Quickshell
import Quickshell.Services.UPower
import Quickshell.Wayland
import "../core"
import "../input"
import "../notif"
import "../logic/wallpaper.js" as W
import "../logic/wallpaper-rules.js" as R

// One wallpaper layer per screen (spec §2.3): a background-layer window with a colour, and one
// image or a folder slideshow from Settings.values.wallpaper (this output's entry, else "*").
// It reserves no space and never takes the keyboard. It is the empty desktop, the one place a
// pointer reaches only where no window or other layer is, so a right click on it opens the
// desktop menu there (DesktopMenu, the "desktopmenu" surface); other buttons do nothing. An image
// that fails to load stays transparent, so the colour shows; a slide that fails is skipped at once.
// Rules (logic/wallpaper-rules.js) swap the picture or folder for a time of day, dates, weekdays,
// the theme's light or dark, battery power or Do not disturb; a slideshow can shuffle and move on
// at login, after waking and when the screen locks as well as on its timer.
PanelWindow {
    id: win

    required property var modelData

    // The formats Qt is expected to read. QML can't list the installed image plugins, so a slide
    // of a format without one (jxl, avif) errors and is skipped.
    readonly property var readableFormats: ["jpg", "jpeg", "png", "webp", "jxl", "avif"]
    // ui.reduce_motion (Settings.reduceMotion): no crossfade.
    property bool reduceMotion: Settings.reduceMotion
    readonly property int fadeMs: 300

    readonly property var entry: W.entryFor(Settings.values.wallpaper, modelData.name)
    // The clock rules look at: set again on each minute while a rule needs it, and after waking.
    property date clock: new Date()
    readonly property var active: R.activeTarget(entry, { now: clock, dark: Theme.variant !== "light",
        battery: UPower.onBattery, dnd: NotifBackend.dnd })
    readonly property string folder: W.themed(active.folder, Theme.themeId, Theme.variant)
    readonly property string imagePath: W.themed(active.image, Theme.themeId, Theme.variant)
    readonly property bool shuffle: !!(entry && entry.shuffle === true)
    readonly property int intervalS: entry && entry.interval === 0 ? 0 : W.intervalMs(entry) / 1000
    readonly property int fit: W.fillMode(entry ? entry.fit : undefined)
    readonly property bool slideshow: folder !== ""
    // One picture across screens (the "*" entry with fit "span"): the box it covers relative to
    // this screen, or null when this screen draws its own.
    readonly property var spanBox: W.spanGeometry(Quickshell.screens, modelData.name,
        W.spanNames(Settings.values.wallpaper, Quickshell.screens))
    readonly property bool spanning: spanBox !== null && entry !== null && entry.fit === "span"
    // Spanning slideshows follow the clock, so every screen shows the same slide.
    readonly property bool clocked: slideshow && spanning

    property var slideList: []
    // The order slides show in (indices into slideList): by name, or shuffled.
    property var slideOrder: []
    // A position in slideOrder.
    property int slideIndex: 0
    // Events (wake, lock, login) that moved a clocked slideshow on: added to the clock's slide.
    property int eventSteps: 0
    // Slides that failed to load, by file name.
    property var badNames: ({})
    // The same as positions in slideOrder, for W.nextReadable.
    readonly property var errored: {
        var e = {};
        for (var i = 0; i < slideOrder.length; i++)
            if (badNames[slideList[slideOrder[i]]])
                e[i] = true;
        return e;
    }
    // Every slide failed: show the colour.
    readonly property bool exhausted: slideList.length > 0 && W.nextReadable(0, slideList.length, errored) < 0

    readonly property string target: {
        if (slideshow)
            return !exhausted && slideIndex >= 0 && slideIndex < slideOrder.length
                ? W.fileUrl(folder + "/" + slideList[slideOrder[slideIndex]]) : "";
        return imagePath !== "" ? W.fileUrl(imagePath) : "";
    }

    screen: modelData
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Background
    WlrLayershell.namespace: "uq-wallpaper"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; bottom: true; left: true; right: true }

    // Re-read the folder. The current slide stays current when the list only grows or shrinks
    // elsewhere; the position resets only when it is gone.
    function rebuildSlides() {
        var names = [];
        for (var i = 0; i < folderModel.count; i++)
            names.push(folderModel.get(i, "fileName"));
        var list = W.slides(names, readableFormats);
        if (JSON.stringify(list) === JSON.stringify(slideList))
            return;
        var first = slideList.length === 0;
        var cur = slideList[slideOrder[slideIndex]];
        slideList = list;
        // Spanning screens shuffle alike: the seed is the folder's slide count and the day.
        slideOrder = R.order(list.length, shuffle, clocked ? list.length * 7919 + Math.floor(Date.now() / 86400000) : null);
        var at = slideOrder.indexOf(list.indexOf(cur));
        slideIndex = at >= 0 ? at : 0;
        // "Each login": a fresh start somewhere other than the first slide.
        if (first && list.length > 1 && R.changesOn(entry, "login")) {
            if (clocked)
                eventSteps = Math.floor(Math.random() * list.length);
            else if (!shuffle)
                slideIndex = Math.floor(Math.random() * list.length);
        }
        syncSlide();
    }

    // Clocked slideshows: take the slide the clock says (the same on every spanning screen).
    function syncSlide() {
        if (!clocked)
            return;
        var n = slideOrder.length;
        var j = intervalS > 0 ? W.clockIndex(Date.now(), intervalS, n, errored) : 0;
        if (j >= 0 && n > 0)
            j = (j + eventSteps) % n;
        if (j >= 0 && errored[j])
            j = W.nextReadable(j, n, errored);
        if (j >= 0)
            slideIndex = j;
    }

    onClockedChanged: syncSlide()
    onShuffleChanged: {
        slideList = [];
        slideOrder = [];
        rebuildSlides();
    }

    function advance() {
        var n = slideOrder.length;
        var j = W.nextReadable(slideIndex, n, errored);
        // Round the whole shuffled list again: a new order, not starting on the slide just shown.
        if (j >= 0 && j <= slideIndex && shuffle && n > 2) {
            var cur = slideOrder[slideIndex];
            var next = R.order(n, true, null);
            if (next[0] === cur)
                next.push(next.shift());
            slideOrder = next;
            j = W.nextReadable(-1, n, errored);
        }
        if (j >= 0)
            slideIndex = j;
    }

    // A change_on event: the next slide (in step on every spanning screen).
    function eventStep(event) {
        if (R.changesOn(entry, event))
            step();
    }
    function step() {
        if (!slideshow || slideOrder.length < 2)
            return;
        if (clocked) {
            eventSteps++;
            syncSlide();
        } else {
            advance();
        }
    }

    // The slide on screen failed to load: mark it and move on at once.
    function slideFailed() {
        if (!slideshow)
            return;
        var b = Object.assign({}, badNames);
        b[slideList[slideIndex]] = true;
        badNames = b;
        if (clocked)
            syncSlide();
        else
            advance();
    }

    FolderListModel {
        id: folderModel

        folder: win.slideshow ? W.fileUrl(win.folder) : ""
        showDirs: false
        nameFilters: win.readableFormats.map(function (f) { return "*." + f; })
        onStatusChanged: if (status === FolderListModel.Ready) win.rebuildSlides()
        onCountChanged: if (status === FolderListModel.Ready) win.rebuildSlides()
    }

    onFolderChanged: {
        slideList = [];
        slideOrder = [];
        badNames = ({});
        slideIndex = 0;
    }

    Timer {
        interval: Math.max(10, win.intervalS) * 1000
        repeat: true
        running: win.slideshow && !win.clocked && win.slideList.length > 1 && win.intervalS > 0
        onTriggered: win.advance()
    }

    // Rules with a time, dates or days: look again on every whole minute.
    Timer {
        id: minuteTimer
        interval: R.msToMinute(Date.now())
        repeat: false
        running: R.needsClock(win.entry)
        onTriggered: {
            win.clock = new Date();
            interval = R.msToMinute(Date.now());
            restart();
        }
    }

    // The same slideshow on every spanning screen: wake on each interval boundary of the clock
    // (so on the minute for whole-minute intervals) and take the slide it names. `tick` makes
    // the interval be worked out again after every wake.
    property int tick: 0
    Timer {
        interval: {
            win.tick;
            return W.msToBoundary(Date.now(), W.intervalMs(win.entry) / 1000);
        }
        repeat: true
        running: win.clocked && win.slideList.length > 1 && win.intervalS > 0
        // `interval` is worked out when `tick` changes, so start from a fresh one.
        onRunningChanged: if (running) win.tick++
        onTriggered: {
            win.syncSlide();
            win.tick++;
        }
    }
    // After resume the monotonic timer may wake up to one interval late: name the slide now and
    // re-arm on the next boundary.
    // Waking also brings the rules' clock up to date and is a change_on event; so is a lock.
    Connections {
        target: Bridge
        function onPrepareForSleep(sleeping) {
            if (sleeping)
                return;
            win.clock = new Date();
            if (win.clocked) {
                win.syncSlide();
                win.tick++;
            }
            win.eventStep("wake");
        }
        function onLockRequested() {
            win.eventStep("lock");
        }
    }

    Connections {
        target: InputBus
        function onNextWallpaper() {
            win.step();
        }
    }

    // Nothing chosen (no picture, no folder, no colour): uQ's own backdrop, in the theme's colours.
    readonly property bool useBackdrop: imagePath === "" && !slideshow
        && !(entry && typeof entry.color === "string" && entry.color !== "")

    // What this layer shows, for the edge strips that draw it again (WallpaperShown).
    readonly property var shown: ({ target: win.target, fit: win.fit, span: win.spanning ? win.spanBox : null,
        color: win.useBackdrop ? "transparent" : String(W.fallbackColor(win.entry, Theme.bg)),
        backdrop: win.useBackdrop })
    onShownChanged: WallpaperShown.set(win.modelData.name, win.shown)
    Component.onCompleted: WallpaperShown.set(win.modelData.name, win.shown)

    UqBackdrop {
        anchors.fill: parent
        visible: win.useBackdrop
    }

    Crossfade {
        anchors.fill: parent
        target: win.target
        fit: win.fit
        span: win.spanning ? win.spanBox : null
        color: win.useBackdrop ? "transparent" : W.fallbackColor(win.entry, Theme.bg)
        reduceMotion: win.reduceMotion
        fadeMs: win.fadeMs
        // A slideshow skips a bad slide without flashing the colour.
        clearOnFail: !win.slideshow
        onFailed: win.slideFailed()
    }

    // A right click on empty desktop space: the desktop menu at the pointer, on this screen.
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.RightButton
        onClicked: function (ev) {
            Surfaces.toggle("desktopmenu", win.modelData, { x: ev.x, y: ev.y });
        }
    }
}
