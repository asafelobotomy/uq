# Settings pages from other apps

An app can add its own page to uQ Settings, under **Apps** in the sidebar. The page is a folder
with a `page.toml` and a QML file (plus, if you like, a `logic.js` and other component files),
installed by the app's own package. This is the reference
for writing one; `templates/settings-page/` is a working starting point.

Design: Phase 3 spec §2.5 (plugin pages) and Phase 4 spec §2.3 (`[[command]]`, `[requires]`,
live discovery), in `docs/superpowers/specs/`.

## Where pages live

```
<your repo>/uq/pages/<id>/page.toml, Page.qml   →   /usr/share/uq/settings/pages/<id>/
```

- Only `/usr/share/uq/settings/pages/` is read. Pages are never read from a directory a user
  can write to.
- Settings watches that directory. A page appears a second or two after your package installs
  it and goes away when it is removed; nobody has to restart Settings or log out.
- A page that fails to load is skipped with one line in the journal and listed with the reason
  by `uqctl integrations list`. A page whose QML fails shows a "This page couldn't load" card.

### Files in the page folder

The folder holds `page.toml`, the QML file it names, and any other files the page uses. The QML
file is loaded from its place in the folder, so relative imports work as in any QML:

```
uq/pages/<id>/page.toml
uq/pages/<id>/Page.qml        import "logic.js" as Logic
uq/pages/<id>/logic.js        .pragma library: parsing, argument building, messages
uq/pages/<id>/StatusRow.qml   a component, used from Page.qml as StatusRow { }
```

- Keep pure logic (parsing command output, building arguments, checking input) in a `logic.js`
  that starts `.pragma library` and makes no `Qt.*` calls; then it can be tested with Node
  without Qt.
- `uqctl integrations check` reads every `.qml` and `.js` file in the folder, so the text rule
  covers them all.
- Install the whole folder (`install -Dm644 -t …/pages/<id>/ uq/pages/<id>/*`).

## `page.toml`

```toml
uq_api = 1
id = "tailscale"                # [a-z0-9-]{1,40}, equal to the folder name
name = "Tailscale"              # 1-100 characters
icon = "network-vpn"            # optional; a theme icon name, not a path
category = "apps"               # optional; "apps" is the only value
qml = "Page.qml"                # a file name in this folder (no directories, no "..")
keywords = ["vpn", "network"]   # optional; at most 32, found by Settings search
dbus_name = "org.example.App1"  # optional; the one bus name ctx.dbus may reach

[[setting]]                     # optional, up to 200: rows Settings search finds
id = "exit-node"                # [A-Za-z0-9._-]{1,64}; your page's `highlight` gets it
label = "Exit node"
keywords = ["route"]

[requires]                      # optional: the page shows only while all of these hold
bus_name = "org.example.App1"   # this name has an owner (checked live)
bins = ["tailscale"]            # these exist in /usr/bin

[dbus]                          # optional: pins ctx.dbus to one object (see below)
name = "org.example.App1"
path = "/org/example/App1"
interface = "org.example.App1"
methods = ["Refresh"]
properties = ["State"]
bus = "session"                 # or "system" for a system service; default "session"
timeout_ms = { Refresh = 120000 }   # optional: longer deadlines for listed methods, at most 120000

[[command]]                     # optional, up to 64: what ctx.command.run may run
id = "status"                   # [a-z0-9_-]{1,40}
argv = ["/usr/bin/tailscale", "status", "--json"]
output = "json"                 # "json" | "text" | "none" | "ndjson" (uq_api 3)
timeout_ms = 3000               # default 10000, at most 600000
args = [{ name = "peer", pattern = "^[A-Za-z0-9._-]{1,64}$" }]   # optional
confirm = "Disconnect from %s?" # optional
preview = "disconnect-plan"     # optional, uq_api 3: a read of this page that shows what it would change
watch = { files = ["~/.config/tailscale/x.conf"], signals = [{ bus = "system", interface = "org.example.App1", member = "Changed" }] }   # optional, see "Following changes"
```

Every key is checked strictly. An unknown key, a bad value or a QML file that resolves outside
the folder (through a symlink, say) refuses the whole page, with the reason. `uq_api` may be
left out (it means 1); `uq_api = 2` adds the layout components below. A page with a newer
`uq_api` than this uQ supports is skipped with
"needs a newer uQ".

