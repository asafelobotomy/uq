// The `ctx` a plugin page receives (Phase 4 spec §2.3; docs/settings-pages.md):
//   ctx.theme                                   the design tokens (tokens.json)
//   ctx.command.run(id, args, callback)         a [[command]] of the page; callback gets
//                                               {code, output} or {error, …}
//   ctx.dbus.call(method, args, callback[, target])
//   ctx.dbus.get(property, callback[, target])  callback gets {value} or {error}
//   ctx.command.stream(id, args, onEvent, onDone)
//                                               (uq_api 3) a [[command]] with output = "ndjson":
//                                               onEvent(event) for each line it prints, then
//                                               onDone(result) as for run, with output null
//   ctx.command.watch(id, callback)             run a [[command]] with a `watch` table now and
//                                               again after each change; returns a handle
//   ctx.command.unwatch(handle)                 stop it (closing the page stops them all)
//   ctx.openApp(desktopId[, callback])          open an app ("name.desktop") as the launcher
//                                               does; callback gets {ok: true} or {error}
// `target` is {path, interface}, needed only by a page without a [dbus] table.
// Everything goes through `host` (the PluginHost singleton); without one every request fails
// with an error. A command with `confirm` raises confirmNeeded (with its previewed plan, if it has
// a `preview`); the page shows the dialog and calls answer(). Free of Kirigami so it can be tested on its own.
import QtQuick

