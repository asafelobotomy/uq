# uq-diag

Makes an app (Rust, Qt 6 C++, Python, Node or Electron) log and crash the way uQ does, so its problems show up in
`uqctl log`, `uqctl explain` and Settings › Problems beside uQ's own. One copy of the code instead
of one per app. The whole scheme is in [`docs/diagnostics.md`](../../docs/diagnostics.md).

Version: **1.1.2** (the first line of each file says `uq-diag 1.1.2`). 1.1.0 adds Python
(`uq_diag.py`), Node and Electron (`uq-diag.js`) and Rust without tracing (`uq_problem.rs`), and
`check-uq-native.sh` now fails on a warning or error without a code. The Rust and C++ files of
1.0.1 now write the journal's format only when stderr is the journal itself (a program whose stderr
another one reads inherits `JOURNAL_STREAM` too).
1.1.1: crash records are readable only by their owner, and a service without a home folder (a system
service that runs as root) writes a crash to its log in full instead of to a file nobody finds.
1.1.2: `uq_diag.py` never falls back to `/tmp` for crash records.

| File | For | Needs |
|---|---|---|
| `uq_diag.rs` | Rust apps | `tracing`, `tracing-subscriber` (`env-filter`), `serde_json` |
| `uq_problem.rs` | Rust command-line tools and small daemons without tracing | nothing |
| `uqdiag.h`, `uqdiag.cpp` | Qt 6 C++ apps | Qt Core |
| `uq_diag.py` | Python 3.11+ apps | nothing |
| `uq-diag.js` | Node 22+ and Electron apps | nothing |
| `check-uq-diag.sh` | every app's CI | bash, sha256sum |

## What you get

- **One report.** `uqctl report --app oysterav` makes the same report for every app that installs a
  list: its problems and crashes of the last week, what its codes mean, versions and its log, with
  names and addresses taken out.
- **One log format.** Under systemd each line starts with its syslog priority (`<4>reelo: …`), so
  journald files it at the right level; in a terminal it reads `WARN reelo: …`. No colours, no
  duplicate timestamps (the journal keeps its own).
- **Crash records.** A Rust panic, a Python or JavaScript error nothing caught, or a C++ crash (SIGSEGV, SIGABRT, SIGBUS, SIGFPE, SIGILL),
  leaves `crash.json` (and for C++ `backtrace.txt`) in
  `$XDG_STATE_HOME/uq/crashes/<program>-<time>-<pid>/`. uqd notices the new folder, writes a
  report beside it, says so in a notification and lists it on Settings › Problems with
  **Copy report**. The program still dies of its own signal, so systemd and coredumps see it.

## Codes

Start every warning and error with your app's code in brackets, an upper-case prefix of your
own, a dash and three digits:

```rust
tracing::warn!("[BINDLE-003] couldn't refresh the catalogue: {e}");
```
```qml
console.warn("reelo[REELO-010] subtitle file unreadable: " + path)
```

and install the list as `/usr/share/uq/diag/<app>.toml`:

```toml
app = "Bindle"                       # the name people know
units = ["bindle-update.service"]    # systemd user units whose journal `uqctl log` reads
identifiers = ["bindle"]             # and lines logged under these names anywhere (uQ 0.3.36+)

[[code]]
id = "BINDLE-003"
severity = "warn"                    # error, warn or info
title = "The catalogue couldn't be refreshed"
means = "Bindle couldn't download the app list, so it shows the one from last time."
fix = "Check the network connection, then press Refresh."
page = "network"                     # the Settings page that helps: uQ's, or your app's own (uQ 0.3.110)
```

