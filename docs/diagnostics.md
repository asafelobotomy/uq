# Problems, logs and crash reports

How uQ says what went wrong, so a problem can be found, explained and reported without reading
source code. Settings › Problems shows it to people; `uqctl log`, `uqctl explain`, `uqctl crashes`
and `uqctl report` show it in a terminal. Apps join in with [`native/uq-diag`](../native/uq-diag).

## Codes

Every warning and error uQ logs starts with a code in brackets: an area, a dash and three digits.

```
<4>uqd: [HYPR-003] getoption general:gaps_in: timed out after 2s
  WARN qml: uq[LAUNCH-001] launching org.example.Gone failed: no such app
```

The codes are listed once, in [`crates/uq-core/src/diag/codes.toml`](../crates/uq-core/src/diag/codes.toml),
each with a severity, a title, what it means and what to do, in plain words. `uqctl explain CODE`
prints one, `uqctl explain` lists them all. A code whose fix is on a Settings page names it
(`page = "displays"`), and its card on Settings › Problems then has an **Open …** button.

### Fixes

No problem leaves a person with words only. A code has at least one of these, or its `fix` says
that nothing needs doing or asks for a report (every card has **Copy report**); `diag_codes` and
`uqctl integrations check` hold uQ and apps to it.

- `restart` or `run`, with `button`: the fix itself. Settings › Problems, uqd's notifications and
  `uqctl fix CODE` run it (`uq_core::diag::fix`), as the person, without a shell, and only what an
  installed list says. `ask` is asked first; from a notification it opens Settings, which asks.
- `command`: to copy into a terminal, for what needs an administrator or a look first.
- `page`: a Settings page, uQ's or an app's.
- `notify`: uqd says it in a notification when it is logged, with those buttons. Once in six
  hours, or in ten minutes for an app that crashed or was closed.
- `auto`: uqd fixes it by itself, and says something only when it is back within six hours.