QtObject {
    id: context

    /// The PluginHost singleton (or a stand-in in tests); null makes every request fail.
    property var host: null
    /// The page's id, as in page.toml.
    property string pageId
    property var theme: ({})
    /// request id -> callback, for this page's requests only.
    property var callbacks: ({})
    /// request id -> onEvent, for ctx.command.stream requests.
    property var streams: ({})
    /// Whether the page is on screen. While it isn't, a change to what a watch follows is only
    /// noted; the command runs again once the page is shown (or `catchUp()` is called).
    property bool active: true
    /// watch id -> {id, callback, running, again, stale}: this page's followed commands.
    property var watches: ({})
    /// How many of this page's requests are still waiting for their answer (Settings shows a
    /// page that is still reading only once it has its answers, or after a short wait).
    property int inFlight: 0

    /// A command of this page asks to be confirmed: show `text` and call answer(request, …).
    /// `plan` is the previewed plan ({summary, changes, more, would_refuse, reason}) or null.
    signal confirmNeeded(int request, string text, var plan)

    /// One object for the page's whole life: a page starts its watches in onCtxChanged, so a new
    /// one for each theme change would start them all again. The getter keeps bindings on
    /// `ctx.theme` live.
    readonly property var ctx: ({
            get theme() {
                return context.theme;
            },
            command: {
                run: (id, args, callback) => context.run(id, args, callback),
                stream: (id, args, onEvent, onDone) => context.stream(id, args, onEvent, onDone),
                watch: (id, callback) => context.watch(id, callback),
                unwatch: handle => context.unwatch(handle)
            },
            dbus: {
                call: (method, args, callback, target) => context.call(method, args, callback, target),
                get: (property, callback, target) => context.get(property, callback, target)
            },
            openApp: (desktopId, callback) => context.openApp(desktopId, callback)
        })

    function finish(callback, result) {
        if (typeof callback !== "function")
            return;
        try {
            callback(result);
        } catch (e) {
            console.warn("uq-settings[SETTINGS-002] page " + context.pageId + ": its callback failed: " + e);
        }
    }

    function track(request, callback) {
        context.callbacks[request] = callback;
        context.inFlight += 1;
        return request;
    }

    function unavailable(callback) {
        // A fresh function each time: Qt.callLater merges repeated calls of the same one.
        Qt.callLater(() => context.finish(callback, {
                    error: "This page can't do that here."
                }));
        return 0;
    }

    function targetJson(target) {
        return target ? JSON.stringify(target) : "";
    }

    function run(id, args, callback) {
        if (!context.host)
            return context.unavailable(callback);
        return context.track(context.host.runCommand(context.pageId, String(id), JSON.stringify(args || [])), callback);
    }

    function stream(id, args, onEvent, onDone) {
        if (!context.host || typeof context.host.streamCommand !== "function")
            return context.unavailable(onDone);
        const request = context.host.streamCommand(context.pageId, String(id), JSON.stringify(args || []));
        if (typeof onEvent === "function")
            context.streams[request] = onEvent;
        return context.track(request, onDone);
    }

    function call(method, args, callback, target) {
        if (!context.host)
            return context.unavailable(callback);
        return context.track(context.host.dbusCall(context.pageId, String(method), JSON.stringify(args || []), context.targetJson(target)), callback);
    }

    function get(property, callback, target) {
        if (!context.host)
            return context.unavailable(callback);
        return context.track(context.host.dbusGet(context.pageId, String(property), context.targetJson(target)), callback);
    }

    /// Run `id` now and again whenever the host says its files or signals changed. One run
    /// at a time: a change during a run runs it once more afterwards.
    function watch(id, callback) {
        const handle = context.host ? context.host.watchCommand(context.pageId, String(id)) : 0;
        if (handle <= 0) {
            // No watch (none in page.toml, or no host): the page still gets this one run.
            context.run(id, [], callback);
            return 0;
        }
        context.watches[handle] = {
            id: String(id),
            callback: callback,
            running: false,
            again: false,
            stale: false
        };
        context.rerun(handle);
        return handle;
    }

    function rerun(handle) {
        const w = context.watches[handle];
        if (!w)
            return;
        if (w.running) {
            w.again = true;
            return;
        }
        w.running = true;
        w.stale = false;
        context.run(w.id, [], result => {
            w.running = false;
            if (!(handle in context.watches))
                return;
            context.finish(w.callback, result);
            if (w.again) {
                w.again = false;
                context.rerun(handle);
            }
        });
    }

    /// Run again every watch whose files or signals changed while the page was hidden.
    function catchUp() {
        for (const h of Object.keys(context.watches))
            if (context.watches[h].stale)
                context.rerun(Number(h));
    }

    onActiveChanged: if (context.active) context.catchUp()

    function unwatch(handle) {
        if (!(handle in context.watches))
            return;
        delete context.watches[handle];
        if (context.host)
            context.host.unwatch(handle);
    }

    Component.onDestruction: Object.keys(context.watches).forEach(h => context.unwatch(Number(h)))

    function openApp(desktopId, callback) {
        if (!context.host)
            return context.unavailable(callback);
        return context.track(context.host.openApp(context.pageId, String(desktopId)), callback);
    }

    /// The person's answer to confirmNeeded(request, …).
    function answer(request, confirmed) {
        if (context.host && request in context.callbacks)
            context.host.answer(request, confirmed);
    }

    property Connections hostConnections: Connections {
        target: context.host
        ignoreUnknownSignals: true

        function onFinished(request, resultJson) {
            if (!(request in context.callbacks))
                return;
            const callback = context.callbacks[request];
            delete context.callbacks[request];
            context.inFlight = Math.max(0, context.inFlight - 1);
            delete context.streams[request];
            let result;
            try {
                result = JSON.parse(resultJson);
            } catch (e) {
                result = {
                    error: "The answer couldn't be read."
                };
            }
            context.finish(callback, result);
        }

        function onCommandChanged(watch) {
            const w = context.watches[watch];
            if (w && !context.active)
                w.stale = true;
            else
                context.rerun(watch);
        }

        function onProgress(request, eventJson) {
            if (!(request in context.streams))
                return;
            let event;
            try {
                event = JSON.parse(eventJson);
            } catch (e) {
                return;
            }
            context.finish(context.streams[request], event);
        }

        function onConfirmRequested(request, page, text, planJson) {
            if (!(request in context.callbacks))
                return;
            let plan = null;
            try {
                plan = planJson ? JSON.parse(planJson) : null;
            } catch (e) {
                plan = null;
            }
            context.confirmNeeded(request, text, plan);
        }
    }
}
