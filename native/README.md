# uQ's kits for apps

Files that Bindle and uQ's native apps copy into their own repositories, so every app reads uQ's
theme, logs its problems and names uQ's paths the same way, without depending on uQ to build or
run. Apps vendor them unchanged and pin a version; CI checks the copies.

| Kit | Version | What it is |
|---|---|---|
| [`uq-theme`](uq-theme/) | 1.4.0 | reading and following `tokens.json` (Rust, C++, Python), and following uQ's KDE colour scheme (C++) |
| [`uq-diag`](uq-diag/) | 1.1.2 | problem codes, the log format and crash records (Rust, C++, Python, Node and Electron) |
| [`uq-consts`](uq-consts/) | 1.3.0 | the shared values (paths, install folders, D-Bus names, `uq_api`, motion, shape, a choice's look, type, fallback palette) for Rust, C++, QML, Python, JS and shell, `UqThemeBase.qml`, and `UqPick.qml` (the one look for a choice in a menu, list or picker) |
| [`uq-loc`](uq-loc/) | 1.0.1 | `check-loc.sh`: CI fails when a source file has more than 400 lines of code |
| [`uq-fs`](uq-fs/) | 1.0.0 | the small file helpers for Rust: an all-or-nothing file write, "is this program installed", the XDG folders, percent-decoding |
| [`uq-page`](uq-page/) | 1.1.0 | `uq-page.js`: the helpers every Settings page's `logic.js` had (`isCancelled`, `isObject`, `plural`, `clip`, `withNote`, and `changedSettings`, which rows are not at their default) |
| [`uq-wheel`](uq-wheel/) | 1.0.0 | the mouse wheel only scrolls: it never changes a combo box, slider, spin box or tab it passes over (Qt Quick, Qt Widgets, Python) |
| [`uq-copy`](uq-copy/) | 1.0.0 | "Copy to clipboard" beside every error, problem code or id: `UqCopy.qml` and `UqErrorLine.qml` (Qt Quick), `UqCopyAction.qml` (a Kirigami message's action), `uq_copy.py` (GTK 4, Qt Widgets) |
| [`uq-nav`](uq-nav/) | 1.0.1 | every click has a keyboard path, so the keyboard alone and a controller alone do all a mouse does: `UqTapArea.qml` (a MouseArea that Tab reaches and Return/Space/Menu press), `UqFocusRing.qml` (the keyboard's mark), `check-uq-nav.sh` (CI names any click target the keyboard can't reach) |
| [`uq-speed`](uq-speed/) | 1.0.1 | `check-uq-speed.py`: CI opens the app's real window and fails when it opens slowly, keeps working while idle, or doesn't quit |
| [`uq-changed`](uq-changed/) | 1.0.0 | `UqChangedMark.qml`: marks a setting that isn't at its default and puts it back, as uQ Settings does (Qt Quick) |
| [`uq-qml`](uq-qml/) | 1.1.1 | the controls every native Qt Quick app drew for itself: `UqMenuItem` (a menu or drop-down row with a choice's look), `UqCombo`, `IconButton`, `PillButton`, `ThemedSwitch`, `Toast`, `UqScrollBar` and `UqScrollView` (the one scroll bar), built on `Theme` (a `UqThemeBase`), `UqPick` and `UqCopy` |
| [`uq-handoff`](uq-handoff/) | 1.0.0 | handing a virus check to oysterAV and a download to hauler: the paths, exit codes, busy wait and how the answer reads (Rust, C++) |
| [`uq-qtapp`](uq-qtapp/) | 1.0.0 | what every native Qt app wrote for itself: its settings file (`uqsettings`: keys, checks, `config show`) and being the default app (`uqmimeapps`: mimeapps.list) |
| [`uq-aur`](uq-aur/) | 1.0.0 | `aur-files.sh`, the release workflow's script that writes a release's AUR files (PKGBUILD with version and checksum, .SRCINFO) |
| [`../web/uq-tokens`](../web/uq-tokens/) | 1.3.0 | `tokens.json` as CSS custom properties for web front ends, uQ's scroll bars (`uq-scrollbar.css`), and a choice's colours (`--uq-select-fill`, `--uq-hover-fill` and their frames) |
| [`uq-pagetest`](../templates/settings-page-tests/) | 1.1.0 | what a Settings page is tested against: stand-ins for `org.uq.settings` (1.1.0: `SettingRow` takes `iconName` and `wideControls`), a fake `ctx`, and loaders for `logic.js` and `page.toml` in Node |

## In an app

List what you vendor in `uq/native.toml`:

```toml
# uQ kits this repo vendors. CI: scripts/check-uq-native.sh
[uq-consts]
version = "1.1.0"
files = ["qml/UqThemeBase.qml", "qml/UqPick.qml", "src/uq_consts.rs"]

[uq-theme]
version = "1.1.0"
files = ["src/uq_theme.rs"]

[uq-diag]
version = "1.1.0"
files = ["src/uq_diag.rs"]
codes = "uq/diag/myapp.toml"   # the codes the sources log and the list agree, and every warning has one
sources = ["src", "qml"]

[uq-loc]
version = "1.0.1"
files = ["scripts/check-loc.sh"]

[uq-fs]
version = "1.0.0"
files = ["src/uq_fs.rs"]

[uq-page]
version = "1.0.0"
files = ["uq/pages/myapp/uq-page.js"]

[uq-wheel]
version = "1.0.0"
files = ["cpp/uqwheel.h", "cpp/uqwheel_quick.cpp"]

[uq-copy]
version = "1.0.0"
files = ["qml/UqCopy.qml", "qml/UqErrorLine.qml"]

[uq-nav]
version = "1.0.1"
files = ["qml/UqTapArea.qml", "qml/UqFocusRing.qml", "scripts/check-uq-nav.sh"]

[uq-pagetest]
version = "1.0.0"
dir = "tests/uq"                    # a kit that is a folder: every file, at its place under dir
```

Every repo in the uQ family keeps each source file to 400 lines of code (blank and comment-only
lines not counted, tests included). `scripts/check-loc.sh` runs in CI and names any file over the
limit, to be split into smaller modules. Generated files, the vendored kits and `fixtures/` are
left out; `uq/loc-ignore` can list more generated or data files (globs), never a long
hand-written one.

Copy [`check-uq-native.sh`](check-uq-native.sh) to `scripts/check-uq-native.sh` and run it in CI.
It checks each file's version header and that its contents are exactly that release's (it knows
every release's checksums), and, for uq-diag, the problem codes. It replaces the older per-kit
scripts (`check-uq-theme.sh`, `check-uq-diag.sh`, `check-uq-tokens.sh`, `check-diag-codes.sh`).

To update, from a uQ checkout:

```sh
scripts/check-uq-native.sh --sync ../uq
```

copies every listed file's current version (and the script itself) and bumps the pins.

## Workflows apps call

Two jobs every app's CI had its own copy of are kept in uQ's `.github/workflows/` and called
(`uses: asafelobotomy/uq/.github/workflows/<file>@<uQ tag or commit>`):

- `app-tag-release.yml`: tags a merged release PR and starts the release workflow.
- `app-page-check.yml`: the page's Node and QML tests, then `uqctl integrations check` with the
  uqctl of the uQ release named in `uq-tag`.

Each file's first comment shows the call.

## Changing a kit here

Change the files, bump the version on their first lines (uq-consts: in `consts.toml`, then run
`uq-consts/gen.py`), and run `./gen-check.sh`. It adds the new checksums to the kit's `SUMS`,
which keeps every earlier release's, and rewrites `check-uq-native.sh`. CI fails when either is
stale.