Every warning and error leads somewhere (`uqctl integrations check` refuses one that doesn't): a
`page`, one of the keys below (uQ 0.3.110; older versions skip them), or a `fix` that says nothing
needs doing or asks for a report, which every problem has a button for.

| Key | What it does |
|---|---|
| `restart = "hauler.service"` | a button that starts this service of the person's again |
| `run = ["notify", "update"]` | a button that runs this program, as the person and without a shell. No shells, `rm`, `sudo` or `pkexec`: those go in `command` |
| `button = "Restart Hauler"` | what that button says: what happens, in up to 28 letters |
| `ask = "…"` | asked first. Needed when something is lost or can't be undone |
| `command = "sudo pacman -S --needed wine"` | shown with a copy button, for a terminal |
| `notify = true` | uqd says it in a notification, with the button, when it is logged. For what the person has to know now |
| `auto = true` | uqd does `restart` or `run` by itself, and says something only when the problem is back within six hours. For what is safe and always right |

`means` and `fix` are shown on Settings › Problems as they are, so write them in plain words.
Keep the file in your repo as `uq/diag/<app>.toml`: `uqctl integrations check uq/` checks it
(it parses, names the app, one prefix of your own, no code twice, each with a title, a meaning
and a fix that leads somewhere).
Never reuse a number for something else: set `retired = true` on a code nothing logs any more.

## Rust

Copy `uq_diag.rs` to `src/uq_diag.rs`, add the three crates, and declare it so your own rustfmt
settings leave it alone:

```rust
#[rustfmt::skip]
mod uq_diag;

fn main() {
    uq_diag::init("bindle", "info");   // RUST_LOG still wins
    // …
}
```

`init_with(program, filter)` takes an `EnvFilter` you built; `install_panic_hook(program)` adds
only the crash record (for a command-line tool whose stderr is for people).

A command-line tool or small daemon without tracing copies `uq_problem.rs` instead:

```rust
#[rustfmt::skip]
#[allow(dead_code)]
mod uq_problem;

fn main() {
    uq_problem::install_panic_hook("crumbs", env!("CARGO_PKG_VERSION"));
    uq_problem::warn("crumbs", "[CRUMBS-002] couldn't tidy the history: …");
}
```

## Python

Copy `uq_diag.py` into your package. An app with a window, or a service:

```python
uq_diag.init("oysterav", VERSION)          # first thing in main(): logging goes to stderr
logging.getLogger(__name__).warning("[OYSTERAV-003] couldn't …: %s", exc)
```

A command-line tool whose stderr is for people calls `install_crash_hooks(program, version)` and
`problem(program, "[OYSTERAV-003] …")`. Uncaught exceptions are recorded in any thread; a crash
inside a library (a segfault in Qt or GTK) is written up when the app next starts, with Python's
own stack.

## Node and Electron

Copy `uq-diag.js`:

```js
const diag = require('./uq-diag').init('gutcheck', version);   // first thing in the entry file
diag.warn('[GUTCHECK-002] …');
diag.watchApp(app);                                            // Electron: windows that crash
```

## C++ (Qt 6)

Copy `uqdiag.h` and `uqdiag.cpp` into your sources:

```cpp
#include "uqdiag.h"

int main(int argc, char **argv)
{
    uqdiag::init("reelo", APP_VERSION);   // before QGuiApplication
    QGuiApplication app(argc, argv);
    // …
}
```

## Keeping copies in step

Don't edit the vendored files. List them in `uq/native.toml` with your codes and sources (see
[`native/README.md`](../README.md)) and run `scripts/check-uq-native.sh` in CI; `--sync UQ_DIR`
brings them up to date. It fails when

- a vendored file isn't exactly that release's;
- a code is logged but not listed, or listed but not logged;
- a warning or error has no code (from 1.1.0): Rust's `warn!`/`error!`, `qWarning`/`qCritical`,
  `console.warn`/`console.error` and Python's `log.warning`/`.error`/`.exception`/`.critical`.
  A function that only passes on what it was given has the comment `uq-diag: passed on` on that
  line or the one above.

Changing these files here: bump the version on the first line of all of them, run `./gen-check.sh`
and `../gen-check.sh`
and copy the new script into the apps along with the files. uQ's CI runs the tests in `test/` (a
real crash included) and fails when `check-uq-diag.sh` is out of date.

## Who uses it

Every app of uQ's, and Bindle: `ls /usr/share/uq/diag`, or `uqctl explain` for all their codes.
uq-core, uqlip and uqpad use the Rust file here in place.