When a problem was fixed is kept in `~/.local/state/uq/problems-fixed.json`; it is off the page
until it is logged again. All the keys are in
[`native/uq-diag/README.md`](../native/uq-diag/README.md#codes).

| Area | Who logs it |
|---|---|
| `STATE` | saved settings, profiles, history and restore points |
| `THEME` | themes and the look files uQ writes for other apps |
| `HYPR` | Hyprland's config and socket |
| `DISPLAY` | screens and workspaces |
| `START` | startup apps, launcher files, environment |
| `INTEG` | other apps' window rules |
| `WATCH`, `DBUS`, `NOTIF` | uqd's file watches, change signals and notifications |
| `CLIP` | uqlip, the clipboard history |
| `PAD` | uqpad, game controllers and the on-screen keyboard |
| `HELPER` | the root helper behind Settings |
| `SHELL`, `WIN`, `BAR`, `LAUNCH`, `POWER`, `LOCK`, `QUICK`, `WIDGET` | the shell |
| `SETTINGS` | the Settings app |
| `DUPE`, `DRIVE` | uqd's looks for duplicate apps and failing drives |
| `CRASH` | crashes and crash reports; `CRASH-006` and `CRASH-007` come from systemd-coredump |
| `SYS` | nobody in uQ: what the computer itself logged ([below](#the-computers-own-problems)) |

Severity: **error** (something asked for, or a part of uQ, isn't working), **warn** (uQ worked
around it; it may need a look), **info** (worth knowing, not a fault). The severity is the code's,
whatever level the line was logged at, so the shell's lines (which Quickshell writes at one
level) sort like uqd's.

### Rules

- Rust: `tracing::warn!("[AREA-NNN] …")` and `tracing::error!("[AREA-NNN] …")`, code first.
- QML and JS: `console.warn("uq[AREA-NNN] …")` (Settings: `"uq-settings[AREA-NNN] …"`).
  `console.info` and `console.debug` need no code.
- A new kind of problem gets a new code in `codes.toml`, in its area's block, with the next number.
  Reuse a code only for the same problem seen from another place.
- A code never changes meaning once released. When nothing logs it any more, set `retired = true`;
  don't delete it or reuse its number.
- `cargo test -p uq-core --test diag_codes` fails on a warning or error without a known code and
  on a code nothing uses.

Apps use their own prefix (`BINDLE-003`, `REELO-010`) and install their list as
`/usr/share/uq/diag/<app>.toml` (kept in the app's repo as `uq/diag/<app>.toml`, which
`uqctl integrations check` checks); see [`native/uq-diag/README.md`](../native/uq-diag/README.md).
A line with a known code is found wherever it was logged: in an app's own unit or scope, in the
unit of something the bus started, in a system service (scdrd, xzramd), or under a syslog
identifier (`logger -t bindle`). An app that uQ started logs into uQ's unit (usually the
shell's); its coded lines are put down to the app by name. An app's `units` and `identifiers` are
what `uqctl log` also reads its lines *without* a code from.

A script error in uQ's own screens (`TypeError: …`, which Qt logs without a code) counts as
`SHELL-004` or `SETTINGS-004`.

## Where logs go

Everything goes to the systemd user journal, one unit per part:

| Unit | What |
|---|---|
| `uqd.service` | the session daemon |
| `uq-shell.service` | the shell (Quickshell) |
| `uq-lock.service` | the lock screen |
| `uqlip.service` | the clipboard history |
| `uqpad.service` | game controllers and the on-screen keyboard's typing |
| `uq-clear-voice.service` | background noise out of the microphone (Clear voice) |
| `uq-settings-helper.service` (system) | the root helper |

uQ's Rust programs (and apps using uq-diag) write `<p>program: message` under systemd: the
`<p>` is the syslog priority, which journald stores as the entry's `PRIORITY`. In a terminal they
write `WARN program: message`. `RUST_LOG` changes what is logged as before.

```sh
uqctl log                      # warnings and errors since this boot, with codes
uqctl log --since 2h --min info
uqctl log --only HYPR          # one area (or --only HYPR-003 for one code)
uqctl log --coded              # leave out Qt's and other libraries' lines
uqctl log --summary            # one line per problem: how often, first and last time, what to do
uqctl log --json
uqctl fix CLIP-002             # do what the Fix button does, or say what to do
```

When there are too many lines to read, it is the oldest that are left out.

## The computer's own problems

`uq_core::diag::system` puts what the kernel and systemd logged under codes, so a freeze or an app
that vanished has a reason on the same page:

| Code | From |
|---|---|
| `SYS-001` | a start of the computer whose journal ends without a shutdown |
| `SYS-002` | the same, when the last thing it did was go to sleep |
| `SYS-003` | an app closed because memory ran out (the kernel, earlyoom, systemd-oomd) |
| `SYS-004` … `SYS-008` | the kernel: graphics, drive, hardware, heat, a freeze |
| `SYS-009` | the kernel: sound data that came late (info, so only with `--min info`) |
| `SYS-010` | systemd: a service that kept stopping and isn't started any more |
| `CRASH-006`, `CRASH-007` | systemd-coredump: an app, or Hyprland |

App crashes leave out what isn't an app of yours crashing: programs being developed, a command
run in a terminal, crash helpers, and what falls over while the session ends. An app with a crash
report of its own is listed under Crashes only. The system's lines need a user who may read the
system journal (on Arch, one in `wheel`).

uqd follows the journal for these, app crashes and every code with `notify` or `auto`, and says so in a
notification (through Hyprland when it is the notification service that stopped). A crash is said
ten seconds later, so what falls over at logout isn't. The bar is started again for as long as it
stops, so uqd counts: five times in a minute is `SHELL-005`. A minute and a half after login it also says when the last start ended in `SYS-001` or `SYS-002`,
once for each time.

## Crashes

Two kinds are caught:

- **Quickshell crashes**: the shell, the lock screen, the login screen and other apps' Quickshell
  parts (noti-fi's notification daemon). Quickshell writes its own report to
  `~/.cache/quickshell/crashes/<run id>/` (`report.txt`, `log.qslog.log`); uQ reads its
  `Config Path` to tell which part it was.
- **Program crashes**: a panic, or an error nothing caught, in uqd, uqlip, uqctl, the settings helper or Settings, and any
  app built with uq-diag (Rust, C++, Python, Node and Electron). They leave `crash.json` in
  `~/.local/state/uq/crashes/<program>-<time>-<pid>/`.

uqd watches both folders. For each crash it hasn't seen it writes `report.md` into
`~/.local/state/uq/crashes/<id>/` (that file existing means "seen"), logs the crash under its code
(`CRASH-001` shell, `CRASH-002` lock or login screen, `CRASH-003` another app's Quickshell part,
`CRASH-004` a program), and, if the crash is less than six hours old, shows a notification that
points to Settings › Problems. Several crashes at once give two notifications at most.

```sh
uqctl crashes                       # newest first: code, id, what crashed, why and where
uqctl report --crash latest         # the newest crash's report; prints its path
uqctl report                        # a report on now, for a problem that isn't a crash
uqctl report --app oysterav         # about one app: its last week, whichever app it is
uqctl report --stdout | wl-copy     # straight to the clipboard
uqctl crashes dismiss <id>          # hide it from Settings › Problems (files stay)
```

### Apps installed more than once

`uq_core::dupe_apps` finds apps installed from two or more stacks: pacman (the repos and the AUR
count as one, since pacman keeps those from clashing), Flatpak (system and user), Snap and
AppImages (launchers in `~/.local/share/applications` that start one, and files in
`~/Applications`, `~/AppImages`, `~/Apps`, `~/.local/bin`, `~/bin`) and apps exported from a
Distrobox container (launchers whose `Exec` is `distrobox-enter -n BOX -- …`, such as bindaru's
`uq-ubuntu` and `uq-fedora` boxes for .deb and .rpm apps). Copies are matched on their
name, the last part of their id, their window class and their program, cut to letters and
digits; common words (`desktop`, `app`, `gui`…) never match. Only files are read, plus
`pacman -Qmq` for which packages came from the AUR. Flathub's "verified" mark comes from the
catalogue Flatpak keeps (`appstream/flathub/*/active/appstream.xml`).

The copy to keep scores: newest version 3 (when versions differ); Arch's repos 3, a verified
Flathub app 3, another Flathub app 2, another Flatpak remote, the Snap Store or the AUR 1, an
AppImage or an app in a container 0; a sandbox 1; one of uQ's own apps as a package 4. Ties go to the repos, then
Flatpak, the AUR, Snap, AppImage, container.

uqd looks 90 seconds after login and after every change to the application folders, and
announces each new group once (`~/.local/state/uq/duplicate-apps.json` keeps what was announced
and what the person set aside with **Keep all**). Settings › Problems lists the groups; Remove…
hands a package to bindaru, uninstalls a Flatpak (`flatpak uninstall`, data kept), or moves an
AppImage and its launchers to the Trash. Snaps need root, so the page shows the command.

```sh
uqctl duplicates          # each app, the copy to keep and why
uqctl duplicates --json   # the same for scripts; --all includes the ones kept on purpose
```

### Drives that are failing

`uq_core::drive_health` reads what each drive reports about itself (SMART) from UDisks2 on the
system bus, so it needs neither root nor smartmontools. A drive's own "passed" isn't trusted
alone: drives with over a thousand unreadable sectors still pass.

| Verdict | When |
|---|---|
| Failing | the drive says so; an NVMe drive is out of spare space, unreliable or read-only; a hard disk has 100 or more bad sectors |
| Needs a look | any bad sector, reads that failed (NVMe), a failed self-test, a reading past the maker's limit, 100% of its rated life used, or outside its safe temperature |
| Not known | it doesn't report (most USB sticks), reporting is off, or it hasn't reported yet |

uqd looks two minutes after login and then every hour, without waking a sleeping disk or asking
for a password. Each problem is announced once, and again when its count grows
(`~/.local/state/uq/drive-health.json` keeps what was said); a failing drive's notification is
critical and stays until it is dismissed. Without the optional udisks2 package uqd says nothing
and Settings › Problems › Drive health names the package to install.

```sh
uqctl drives           # each drive, what it reports and what to do
uqctl drives --check   # have every drive look again first; --json for scripts
```

### The report

One Markdown file, made to be pasted into an issue or handed to someone helping:

- what crashed, the signal or panic message, and the first telling frames of the stack;
- the versions of uQ, Hyprland, Quickshell, Qt, Mesa or NVIDIA and uQ's apps, the
  kernel and the distribution, and the GPUs;
- the session: the screens, the theme and variant, the active profile, how much of `user.lua`
  is your own, and which apps add Settings pages or window rules;
- the warnings and errors logged in the 15 minutes before (grouped, with codes),
  and the background services that are stopped;
- the last ten setting changes;
- the last 150 lines the crashed part logged (Quickshell's own log, decoded with `qs log`), its
  backtrace, Quickshell's report, and uQ's journal around the crash.

**About one app** (`uqctl report --app NAME`, by its name, its code prefix or its program): what
each code it logged in the last week means, its last five crashes with the newest's backtrace, the
versions it stands on and its own journal. It works for every app that installs a code list.

**Taken out before it is saved:** window titles (in Hyprland's events and Quickshell's lines), the
home folder (shown as `~`), the user and computer names, e-mail addresses, IP and MAC addresses.
App classes, workspace numbers and uQ's own paths stay. `uqctl report --no-redact` keeps
everything, for your own debugging; it is never the saved crash report.

## Settings › Problems

Under System. Crashes first, the same crash once with how often it happened, each with **Copy
report** (needs `wl-clipboard`; without it the error says where the report was saved), **Open** and
**Dismiss** (**Dismiss all** for every one), and a **Copy a report** button for problems that
aren't crashes. Then **Stopped services**: what `systemctl --failed` lists, yours and the
computer's, without apps and without what stopped as the last session ended; **Start again**
starts one (the computer's ask for a password).

Then one card per warning or error in the last hour, day or week: its title, code, which part
logged it, how often and when, what it means and what to do, the logged line itself, and a button
that fixes it, a command to copy, one to the Settings page that helps, and **Copy report** about
the app it belongs to. **Hide** leaves a problem off the page, also when it happens
again (a stopped service only until it stops again); the page says how many are hidden and lists
them on request (`~/.local/state/uq/problems-hidden.json`). Lines without a code (Qt's, other
libraries') are counted, not listed.

## Code map

| | |
|---|---|
| `crates/uq-core/src/diag/` | the registry (`mod.rs`, `codes.toml`), journal reading, the computer's own problems (`system`), stopped services, crash finding, the report and redaction |
| `native/uq-diag/uq_diag.rs` | the log format and panic hook; uq-core and uqlip use it in place, apps vendor it |
| `native/uq-diag/uqdiag.{h,cpp}`, `uq_diag.py`, `uq-diag.js`, `uq_problem.rs` | the same for Qt 6 C++, Python, Node and Electron, and Rust without tracing |
| `native/check-uq-native.sh` | every app's CI: its copies are current, its codes and its list agree, every warning has a code |
| `crates/uqd/src/crashes.rs` | the crash watch, reports and notifications |
| `crates/uq-core/src/diag/fix.rs` | what a code's fix may be, running it, and what was fixed |
| `crates/uqd/src/computer_watch.rs` | follows the journal: what is said, and what uqd fixes by itself |
| `crates/uqd/src/notify.rs`, `notify/acts.rs` | uqd's notifications and what their buttons do |
| `crates/uqctl/src/diag_cmd.rs` | `uqctl log`, `explain`, `crashes`, `report`; `fix_cmd.rs`: `uqctl fix` |
| `apps/uq-settings/src/pages/problems.rs` and `problems/`, `qml/pages/ProblemsPage.qml` and `problems/` | the Problems page |
| `crates/uq-core/tests/diag_codes.rs` | every warning has a known code; every code is used |