`[requires]`: `bins` is checked whenever the directory changes; `bus_name` is followed live, so a
page tied to a daemon appears when the daemon starts and goes when it stops. The name is
watched on the `[dbus]` table's bus (the session bus without one).

## What the page gets

The page's root item may declare any of these; Settings sets the ones it declares.

```qml
import QtQuick
import org.uq.settings          // UqLabel

Item {
    property var ctx            // the page context, below
    property var theme          // the design tokens (same as ctx.theme; Phase 3)
    property string highlight   // the [[setting]] id Settings search jumped to
}
```

**Text.** Show every piece of text with `UqLabel` from `import org.uq.settings`. It is a
`Label` that never interprets markup, so text from your app's output or from D-Bus can't turn
into links or formatting. `Text`, `Label`, `TextEdit`, `TextInput` and `Qt.createQmlObject` are
refused by `uqctl integrations check`. Button texts should be fixed strings.

### Components pages may use

These components of `import org.uq.settings` are part of `uq_api = 1`: their names and the
properties and signals listed here stay as they are while `uq_api` is 1 or 2. Anything else the
module exports is Settings' own and may change. All of them show text as plain text.

| Component | What it is | Properties and signals |
|---|---|---|
| `UqLabel` | a `Label` that never interprets markup; use it for every piece of text | everything `QtQuick.Controls` `Label` has (`textFormat` is fixed to plain text) |
| `UqComboBox` | a `ComboBox` whose value and rows are plain text | everything `ComboBox` has; give it a list of strings as `model` |
| `SettingRow` | one setting: a label on the left, the controls you put inside on the right; flashes when Settings search jumps to it | `settingId`, `label`, `iconName` (an icon before the label, uQ 0.3.78 and later; uQ's own rows all have one), `help` (a longer explanation, shown as a "?" after the label), `highlight` (bind it to the page's `highlight`), `flashing` (read-only), `wideControls` (the controls take the row's width: a gallery, a row of tiles; give them `Layout.fillWidth`); children are the controls. A row fills the width it is given, wherever it sits, and puts its controls under the label only when there is no room beside it |
| `SwitchRow` | a `SettingRow` with a switch; after a flip the switch shows `value` again until you change `value`, so a refused change snaps back | `value`, `chosen(bool value)`, `toggle` (the switch, read-only) |
| `ValueSlider` | a `SettingRow` with a slider; `chosen` comes 400 ms after the last move | `value`, `from`, `to`, `stepSize`, `lowLabel`, `highLabel`, `busy` (when it turns false the slider shows `value` again), `chosen(real value)`, `slider` (read-only) |
| `ErrorCard` | a card for something that failed | `title`, `detail` |

#### Layout components (`uq_api = 2`)

With `uq_api = 2` in `page.toml` (uQ 0.3.0 and later), a page can be laid out exactly like
Settings' own pages: a title row with tabs, and cards in a centred block (one column, two on a wide window; no column is wider than about 44 grid units, so a label and its control stay close). Use them
rather than a hand-made `TabBar` or `Rectangle`, so the page looks and behaves like the rest of
Settings (remembered tab, Ctrl+Tab, search jumping to the right tab, the theme's spacing).
`uqctl integrations check` refuses a page that uses them while saying `uq_api = 1`: an older uQ
then skips it with "needs a newer uQ" instead of showing a broken page.

| Component | What it is | Properties and signals |
|---|---|---|
| `SettingsPage` | the page: icon and title with the tab bar beside them, page-wide messages, then the current tab. One tab shows no tab bar. The tab is remembered between runs | `pageId` (set it to your page's `id`), `title`, `iconName` (default: your `page.toml` `name` and `icon`), `headerItems` (items after the tabs), `banners` (messages under the title), `currentIndex` (read-only), `show(tab)`; children are `SettingsTab`s |
| `SettingsTab` | one tab: scrolls by itself and lays its cards out in one centred column of at most about 44 grid units (about 800 px), and two columns from about 1400 px | `title`, `iconName`, `available` (false hides the tab), `activate()`; children are `SettingsCard`s |
| `SettingsCard` | a group of related rows on a raised surface, with an icon and a short title | `title`, `iconName`, `help` (one line, shown as a "?"), `wide` (span both columns; its `SettingRow`s then go two to a line), `actions` (buttons beside the title); children are the rows |
| `HelpTip` | a "?" whose tooltip explains a setting | `tip` (hidden when empty) |
| `UqAppIcon` | an app's icon from the icon theme, or a tile with its first letter when the theme has none. Only a plain icon name (`firefox`, `org.gimp.GIMP`) is looked up: a path or URL from your command's output shows the letter | `name`, `label` (the letter and the accessible name), `size` (px), `found` (read-only) |

#### Looking like the rest of Settings

An app's page should read like uQ's own, so the same things sit in the same places:

- **Every setting row has an icon** (`iconName`), as uQ's rows do; rows from a list (one per
  device, app or file) may share one.
- **One "Open *App*" button, in the header** (`headerItems`), for an app with its own window.
  A button in a card is for a step that card needs ("Change in *App*", "Choose plugins in *App*").
- **Something that failed is an `ErrorCard`**: page-wide in `banners`, or in the card it
  belongs to. A refusal of one change can stay a line under its row.
- **Don't name a page's files after a component of `org.uq.settings`** (`RuleCard.qml`, say):
  the module's type wins over the file beside the page. `uqctl integrations check` says so.

The mouse wheel only scrolls a page: Settings never lets it change a combo box, slider, spin box or tab bar the pointer is over (`native/uq-wheel`), so a page needs no `wheelEnabled: false` of its own.

```qml
import QtQuick
import org.uq.settings

SettingsPage {
    id: page
    property var ctx
    property string highlight
    pageId: "crumbs"

    SettingsTab {
        title: "Overview"
        iconName: "view-list-details"
        SettingsCard {
            title: "Safe to clear"
            help: "These go to the trash, so they can be put back."
            SettingRow { settingId: "space"; label: "App caches"; highlight: page.highlight }
        }
    }
    SettingsTab {
        title: "Apps"
        SettingsCard {
            title: "Firefox"
            UqAppIcon { name: "firefox"; label: "Firefox" }
        }
    }
}
```

Beside these, a page may use stock `QtQuick`, `QtQuick.Layouts` and `QtQuick.Controls` items
(`Button`, `Switch`, `CheckBox`, `SpinBox`, `Slider`, `TextField` for the person's own input,
…), with fixed strings as their `text`. Don't import Kirigami: Settings' style may change.

### Testing a page

`templates/settings-page-tests/` is a test kit to copy into your repository as `tests/uq/`: a stub
`org.uq.settings` module with the components above (no Kirigami needed), a `FakeContext.qml`
that stands in for `ctx` with canned answers and a log of every request, and an example
`tst_page.qml` that loads your page and hands it the fake `ctx`. Run it offscreen:

```
QT_QPA_PLATFORM=offscreen qmltestrunner -import tests/uq/stub -input tests/uq
```

Its README has the details. uQ's own tests run the kit against the template page and check
that every property and signal of the stub exists on the real component.

### `ctx.theme`

The current `tokens.json`: `colors` (`bg`, `surface`, `text`, `text_muted`, `accent`, `error`,
…), `ui`, `fonts`. It is `{}` when no theme has been written yet, so always have a fallback.

### `ctx.command.run(id, args, callback)`

Runs the `[[command]]` with that `id`, with `args` (a list of strings) appended to its `argv`.

- `callback(result)` gets `{code: 0, output}` on success. `output` is the parsed JSON
  (`output = "json"`), the text (`"text"`) or `null` (`"none"`).
- A non-zero exit gives `{code, error, output}`: `error` names the code and the first line the
  program wrote to stderr; `output` is the parsed JSON if it parses, else the text.
- Anything else gives `{error}`: an unknown command, wrong arguments, already running, timed out,
  more than 4 MiB of output or 64 KiB of errors, killed, or JSON that doesn't parse.
- With `confirm`, Settings first shows a dialog with that exact text, `%s` replaced by the first
  argument as plain text, and **Cancel** and **Confirm**. The command runs only on Confirm; Cancel
  or Escape gives `{error: "Cancelled", cancelled: true}`.

What is enforced, whatever the page does:

- Only declared commands run. `argv[0]` is an absolute path under `/usr/bin` or `/usr/lib`, and
  the fixed `argv` is never changed. The check is on the path as written (no `.`, `..` or `//`),
  not on where it leads: symlinks are not resolved, so a link under `/usr/lib` that points
  elsewhere is accepted. Those directories are root's, so only a package (or root) can put one
  there.
- Arguments are appended as separate entries, exactly as many as `args` declares. Each must
  match its pattern in full (the pattern must start with `^` and end with `$`) and may never
  start with `-`, so it can't become an option.
- No shell. The environment is only `HOME`, `USER`, `LANG`, `LC_*`, `XDG_*`,
  `DBUS_SESSION_BUS_ADDRESS`, `WAYLAND_DISPLAY`, `PATH=/usr/bin` and `UQ_INTEGRATION=1`. stdin is
  closed and the command runs in its own process group.
- Over its timeout or an output cap, the whole process group gets `SIGTERM`, then `SIGKILL` two
  seconds later.
- The run ends when the command exits. Output still arriving 200 ms after that is dropped, so a
  process it started in the background (and left holding stdout or stderr) doesn't hold up the
  result; that process is left running.
- One run per command at a time: a second `run` of the same `id` while one runs gets
  `{error: "already running"}`.
- Nothing runs as root. A command that needs it uses your app's own polkit action; uQ's polkit
  agent shows the prompt.

### Progress and previews (`uq_api = 3`)

Two things for pages whose commands take a while or change a lot. Both need `uq_api = 3` in
`page.toml`; an older uQ skips the page with "needs a newer uQ", and `uqctl integrations check`
refuses `output = "ndjson"`, `preview` and `ctx.command.stream` in a page that says less.

#### `output = "ndjson"` and `ctx.command.stream(id, args, onEvent, onDone)`

An `ndjson` command prints one JSON value per line. `ctx.command.stream` runs it and calls
`onEvent(value)` for each line as it arrives, then `onDone(result)` as for `run`, with `output`
set to `null` (the events were not kept). Use it for a progress bar:

```js
ctx.command.stream("scan", [], ev => { bar.value = ev.percent / 100; }, result => { /* done */ });
```

- A line that isn't JSON, or is over 64 KiB, stops the command and ends the run with an error.
  Blank lines are skipped. A last line with no newline counts.
- stdout isn't capped when streaming (a long job may say a lot), but the timeout still is. Keep
  events small and not more than a few per second.
- `ctx.command.run` on an `ndjson` command still works: `output` is the list of all its lines.
- `stream` takes the same `args`, `confirm` and one-run-at-a-time rules as `run`; a declined
  confirmation sends no events and gives `{error: "Cancelled", cancelled: true}`.
- A command without `output = "ndjson"` can't be streamed.

#### `preview` and the confirmation sheet

A `[[command]]` with `confirm` and `preview = "<id>"` doesn't just ask a question: Settings first
runs the preview command, a read of the same page with the **same `args`** and `output = "json"`
(it can have no `confirm` or `preview` of its own), and shows what it printed under the question,
grouped, before the person confirms. If the preview fails, nothing runs and the page gets
`{error}`. The preview prints one plan document:

```json
{ "summary": "3 caches, 120 MB",
  "changes": [ { "group": "Caches", "label": "Firefox", "detail": "~/.cache/mozilla",
                 "bytes": 125829120, "reversible": true } ],
  "would_refuse": false, "reason": "" }
```

- `label` is required; `group`, `detail`, `bytes` (a whole number), `reversible` (`true`: it can
  be put back, `false`: it can't be undone; leave it out when unknown) are optional. Changes
  are shown grouped in order of first appearance, with a size per group; a change with no
  `group` goes under "Changes". At most 500 are shown, and "And N more" says how many weren't.
- `would_refuse: true` means the app would turn this down. The sheet shows `reason` and a Close
  button, and the command can't be confirmed.
- All text is shown as plain text and cut to length. A plan can't carry markup.
- Give each app's destructive command a `--dry-run --json` that prints this document, so the
  window and the command line say the same thing.

### Pages are made before they are opened; going back: `refresh()` and `keepAlive`

Settings keeps every page alive once it is made, while another page is shown, so going back to
one shows what it last read at once instead of an empty page that reads from scratch. And since
uQ 0.3.100 it makes the pages nobody has opened yet in the background, a few seconds after the
window opens: one page at a time, the ones opened most often first, each waiting for the one
before it to finish reading (so at most one app command runs at a time). Resting the pointer on
a page in the sidebar, or moving to it with the keyboard, makes it next. So your page is usually
built and has read before it is first shown. Write it so that this is harmless:

- Your page's first reads run when it is made, which may be before anyone opens it. Keep reads
  that start with the page cheap and read-only (they already must be: `requires`, `run` on
  load). Never start something with side effects, ask a question or open a window from
  `Component.onCompleted`.
- A page made in the background is made with an asynchronous incubator. A property-change
  handler on an object in the page can run before that object's own functions exist: guard such
  a handler with `if (typeof fn === "function")`, and do the first layout in
  `Component.onCompleted`.
- A page that is still waiting for its first answers (a `run`, `stream` or D-Bus request in
  flight) when it is opened isn't shown half-read: the page before it stays on screen until
  your answers are in, for at most 0.4 s, and then your page fades in. Read the values the page
  needs to look right in your first requests; a slow read beyond that shows your own loading
  state as before.

Two optional members on the page's root item go with this:

```qml
Item {
    property var ctx
    function refresh() { /* run your reads again */ }   // optional
    property bool keepAlive: false                      // optional; default true
}
```

- `refresh()` is called each time Settings shows the page again (unless the page was made or
  read in the last 4 s): back from another page, or when the window comes back to the front. Run your reads again there and replace what is shown
  when the answers come, without clearing it first, so the page shows the last values while it
  reads (stale while it revalidates). Pages before this had no `refresh()` and read only when
  they were made; they still work, and show what they read the first time.
- Reads that something else changes (your app's own state file, say) are best followed with a
  `watch` (below): watches keep running while the page is kept hidden, so the page is already
  up to date when it is shown.
- `keepAlive: false` closes the page as soon as another is shown, as before: for a page that
  must not keep running while nobody sees it. Settings can't see this before the page is made,
  so a page made in the background with `keepAlive: false` is made, then closed again at once;
  its reads still ran. A page that failed to load is never kept.
- A page whose app is uninstalled, or whose `page.toml` changes, is closed and loaded afresh.

### Marking changed settings

Settings marks every setting that isn't at its default (a tinted row, a button that puts the
default back, and a dot on the tab and in the sidebar) unless the person turns off **Highlight
changed settings** in its header. An app's page takes part with two members on its root item (uQ
0.3.111 and later; an older uQ ignores them, so they need no newer `uq_api`):

```qml
SettingsPage {
    // {settingId of a row: what its default is, in words}, for each row that isn't at it.
    readonly property var changedSettings: Logic.changed(page.settings)
    // The put-back button on that row was pressed.
    function resetSetting(settingId) { page.set(settingId, Logic.defaultOf(settingId)); }
}
```

- The keys are your rows' `settingId`s, and the words are what your own control calls the default
  ("On", "2 seconds"), or `""` to leave them out. `UqPage.changedSettings(rows)` from
  [`uq-page.js`](../native/uq-page) builds the map from a list of `{id, value, default, words}`.
- A row whose `settingId` is empty, or is what search calls its whole card, is named by the item
  around it instead: give your wrapper component `property string changedKey`, and use that in the
  map.
- Settings draws everything: don't add a mark or a reset button of your own to the row. Without
  `resetSetting` a row is marked but its button does nothing.
- Take the defaults from your app (its `config show --json`, say), not from a second list in the
  page that can fall out of step.
- Don't list a setting before its value has been read, or one with no default: a list the person
  fills, a login, a device.
- The app's own settings window marks them the same way with `native/uq-changed`.

### Following changes: `watch` and `ctx.command.watch(id, callback)`

Instead of polling a read on a timer, give its `[[command]]` a `watch` table and call
`ctx.command.watch(id, callback)`: the command runs now, and again after each change to a
watched file or each watched D-Bus signal. `callback` gets each result, as for `run`.
`watch` returns a handle for `ctx.command.unwatch(handle)`; closing the page stops all its
watches (a page Settings keeps alive while another is shown is not closed; see above).

```toml
[[command]]
id = "status"
argv = ["/usr/bin/example", "status", "--json"]
output = "json"

[command.watch]                 # or inline: watch = { files = [...], signals = [...] }
files = ["~/.config/example/config.toml", "/etc/example.conf"]
signals = [
  { bus = "system", interface = "org.example.Example1", member = "StateChanged",
    path = "/org/example/Example1", sender = "org.example.Example1" },
]
```

- Only a read can be watched: the command takes no `args` and has no `confirm`. Widgets don't
  have `watch` (they follow their `[dbus] signals`).
- `files`: at most 8, each an absolute path or one starting `~/` (your home folder), with no
  `.`, `..` or `//`. The file's folder is followed, so a save that writes a new file and renames
  it over the old one counts, and a file or folder that doesn't exist yet is picked up when it
  appears. Nothing is read. Files under `/proc` and `/sys` never report changes.
- `signals`: at most 8, each a match on `bus` (`"session"`, the default, or `"system"`),
  `interface` and `member`, and optionally `path` and `sender` (a well-known name). Give `path`
  and `sender` when you can, so only your service's signal counts. A match on
  `org.freedesktop.DBus.Properties` `PropertiesChanged` may also give `properties` (at most 16
  names): only a change to, or invalidation of, one of them counts, so a fast-changing property
  you don't show doesn't re-run the read. Settings before 0.3.0 reject a page that uses it.
- Changes are debounced: a burst re-runs the command once, half a second after it goes quiet.
  A burst that leaves every file as it was (same size, time and inode) doesn't count, so a read
  that opens an SQLite database can't set off its own watch.
- A page that is kept alive while another is shown doesn't run anything on a change; it catches up
  when it is shown again. A page's own `Timer` should do the same: `running: page.visible`.
  One run at a time: a change while it runs makes one more run afterwards.
- At most 8 watches per page at once. If a watch can't start (its bus isn't there, say), the page
  still gets the first result, and Settings logs why.

### `ctx.dbus.call(method, args, callback[, target])` and `ctx.dbus.get(property, callback[, target])`

Calls a method or reads a property on the page's own bus name. `callback` gets `{value}` or
`{error}`. A method with no results gives `null`, one result gives that value, several give a
list.

- **With a `[dbus]` table:** only its `path` and `interface`, and only the listed `methods` and
  `properties`. Leave `target` out. `bus = "system"` reaches a system service.
- **With only `dbus_name`** (the Phase 3 form): pass `target = {path, interface}`; any method or
  property on that name, on the session bus, is allowed.
- Argument types come from the service's introspection data, never from the page. Only
  `b y n q i u x t d s o`, arrays of those, `a{sv}` and `a{ss}` are supported, both ways;
  anything else is an error. In `a{sv}`, `true` is `b`, whole numbers are `x`, other numbers
  `d`, strings `s`, lists of one kind `ab`/`ax`/`ad`/`as`, objects `a{sv}`.
- Arguments are at most 16 KiB of JSON and results at most 256 KiB. Every request ends within
  2 seconds, except a method given its own deadline in `[dbus] timeout_ms`. At most 8 requests
  per page are in flight; more get a "busy" error.
- **Writes that may ask for a password.** A service that checks polkit with user interaction
  allowed may wait for the person to type their password, which takes longer than 2 seconds; the
  page would get `{error}` while the change still goes ahead. List such a method in
  `timeout_ms = { Method = <ms> }` (1 to 120000) under `[dbus]`: its calls may take that long.
  Only methods in `methods` may be listed, and only pages have it (a widget's calls always end
  within 2 seconds). Property reads always keep 2 seconds.
- A page with `requires.bus_name` never starts its service: if the name has no owner, the
  request fails.

### `ctx.openApp(desktopId[, callback])`

Opens an app, such as your own full app, the way the app launcher does: through `uqctl launch`,
so it gets its fix from **Apps and scaling**, runs in its own scope apart from Settings, and
counts as a launch. Use it for a "More in <app>" button instead of a `[[command]]`: a command's
output is read until the program ends, so a GUI app started by a command holds it up until its
timeout and is then stopped.

- `desktopId` is a plain desktop file name, `org.example.App.desktop`: letters, digits, `.`, `_`
  and `-`, ending `.desktop`, not starting with `.` or `-`. No paths.
- `callback(result)` (optional) gets `{ok: true}` once the app was handed over, or `{error}` (a
  bad id, or no such app).

## Threat model

Pages are trusted code from installed packages, read only from root-owned `/usr/share/uq/`.
The limits above stop mistakes (a typo that would run the wrong program, an argument that
turns into `--force`, a hung command, markup in text), not a hostile page: nothing stops page
QML from importing other modules. A page must still never pass untrusted text to anything that
interprets it, and must show every piece of text through `UqLabel`.

## Testing

- `uqctl integrations check uq/` checks the whole folder before packaging: the layout, every
  manifest, the text rule, that each `[[command]]` program exists, and more. Exit 0 means clean.
  Run it in your CI, pinned to a uQ release. `--no-programs` skips only the "program exists"
  check, for a CI that doesn't install your app.
- `uq-settings --plugin-dir <dir>` reads pages from `<dir>` instead of
  `/usr/share/uq/settings/pages/`, so you can try a page without installing it. Pages added to
  or removed from it come and go while it runs.
- `uqctl integrations list` shows what an installed uQ found, and why a page is hidden or
  refused.
