# uQ

A themeable Hyprland desktop: stock Hyprland (pinned), system-wide theming, per-workspace layouts,
a Quickshell shell, a Settings app, its own login screen, and pages and launcher actions from the
apps that integrate with it. See the
[design spec](docs/superpowers/specs/2026-11-08-uq-desktop-design.md) and the
[road to 1.0](docs/superpowers/plans/2026-11-09-uq-road-to-1.0.md).

uQ is a pre-release: v0.3.0-rc.2 holds all five phases of the design, Settings slices A to G
included (see [CHANGELOG.md](CHANGELOG.md)). What it gives you:

- **`uqd`**: a session daemon that owns the theme, the dark/light schedule, per-workspace
  layouts and every setting, writes `~/.config/hypr/uq/generated.lua` and the rendered theme
  files, records history and restore points, and serves `org.uq.Desktop1` on the session bus.
- **`uqctl`**: the command-line client.
- **The shell** (Quickshell): bar, look=see>do_ launcher, quick settings, notifications, OSD, lock
  and idle.
- **`uq-settings`**: the Settings app (below), with pages other apps can add.
- **A login screen** for greetd (see [docs/greeter.md](docs/greeter.md)), and a first-login
  Welcome.
- **Seven themes, each dark and light**: Gruvbox, Dracula, Matcha, Forest, Graphite, Rosewood,
  Velvet, plus your own. Every pair of text and background colours meets WCAG AA contrast.
- **Six window layouts**, chosen per workspace and kept across reloads and reboots: `SUPER+ALT+D`
  dwindle, `SUPER+ALT+M` master, `SUPER+ALT+S` scrolling, `SUPER+ALT+O` monocle (one window at a
  time), `SUPER+ALT+G` grid and `SUPER+ALT+C` columns. The same shortcuts work in all of them:
  `SUPER` + arrows moves focus, with `SHIFT` it moves the window, with `CTRL` it makes the window
  narrower or wider, and `SUPER+V` floats it in the middle of the screen.
- **An overview of every workspace**: `SUPER+Tab` shows each workspace with live pictures of its
  windows. Click or press Enter to go to one, type to find one, drag it (or press Ctrl and a number)
  to move it to another workspace, `Ctrl+W` to close it. `Alt+Tab` and the bar's tabs show the same
  pictures; Settings › Shell turns them off. `SUPER+D` shows the desktop and brings you back, and
  ``Alt+` `` goes through the windows of one app.
- **Every shortcut on one card**: `SUPER+/`.

## Install (Arch, Manjaro)

`yay -S uq` (or `paru -S uq`) installs the latest release from the AUR, and pulls in
`uq-hyprland-pin`. To run what is on `main` instead, install from a checkout (builds HEAD;
uncommitted changes are not included):

```bash
scripts/build-local-pkg.sh --package uq-hyprland-pin -si
scripts/build-local-pkg.sh -si
uqctl setup
```

`build-local-pkg.sh` passes its other arguments to `makepkg` and leaves the packages in
`target/pkg/`. Releases and the AUR update are described in [docs/releasing.md](docs/releasing.md);
the changes in each release are in [CHANGELOG.md](CHANGELOG.md).

`uqctl setup` writes `~/.config/hypr/hyprland.lua`. With `--apps` it also writes the GTK, qt6ct,
kitty, foot and alacritty files that load uQ's theme; those apply in every desktop you use, not
only Hyprland, so they are opt-in. It never overwrites a file you already have; it prints the line
to add instead. Then log in to Hyprland. uqd starts with the Hyprland session and stops when it
ends.

In a uQ session, **Settings › Appearance › Other apps › Theme other apps** (on by default) keeps
Qt, KDE, GTK, libadwaita and Flatpak apps on uQ's colours, fonts, icons, widget style and corner
radius. At every login and theme change uqd creates the missing files and puts its own keys back
into `qt6ct.conf`, `kdeglobals` and GTK's `gtk.css` if another app rewrote them
(the qt6ct app, KDE's colour settings), keeping a copy of the file as it was next to it
(`.before-uq`, then `.before-uq.last`). Switch it off to leave those files alone.

Installers (bindle offers uQ as its desktop) can run `uqctl setup` unattended, as the user who
will log in (for example `runuser -l <user> -c 'uqctl setup --json'`). Running it again changes
nothing. The result is in the exit code, and `--json` prints it as one object on stdout:

| Exit | Meaning |
|---|---|
| 0 | uQ's `hyprland.lua` is in place (written now, or already there) |
| 1 | error: uQ's `base.lua` is missing (the package isn't installed), or a file couldn't be written |
| 2 | refused: run as root, which would set up root's account instead of the user's |
| 3 | the user's own `hyprland.lua` was kept; the session isn't uQ until they add the stub lines |

Theme files kept by `--apps` are reported but never change the exit code.

You don't have to run `uqctl setup` yourself: the package adds a **uQ** session to your display
manager, and its first login runs setup for you. uQ also has its own login screen for greetd:
`run0 pacman -S greetd && run0 uqctl greeter enable` (see [docs/greeter.md](docs/greeter.md)).

Hyprland is pinned to **0.56.2–0.57.x** (`uq-hyprland-pin`): Manjaro ships 0.56.2 and Arch
0.57.1 as of 2026-11-08. The Lua API uQ uses is identical in the 0.56.2 and 0.57 sources; CI runs
`Hyprland --verify-config` on every theme against Arch's current release.

## ROM and retro-platform files

The package ships file types and icons for game ROMs and disc images (`packaging/mime/`), so Dolphin, other file managers and `xdg-open` show "Super Nintendo ROM", "Wii disc image" and so on with a platform icon instead of a generic one. It reuses freedesktop's existing types (`application/x-nes-rom`, `application/x-gba-rom`, ...) and adds the ones they lack. Plain `.iso`, `.bin` and `.rom` files stay generic: the name doesn't say which platform they are for. Edit `scripts/gen-rom-mime.py` and rerun it to add a platform.

## Use

```bash
uqctl theme list
uqctl theme set rosewood light
uqctl layout set 2 scrolling
uqctl schedule fixed 07:00 19:00   # or: uqctl schedule sun 51.5 -0.13, or: uqctl schedule off
```

Shell settings (all go through `uqd`; values are validated there):

```bash
uqctl pin add org.mozilla.firefox      # also: pin rm <id>, pin list
uqctl weather set "Paris" [--pick 2]   # geocodes, prints the top 5, stores one; weather off
uqctl idle set lock 300                # dim | lock | screen-off | suspend | locked-screen-off; secs or off
uqctl wallpaper set -- ~/Pictures/sea.jpg  # [--output DP-1] [--fit fill|fit|center|tile|span]; wallpaper get
uqctl wallpaper preset time-of-day         # seasons, seasons-south, light-dark, none; wallpaper rules, wallpaper collection
uqctl notif backend builtin            # auto | notifi | builtin | swaync | mako | dunst
uqctl privacy public-ip on             # or: privacy launches off
uqctl mouse speed -0.3                 # -1..1; also: accel default|adaptive|flat,
                                       # natural-scroll on|off, left-handed on|off,
                                       # scroll-factor 0.1..10, show
uqctl launches clear
```

History and restore points (uqd records every change, who made it, and what it was before):

```bash
uqctl history [--limit 20]             # id, time, origin (settings, uqctl, shell, ...), summary
uqctl undo [<id>] [--force]            # no id: the newest change; --force if it changed again since
uqctl restore list                     # also: restore save <name>, restore delete <id>
uqctl restore <id>                     # bring back every setting as it was; to go back,
                                       # restore the newest auto:before_restore point it saved
uqctl reset [--yes]                    # every setting back to uQ's defaults (auto:before_reset first)
uqctl backup save <file>               # every setting to a file, to keep or take to another computer
uqctl backup restore <file>            # bring a saved file back (auto:before_backup first)
```

Profiles (a named set of settings you turn on together; see the Profiles page below):

```bash
uqctl profile list                     # id, name, number of settings; * marks the one that's on
uqctl profile apply <id>               # turn a profile on
uqctl profile off                      # Back to normal
uqctl profile next                     # normal -> each profile in list order -> normal
uqctl profile export <id> [file]       # write the profile's TOML (to the screen without a file)
uqctl profile import <file> [--replace] # add a profile from a file; --replace swaps one with the same id
uqctl profile delete <id>              # a profile that is on can't be deleted
```

The shell runs as `uq-shell.service` (Quickshell, started with the session). `SUPER+CTRL+L`
restarts the lock surface (`uq-lock.service`, else `hyprlock`) if it ever dies.

### Settings

`uqctl settings` (or **Settings…** at the bottom of quick settings) opens `uq-settings`: Appearance
(fonts, cursor, icons, uQ's or Qt's own style for Qt apps) and Wallpaper (per monitor, slideshow, fallback
colour), Look and layouts (gaps, borders, rounding, blur, shadow, dimming of unfocused windows,
wobbly windows, animations with their speed and style, default layout, per-workspace rules,
dwindle/master/scrolling options) and Shell (islands on or off,
24-hour clock, launcher providers on/off and order, terminal for `Terminal=true` apps, idle,
notification and privacy settings), Displays (arrangement, mode, scale, rotation, mirroring, VRR)
and Input (keyboard layouts and switch combo, repeat, mouse, touchpad, per-device settings).
It also has Sound, Bluetooth, Printers and Network, Power, Users, Login screen, Date and time (with
the bar's 12/24-hour clock and UK or US dates), Region (with Celsius or Fahrenheit for uQ's
temperatures), Default apps and About, and the pages described below (Profiles, Window rules, History, Keyboard
shortcuts, Startup, Apps and scaling).
Animations, monitor lines and keyboard layouts now come from `generated.lua`, so an
`hl.animation` or `hl.monitor` line in `user.lua` still wins. A display change applies at once
and asks to be kept; if you don't keep it within 15 seconds, the old layout comes back. `uqctl settings look` (or `wallpaper`, `shell`,
...) opens a page directly, and a second call raises the same window. Run `uqctl setup --apps`
once to hook Qt apps up to uQ's Qt style (`native/uq-qstyle`). Other packages can add a page under Apps by
installing `/usr/share/uq/settings/pages/<id>/page.toml` with a QML file. Settings are also
available over D-Bus as `GetSection` / `SetSection` on `uqd`. Every write method there
(`SetSection`, `SetSetting`, `SetTheme`, `SetLayout`, `SetSchedule`) takes a last `origin` string
that the history records; `""` records as unknown.
Themes use `ListThemeInfo()` (JSON with names, which are yours, and any folders skipped),
`ExportTheme(id, with_look)` (the `.uqtheme` text), `ImportTheme(text, replace, with_look,
origin)` (returns the id; `Conflict` if it exists and `replace` is false), `DeleteTheme(id,
origin)` (JSON `{switched, profiles}`) and a `ThemesChanged` signal.
Profiles use `ListProfiles` (JSON), `GetProfile(id)` (the TOML text), `SetProfile(toml, replace)`
(returns the id; `Conflict` if it exists and `replace` is false), `DeleteProfile(id)`,
`ApplyProfile(id)` and `ProfileOff()` (both return a JSON report), and a `ProfileChanged(id)`
signal, sent when the profile that's on or the list of profiles changes (`""` for none).
Keyboard shortcuts use `GetSection("keybinds")` / `SetSection("keybinds", json, origin)` and the
`SectionChanged` signal. `ListBinds()` returns uQ's shortcuts with your changes, your own, the
marked `user.lua` binds and the key and action lists (JSON); `PauseShortcuts()` and
`ResumeShortcuts()` pause and resume them for key capture (at most 15 s).
Window rules use `GetSection("rules")` / `SetSection("rules", json, origin)`, like any section,
and so do startup apps (`"autostart"`), environment variables (`"env"`) and Apps and scaling
(`"compat"`); there is no separate write call for them. `ListAutostart()` returns each startup
app's status as JSON, `RunAutostart(id)` and `StopAutostart(id)` start or stop one app now,
`ShellReady()` is what the bridge calls once the shell has sent its first
request (so uqd knows when to start the login apps), and `AutostartChanged` is the signal sent
when a status changes.
Displays use `GetSection("monitors")` / `SetSection("monitors", json, origin)` for everything but
the layout (main display, bar, saved arrangements, workspace planner); the layout still changes
only through `ApplyMonitors`. `RememberMonitors(name, origin)` saves an arrangement for the
screens that are connected and returns its id. `ListOutputs()` also carries `roles` (the main
display and which screens get a bar) and `arrangement` (`id`, `name`, `applied`, `failed`).
Gestures and the swipe options are part of `GetSection("input")` / `SetSection("input", ...)`.
`PickWindow()` asks the shell to let you click a window and returns only that window's details
(JSON with a `status`), `PickDone(token, outcome)` is what the shell calls back with, `ListWindows()`
returns the open windows' details (no addresses or process ids), and `PickRequested(token)` is the
signal that tells the shell to start.

#### Displays

Besides the layout, the Displays page keeps **saved arrangements**. After you keep a change it
offers **Remember for these screens** (or **Update**, when the set already has one). An
arrangement is matched by the make, model and serial of every connected screen, never by port,
so swapping cables doesn't matter. There is one per set of screens. When screens are plugged in
or out, uQ switches to the arrangement for the new set within about 2 seconds, with no prompt
and no 15 second revert. **Switch arrangements when screens change** turns that off. A switch
isn't recorded in History; Remember, Forget and the other choices on the page are, and each can
be undone. An arrangement that can't be used leaves the layout alone and shows one
notification.

**Main display** is the screen where notifications, the volume and brightness pop-ups and
look=see>do_ open, where the session starts, and, when `xrandr` is installed (optional,
`xorg-xrandr`), the X11 primary. It does nothing until you choose one; until then those follow
the focused screen. Menus opened from a bar stay on that bar's screen. **Show the bar on** picks
all screens, the main one or the ones you tick; a bar always shows somewhere. **Workspaces
across screens** puts workspaces 1 to N on screens one after another, in turn, or by hand
(Choose for each), shows a preview, and **Move workspaces back when a screen returns** (on by
default) sends them home when the screen comes back. A rule of your own on the Rules page for
the same workspace wins, field by field. Undo in History puts back a whole list of arrangements
or plan at once.

#### Input

The Input page lists **touchpad gestures**: fingers (3 to 5), direction (sideways, up, down,
left, right, pinch in, pinch out), what it does, and an optional held key. uQ ships two:
three fingers sideways switches workspace, and four fingers up opens look=see>do_. Turn either off
with its switch, or use **Back to uQ's gestures** to restore the list. Two gestures that use the
same fingers and key conflict when their directions are equal or one covers the other (sideways
covers left and right, up and down are covered by vertical), because Hyprland refuses the second
one; the editor says which two clash and won't save. The swipe options (distance, reverse, make a
new workspace past the last, cancel ratio) apply at once. A gesture in `user.lua` that overlaps
one of uQ's makes Hyprland refuse the whole config, so every later uQ change then fails with
Hyprland's own message; uQ never edits `user.lua`, and the page shows the line and offers to open
it.

#### Wallpaper

A wallpaper entry for **All displays** can use **Span across displays**: one image is drawn over
the screens at their real positions, and each screen shows its part. Screens with their own
entry are left out. A folder slideshow changes slide on every screen together.

**Collection** shows uQ's own wallpapers (the optional `uq-wallpapers` package: 46 CC0 photos and
paintings sized for 4K, in folders for morning, day, evening, night, the four seasons, landscapes,
sea and lakes, cities, leaves and flowers, and paintings). Click one to use it, or use a whole
collection as a slideshow. Credits are in `/usr/share/uq/wallpapers/CREDITS.md`.

**Changes** sets how a slideshow moves on: shuffle, on a timer (or not), and also at each login,
after waking from sleep or when the screen locks. Its **Rules** show another picture or folder at a
time of day, on dates (25 Dec, or 1 Dec to 28 Feb), on days of the week, or while the theme is dark
or light, the computer is on battery or plugged in, or Do not disturb is on; every condition in a
rule must hold, and the first rule that fits wins. Ready-made sets over the collection: Time of
day, Seasons (and for the southern half of the world), and Light and dark.

#### Profiles page

A profile is a named set of settings you turn on together, such as Gaming or Presentation. It
holds only the settings you put in it, and only those change when it's on. It can hold settings
from Look and layouts, Appearance (including the theme, light or dark, and fonts), Shell and
Wallpaper, and one power mode (Power saver, Balanced or Performance). Only one profile is on at a
time. A profile can turn window rules and panel rules on and off (see the Window rules page
below) and keyboard shortcuts on and off (see the Keyboard shortcuts page below).

The **Automatic** tab turns a profile on by itself, holds notifications back (Do not disturb, or
one of noti-fi's focus modes), or both: while a game is open, on the battery or below a level,
with a screen connected, on days and between times you choose. Everything a rule asks must be true
at once, and the first rule in the list that applies is used. When it ends, what was on before
comes back; a change you make by hand meanwhile stays until the rule has ended. uqd watches only
what the rules need, and keeps what to put back in `~/.local/state/uq/auto-profiles.json`.

**New profile** starts from the settings you changed lately, or from the current settings of the
pages you tick; **Add settings** adds more later, each with the value it has now. The app can't
add a power mode; to set one, export the profile, add `[power]` and `profile = "performance"`
(or `"balanced"`, `"power-saver"`) to the file, and import it with `--replace`. You can remove it
in the app again. Editing a profile that's on takes effect the next time you turn it on.

Turning a profile on first saves a restore point named "Before the Gaming profile", then applies
the whole profile in one step. Rows on the other pages say "From the Gaming profile" while it
holds their value, and History lists the changes "from the Gaming profile". Power mode goes
through the system's power service; if there isn't one, or it refuses or doesn't answer within
3 seconds, everything else still applies and a notice says "Power mode wasn't changed".

**Back to normal** puts back each setting the profile changed, but only if it still has the value
the profile gave it. A setting you changed by hand since stays as you set it, and the message
names it, such as "Gaps between windows". Turning on a second profile while one is on does the
same, then applies the second in one step. While a profile that sets light or dark is on, the
light/dark schedule doesn't switch it; the schedule carries on after Back to normal. Restoring a
restore point ends the profile that's on and, like Back to normal, puts its power mode back. A
profile that's on stays on after uqd restarts.

A profile can also turn window and panel rules on or off, and nothing more: it can't add, change
or delete a rule. It names each rule by the id uQ gave it (`[rules]` then `"r-7f2c" = false`),
and those ids are different on every computer. A profile you bring from another computer usually
finds none of its rules, so it skips them and says "1 rule in this profile isn't on this computer,
so it was left out." (the lines stay in the file). **Back to normal** switches a rule back only if
it still has the value the profile gave it, so a switch you flipped by hand is kept and named.
Workspace rules have no on/off switch and can't be in a profile, and keyboard shortcuts still
can't be either.

A profile can also hold environment variables (set one, or remove it while the profile is on), the
five switches of Apps and scaling, a fix's **Run on** and **Size**, and the on/off switch and delay
of a startup app that already exists on the computer (see the Startup and Apps and scaling pages
below). It can't add a startup app or command, launch options, a fix's own variables or a launcher
file, and it never turns on "Also when started from other launchers". It never removes a fix that
also works in other launchers; those lines are left out with a notice. A startup app the profile
names but this computer doesn't have is left out the same way. Startup changes take effect at the
next login: nothing starts or stops when you turn a profile on, and apps that are already open
keep their environment.

Switch from the quick-settings **Profile** row (it shows only when you have profiles; **Normal**
is Back to normal), from the page, or with `uqctl profile`. To switch with a key, set **Switch to
the next profile** on the Keyboard shortcuts page.

A profile can also turn keyboard shortcuts on and off, and nothing more: it names each shortcut by
its id (`[keybinds]` then `"uq.close" = false`, or `"k-3f9c" = true` for one of your own). It
can't set keys, add a shortcut or carry a command, and import refuses anything else with a plain
message. A shortcut of yours that is not on this computer is left out with a notice. A profile that
would make two shortcuts share keys is refused as a whole; **Back to normal** leaves a shortcut off
if turning it on would now clash, and names the shortcut it clashes with.

**Export** and `uqctl profile export` write a TOML file with a header comment and `format = 1`
(`id`, `name`, optional `icon`, then the settings as tables). **Import** checks every setting
and refuses a file that is over 64 KiB, isn't text, has an unknown setting or a value out of
range, or has a `[keybinds]` entry that isn't a shortcut switch, with a plain
message and nothing saved. Turning on a profile whose theme has since been uninstalled is refused and changes nothing; if the theme you used before a profile has been uninstalled since, Back to normal uses uQ's default theme and says so. Importing saves no restore point, since no setting changes. Manual
checks are in [docs/notes/settings-slice-b-live-check.md](docs/notes/settings-slice-b-live-check.md).

#### Keyboard shortcuts page

Every shortcut uQ sets up is listed here by what it does, with its keys, grouped as Apps and
desktop, Windows, Workspaces, Sound and brightness, Media, and Profiles. The defaults:
Open a terminal (Super + Return), Show or hide the drop-down terminal (F12, kyko), Close the window (Super + Q), Float or tile the window
(Super + V), Log out (Super + Shift + M), Open look=see>do_ (Super + Space), Open look=see>do_ for emoji (Super + period; it needs the shell's emoji shortcut, which comes with the emoji picker), Open the calculator (Calculator key), Open the clipboard history (Super + Shift + V), Open the app menu
(tap Super), Open quick settings (Super + A), Open notifications (Super + N), Lock the screen
(Super + L), Open the power menu (Super + Escape), the six layouts (Super + Alt + D, M, S, O, G and C),
focus with Super + the arrows, workspaces 1 to 10 with Super + the number (Shift moves the
window), the scratchpad (Super + S, Shift moves), Super + the wheel for the next and previous
workspace, Super + left and right mouse buttons to move and resize, and the volume, microphone,
brightness and media keys. **Switch to the next profile** has no keys until you give it some.

**Change** a shortcut's keys, turn it **off**, **Reset** it to its default, or **Put all back**
for every change at once (your own shortcuts are kept). **Add a shortcut** makes one of your own,
with an action: a uQ panel, a window or workspace action, a layout, **Start an app** (the app
starts through `uqctl launch`, so its Apps and scaling fix applies) or **Run a command**. A command
runs in its own systemd scope, so it doesn't die with uqd and its quotes are kept as typed. Two
options, "Also over the lock screen" and "Repeat while held", are offered only for actions
where they make sense (volume and brightness, for example). The lock recovery shortcut
(Super + Ctrl + L) can be given other keys but can't be turned off.

Two shortcuts on the same keys are refused, naming both: the editor says so before you save, and
uqd refuses the same write over D-Bus. A shortcut in `user.lua` that you mark with a trailing
`-- uq:bind Name` comment is listed read-only, and a clash with it only warns. Unmarked binds in
`user.lua` are not shown, and a `hl.unbind` there shows as "Overridden in user.lua, line N".

**Press the keys…** in the shortcut editor listens for the new keys: while it waits, uQ's shortcuts are paused for at most
15 seconds, so Super + Space can be pressed without opening look=see>do_. `uqctl keys list` prints
every shortcut and `uqctl keys reset <id>` or `--all` puts changes back. `base.lua` keeps a
fallback copy of the defaults, so the shortcuts still work if `generated.lua` is missing. Manual
checks are in [docs/notes/settings-slice4-live-check.md](docs/notes/settings-slice4-live-check.md).

#### Window rules page

A window rule says "when a window looks like this, do that". A rule can match a window by App ID,
window title, the App ID or title it had when it opened, its tag, whether it is an older X11 app,
floating, fullscreen or pinned, whether it is a dialog, and the workspace it is on. It can then
make it float or tile, go fullscreen or maximized, open on a workspace (quietly, if you like) or a
monitor, take a size or position, be centered or pinned, or not take focus when it opens; and set
opacity, blur, shadow, animation, rounding, border size, whether it keeps the screen awake, a
keep-aspect-ratio hint, and a tag. Effects that decide where or how a window opens only apply to
windows opened afterwards, so after saving the page says "Close and reopen Pavucontrol to apply."
and names the matching windows that are open. The rest apply at once.

**Pick a window** hides the app and lets you click any window; the editor then fills in its App ID
(Esc cancels, and the app comes back whatever happens). **Matches now** lists the open windows a
rule would catch, as you type; it is a close guide, not a promise, because Hyprland's matching can
differ a little for non-English text. **Why does this window…?** lets you pick a window and lists
the uQ rules that match it, in order. Five templates start a rule for you: float an app's
dialogs, open an app on a workspace, no blur for an app, picture-in-picture floats and stays on
top, and keep the screen awake while an app is fullscreen. **Panel rules** do the same for the
bar, notifications and launchers (blur, transparency cut-off, animation), and **Workspace rules**
set a monitor, gaps, border size, whether a workspace stays when empty, and whether it is the
default. They join each workspace's layout from the Look and layouts page, so each workspace still
becomes one rule for Hyprland, and changing a layout never touches these fields or the reverse.

Limits: 200 window rules, 50 panel rules, 64 workspace rules, names up to 100 characters and
patterns up to 256. Later rules win, as in Hyprland, so order matters. Patterns must match the
whole text; ones Hyprland can't use are refused with a plain message before anything is saved.
Every change goes through History, so **Undo** and **Restore** work. Undo puts back the whole list
the change was in (window rules, panel rules or workspace rules) as it was before, so undoing an
old change also undoes later changes to other rules in the same list, and the app asks first.
A profile can turn a window or panel rule on and off (see Profiles above).

uQ never writes `user.lua`. Each uQ rule is given the name `uq:<id>`, so a line in `user.lua`
can change or turn off one of them (the id is shown under "Advanced details" in the editor):

```lua
hl.window_rule({ name = "uq:r-7f2c", enabled = false })
```

The page then shows that rule as overridden in `user.lua`, with a button that opens the file. A
line that is only a `--` comment doesn't count. Rules written in `user.lua` itself aren't listed
on the page. Manual checks are in
[docs/notes/settings-slice-c-live-check.md](docs/notes/settings-slice-c-live-check.md).

#### Startup page

**Startup** (under System) lists the apps that start when you log in, and the environment
variables every app gets. It reads the XDG autostart folders: `~/.config/autostart` and each
`autostart` folder in `XDG_CONFIG_DIRS` (usually `/etc/xdg/autostart`); a file in your folder
replaces a system file with the same name. Each row says where the app came from and why it
won't start if it won't (hidden, not for this desktop, not installed, needs a terminal, or its
command can't be read).

Turning off an app whose file is in your own folder (and not in a system folder) moves the file
to `~/.local/share/uq/autostart-off`, and turning it on moves it back. So an app's own "start at
login" switch (emobie, uQbit, appOFholding, oysterAV, or an app that asked through the Background
portal) always agrees with the page, and whichever you changed last decides. A system entry is
turned off with a hidden copy in your folder, as before.

uQ's login runner starts the apps once per session, after the shell is up (or 20 seconds after
uqd starts if it never hears from the shell). Each app starts in its own scope under `app.slice`
and its output goes to the journal under `uq-autostart-<id>`, so restarting uqd never stops an
app, and a uqd that restarts in the same session starts nothing new. A row's status is one of:
**Starts next time you log in** (turned on since this login), **Waiting** (with its delay),
**Running**, **Started, then finished**, **Failed** (with the exit code and the last lines of its
output), **Not started** (with the reason), **Off** or **Off in uQ**, or **Started earlier;
finished** for an app a previous uqd started that has since ended. A **Start delay** of up to 600
seconds makes an app wait after the shell is ready.

**Start hidden** (the minimise button on each row) opens the app out of the way. When its window
opens, uQ looks for the app's icon in the system tray: an app that has one goes to the tray (its
window is closed, which is what a tray app does with its window), and an app without one is
minimised to its tab on the bar, from where it can be restored. Only windows of the app uQ started
are touched, for up to a minute after it starts (and a few seconds after its first window, for
apps that show a splash screen first). The row then says **Running, hidden in the tray** or
**Running, minimised**. An app that quits when its window is closed can't be sent to the tray this
way; leave it on a normal start.

Apps that have their own way to start hidden are asked to use it as well (Steam, Discord, Telegram,
Signal, Element, Slack, Nextcloud, Syncthing GTK and 1Password): uQ adds the app's own option
(for example `-silent` for Steam) to the command, and the window watcher still covers anything it
leaves open. Two options above the list apply to every app: **Space out the starts** starts them
one after another, a few seconds apart (an app's own delay still counts), and **Try again if an app
fails** starts an app that failed at login once more, ten seconds later (the row says so). Each row
says how long after login the app started, and **Run now** / **Stop now** starts or stops it
without logging out. A profile can carry Start hidden for an app too.

Turn an app off with its switch. For a system entry, uQ writes a copy in `~/.config/autostart`
with `Hidden=true` and `X-uQ-Autostart=true`; turning it on deletes that copy. uQ never edits a
file of your own there: turning one off is kept in uQ's settings only, and the row says "Off in
uQ". **Add an app or command** adds an installed app, or a command you type. A command is split
into its words, the way a desktop file's `Exec` is, and run directly, with no shell: no pipes,
no `$VAR`, no `&&`. At most 50 apps can be added.

**Apps that ask to start at login.** Flatpak apps, and apps that ask through the desktop portal,
turn on their own "start at login" with the Background portal (`RequestBackground`).
xdg-desktop-portal only offers that portal when a backend implements
`org.freedesktop.impl.portal.Background`, and neither the Hyprland nor the GTK backend does, so
uqd is that backend (`org.freedesktop.impl.portal.desktop.uqd`, chosen in `uq-portals.conf`).
xdg-desktop-portal then writes the app's file into `~/.config/autostart` (with
`X-XDP-Autostart`), and its row says **The app asked to start at login**. It is started like
any other entry, with its icon from the app's own desktop file; a request that carried no
command starts the app the way its own desktop file does (or by D-Bus activation when it says
so). Turning it off is kept in uQ's settings, so it stays off when the app asks again. uqd also
tells xdg-desktop-portal which apps have a window open (from Hyprland's windows), and the first
time a Flatpak app keeps running with no window it is allowed and you get one notification.
The **Background** tab lists the apps that asked to run in the background and whether each may;
turning one off writes `no` to the portal's permission store, so the app is closed the next
time it runs with no window and can't turn on its own start at login. Background services
started by `systemctl --user enable` are on the **Services** tab.

**The look in other apps.** Firefox, Chromium, Electron apps, libadwaita and Flatpak apps read
the desktop's look through the Settings portal, which uqd serves: dark or light from the theme,
the theme's accent colour, Reduce motion (Settings › Accessibility), high contrast, and GNOME's
interface, accessibility, window-button and privacy settings (uqd sets the theme's fonts, icons
and cursor there). Apps that listen get a change as soon as the theme or the setting changes.
The GTK backend answers anything uqd doesn't.

**Notifications from Flatpak apps.** Apps that send notifications through the portal (most
Flatpak and snap apps) reach uqd, which passes them to the notification server the way the GTK
backend did: no app name, and a `desktop-entry` hint with the app's ID, so the server shows the
app's name and icon. Buttons, a click on the notification, urgency and icons (including an icon
the app sends as a file) come through; a click or a button runs the app's action, or starts the
app through D-Bus when it isn't running.

**Which program answers each portal.** The session runs with `XDG_CURRENT_DESKTOP=uQ:Hyprland`
(`uq-session` sets it when the login screen doesn't), so xdg-desktop-portal reads uQ's
`/usr/share/xdg-desktop-portal/uq-portals.conf` before Hyprland's own file. It sends the file
picker, "Open with", permission questions, "Send by email", sharing your details, "Install as
app" and printing to uQportal (the GTK dialogs where uQportal isn't installed), Background,
Settings, Notification and Inhibit to uqd, Secret to GNOME Keyring, screenshots, screen sharing and global shortcuts to Hyprland's
backend, and the rest to the GTK backend. To change a route, copy the file to
`~/.config/xdg-desktop-portal/uq-portals.conf`, edit the copy, and log in again. A
`~/.config/xdg-desktop-portal/hyprland-portals.conf` would hide uQ's file, so at login uqd
removes one that `uqportal enable` or noti-fi's `notify portal` wrote; lines of your own in it
move to `~/.config/xdg-desktop-portal/uq-portals.conf`. A file that is all your own is left, and
Settings › Problems says it replaces uQ's routing (START-007).

**Environment variables** are set for every app uQ starts. A change reaches apps you start after
it; apps that are open keep theirs, and one that was removed stays set until you log out. uQ
writes them to `generated.lua` (Hyprland passes them on to the user's services) and to
`~/.config/environment.d/60-uq.conf` for the next login. A name uQ needs for the session
(`WAYLAND_DISPLAY`, `XDG_SESSION_*`, `XDG_CONFIG_HOME`, `HOME` and a few more) or sets itself
(the cursor and Qt theme names) is refused with a plain message; `PATH`, `LD_PRELOAD` and
a few other risky names are allowed with a warning. A value can't contain `$`, because Hyprland
and `environment.d` would read it differently. An `hl.env("NAME", ...)` line in `user.lua` wins, and
the row says "Overridden in user.lua, line N". The scale-derived lines of Apps and scaling are
not written to `environment.d`, since that file applies to every desktop of your account. Every
change goes through History. Undo puts back the whole list the change was in (all startup apps,
or all variables), as it was before, and the app asks first.

In `uq-dev session` the runner starts nothing and says "Not started in a test session". Manual
checks are in [docs/notes/settings-slice-d-live-check.md](docs/notes/settings-slice-d-live-check.md).

#### Apps and scaling page

Five switches, each applying to apps started after the change:

- **Sharp X11 apps** turns on Hyprland's `xwayland:force_zero_scaling` and sets `GDK_SCALE` (the
  main screen's scale, rounded to a whole number) for new apps. uQ doesn't set `QT_SCALE_FACTOR`
  for everyone, because it would also enlarge Qt apps that already run on Wayland.
- **Run Electron apps on Wayland**, **Run Chromium-based browsers on Wayland**, **Qt apps prefer
  Wayland** (Wayland when an app can, X11 when it can't) and **Steam UI scale**.

Keep Electron apps and browsers on Wayland if you drag files out of them. On Hyprland an X11
(XWayland) app can't drag into Wayland apps such as Dolphin, and Electron 38 and newer run on
Wayland by default anyway. Their file drags go through the Documents portal
(`xdg-document-portal`), which uqd checks at login (problem code START-005). A per-app **Run on**
reaches Electron apps through their `--ozone-platform=` flag, like the browsers'.

**Blurry right now** lists the open older X11 apps, the ones that get stretched on a scaled
screen, each with a **Fix this app** button. A fix sets an app's **Run on** (Automatic, Wayland
or X11), its **Size** (100 % to 300 % in steps of 25 %), extra variables and launch options. It
applies when the app is started from uQ's launcher, look=see>do_, a pin, `uqctl launch <id>` or
the login runner (Startup), and not when something else starts it. **Also when started from
other launchers** writes a copy of the app's desktop file into `~/.local/share/applications` that carries the fix,
marked `X-uQ-Override=true`, so other launchers pick it up. It's refused if a file of yours is
already there, and removing the fix, or turning the switch off, deletes the copy. For Chromium,
Chrome, Brave, Vivaldi and Edge, uQ writes the browser's flags file in `~/.config` (such as
`chromium-flags.conf`) with a first line saying uQ manages it; a file without that line is left
alone and the page says so. A system change, such as an upgrade of an app's desktop file or a
newly installed browser, is picked up within a minute.

uQ never writes through a symlink, and never edits or deletes a file it didn't mark. The one
exception is `~/.config/environment.d/60-uq.conf`, which is uQ's by name: uQ replaces it
whatever it holds (a symlink there becomes a plain file). In `uq-dev session` the page refuses the
elsewhere switch ("Not available in a test session"). Manual checks are in
[docs/notes/settings-slice-d-live-check.md](docs/notes/settings-slice-d-live-check.md).

#### Restore page

The **Restore** page has every way back in one place. **uQ settings**: **Reset all settings**
puts every uQ setting back to how uQ comes (theme, bar, shortcuts, gestures, rules, startup apps;
your files, apps, wallpapers and `user.lua` stay), **Save…** writes every setting to a file and
**Open…** brings such a file back; each saves a restore point first, so it can be undone, and the
newest restore points are listed with **Restore**. With Bindle 0.1.47 or later, **System** runs
Bindle's **Rebase** (the system as installed, keeping your home and own apps) and **Factory
Restore** (restart into Bindle's installer; type ERASE first, nothing is erased until the
installer's last question), and keeps the installer on the computer; each says what stays and
what goes, and Bindle's output shows on the page, with **Restart now** when the next start does
the work. With snapper set up, **Snapshots** takes a snapshot now, lists them with **Roll back**
and **Delete**, and sets how many automatic snapshots are kept (`bindle snapshot`). Bindle asks
for the password itself; the System and Snapshots tabs hide when Bindle or snapper isn't there.

#### History page

The **History** page lists your restore points and every change from the last 30 days (up to 500),
newest first, each with where it came from (the Settings app, `uqctl`, the shell). **Undo** on a
row puts that setting back; if it was changed again since, the app asks first. **Save** keeps a
restore point under a name you pick, and **Restore** brings every setting back as it was, after
saving a restore point of your current settings, so a restore can be undone too. uQ also saves
one on its own before the first change of each day, before a restore, and when uQ is updated
(named after the new version); it keeps the last 20 of these, and the ones you save are never
removed. In the app, Ctrl+Z and Ctrl+Shift+Z undo and redo your own changes this session, and
"Changed this session" lists them. Rows on the other pages say when a value comes from
`user.lua` or was changed while running, with **Re-apply** to put uQ's value back. uQ never
writes to `user.lua`. Manual checks are in
[docs/notes/settings-slice-a-live-check.md](docs/notes/settings-slice-a-live-check.md).

#### Your own themes

The **Theme** row on the Appearance page shows the themes that come with uQ and your own, tagged
**Yours**. Your themes live in `~/.local/share/uq/themes/user-<name>/` as `dark.toml` and
`light.toml`; the `user-` prefix means one can never replace a theme that comes with uQ. Theme
files are data only: uQ refuses a file over 64 KiB, names with special characters, values out of
range, text that is hard to read (4.5 to 1 contrast, in both versions) and a missing dark or
light version, and it never runs anything from one. **New theme from this one…** opens an editor
with seven colours per version (background, panels, text, accent, good, warning, bad); the rest
of the palette is worked out from them, and a version that is hard to read can't be saved.
**Export…** writes a `.uqtheme` file with the theme and its name, and with the box ticked your
window gaps, corners and effects. It never holds your wallpaper or your font and cursor picks.
**Import…** saves a restore point first, adds the theme and does not switch to it (**Use it now**
does). **Delete…** removes one of yours; if it is the active theme, uQ switches to its default
theme first, and the profiles that use it are named. A folder you copy into the themes folder
appears within a minute, or when you open the Appearance page. In a `uq-dev` session, import and
delete are not available. `uqctl theme list --long`, `uqctl theme import <file> [--replace]
[--with-look]`, `uqctl theme export <id> [file]` and `uqctl theme delete <id>` do the same from
a terminal. Manual checks are in
[docs/notes/settings-slice-g-live-check.md](docs/notes/settings-slice-g-live-check.md).

#### Pages from other apps

Five apps bring their own pages to Settings: **Scheduling** (scdr), **Storage and cleanup**
(crumBS), **Notifications** (noti-fi), **Memory and swap** (XZram) and **Tailscale** (scale_tail).
Each appears under **Apps** when the app is installed, with no restart, and goes when it's removed.
See [`docs/companion-pages.md`](docs/companion-pages.md).

### Launchers

- `SUPER+Space` opens or closes look=see>do_ (say "look see do"; `lookseedo` in names and
  scripts), the launcher: apps, a calculator (`=2+2`), a command runner
  (`>cmd`) and any installed search providers.
- Type a path in look=see>do_ to go straight to it: `/etc/fstab`, `~/Documents/`, or one under
  your home folder such as `Documents/Taxes`. The rows are what completes the path so far
  (folders first; hidden ones once you type a `.`). Tab fills in the chosen row, and on a folder
  steps into it. Enter opens a file in its default app and a folder in the file manager (the one
  set for folders in Settings › Default apps; Dolphin when none is set).
  Over the rows, the path shows as steps (~ › Documents › Taxes): click one to go back up to it.
- It converts units, times and money: `5 miles in km`, `180 c in f`, `3pm in tokyo`,
  `20 usd in gbp`. Exchange rates come from the European Central Bank once a day, and only after
  you turn them on in Settings › Privacy.
- It flips switches: `dark`, `do not disturb`, `night light`, `next wallpaper`, `record`. The row
  says what Enter does now. Text you copied is found too (Clipboard history).
- `timer 10 min tea` and `alarm 7:30 weekdays` start one; the bar counts down, and the clock popup
  lists them all.
- An **app set** is a group of apps and the workspaces they go on. Save the ones open now in
  Settings › Startup › Session or with `uqctl sets save NAME`, then type its name here to open
  them all again (`uqctl sets list`, `open` and `remove` do the rest).
- `SUPER+.` opens look=see>do_ at `:`, the emoji search. It needs an emoji provider (emobie);
  without one look=see>do_ says "No emoji provider installed". The emoji show as a grid: the
  arrow keys move, the chosen one's name shows underneath, Enter copies it and Shift+Enter types it.
- A web address (`example.com`) gets Open in browser and Copy address buttons under its row.
- The pill's icon says what look=see>do_ is doing with what you typed: a calculator, a terminal,
  emoji, a folder, the browser, or the magnifying glass for a search.
- Maths is recognised as you type, with or without `=`: `2+2`, `12*3`, `what is 15 percent of
  240`, `5 squared`, `square root of 81`, `2x3`, `√9`, `2²`, `sqrt 16`, `sin 30°`. A bare
  number, a leading minus and words the calculator doesn't know (`7-zip`, `c++`, `half-life 2`)
  stay searches. The keyboard's Calculator key opens look=see>do_ at `=`, the calculator at 0.
  A sum becomes the calculator panel: the sum as it reads it and the answer, a scientific block
  and a number pad. Clicking a key types it into the field; a key you type on the keyboard lights
  the same key on the pad. A sum still being typed keeps the panel: `12 *` shows 12 (greyed) and
  open brackets are closed for you. `=` on the pad puts the answer in the field to carry on from
  it, C starts again at 0. It takes `+ - * / ^ mod`, `×` and `÷`, plus, minus, times, divided by,
  `2pi` and `3(1+1)`, `18% of 2450` and `2450 + 18%`, `5!`, `sin(30°)`, `1,234`, `1e3`,
  `0xff`, `255 in hex|bin|oct`, `ans` (the last result you copied) and sqrt, cbrt, sin, cos,
  tan, asin, acos, atan, sinh, cosh, tanh, ln, log, log2, exp (these also without brackets),
  abs, round, floor and ceil. Enter copies the result.
- Tapping `SUPER` (left SUPER, pressed and released alone) opens or closes the app menu. It
  doesn't open when you press and release another key or mouse button while SUPER is held. On
  Hyprland 0.56 it can still open if you release SUPER while that other key is still down.
  A right click on an app there (or Shift+F10 on the one picked) opens its menu: Open, the app's
  own actions (a browser's New Private Window), Add to or Remove from favourites (the apps pinned
  to the bar) and Uninstall…, which opens bindaru at the app's package (bindaru asks before it
  removes anything) or, for a Flatpak, asks and then removes it. Apps in look=see>do_ have the
  same menu.
- `SUPER+A` opens or closes quick settings (volume, mic, brightness, Wi-Fi, Bluetooth and more).
  Edit, at the bottom, moves and hides its parts. **Clear voice** in the Sound tab takes background
  noise out of the microphone for every app (it needs `noise-suppression-for-voice`), and the
  brightness of a monitor on a cable needs `ddcutil`.
- The screen's corners can each do something when the pointer rests in them (the overview, the
  desktop, the lock and more): Settings › Shell › Corners and lock screen. All are off at first.
- Each icon at the right of the bar opens a dropdown of its own on a click: network (Wi-Fi and
  your saved VPNs), Bluetooth, sound (volume, output and input device), battery (time left, power
  mode) and media. Each has a link to its Settings page. A right click on an app's tray icon
  opens that app's menu, drawn by uQ; the arrow keys, Enter and Esc work in it.
- A click on the time opens the calendar: go through the months, pick a day to see what is on it,
  and see your timers and alarms. Calendars are added by their iCal address in the clock island's
  settings (right click on the time). A 12-hour / 24-hour switch is at the bottom.
- None of them works over the lock screen. All open on the focused monitor.

Scripts can drive them through the shell's IPC (ignored while the screen is locked):

```bash
qs ipc -p /usr/share/uq/shell call uq open lookseedo    # or: close, toggle; lookseedo | appmenu | quicksettings | powermenu
```

`open` only opens and `close` only closes that surface; any other name is ignored. Each call
prints `ok` or `ignored`.

#### Volume, mic and brightness keys

`XF86AudioRaiseVolume`, `XF86AudioLowerVolume`, `XF86AudioMute`, `XF86AudioMicMute`,
`XF86MonBrightnessUp` and `XF86MonBrightnessDown` go through the shell (`uq:vol-up`, `uq:vol-down`,
`uq:mute`, `uq:mic-mute`, `uq:bright-up`, `uq:bright-down`), and so do the media keys
(`uq:media-next`, `uq:media-play-pause`, `uq:media-previous`), which act on the playing player,
else the first, as Now playing shows it. Brightness is `uqctl brightness [up|down|40%]`: it reads
`/sys/class/backlight` and asks logind to set it, so no brightnessctl or playerctl is needed. They work over the lock screen; the
volume and brightness keys repeat while held, and the mute keys don't. Each press shows an OSD: noti-fi's when it answers, otherwise uQ's own on the
focused monitor. Audio changes in the first 2 s after login are quiet (no OSD). With no output,
input or backlight device, the matching key does nothing.

#### Search providers

Any app can add rows to look=see>do_ by owning a D-Bus name on the session bus and dropping a
`.provider` file in `/usr/share/uq/launcher/` or `~/.local/share/uq/launcher/`
(`$XDG_DATA_HOME/uq/launcher/`). If two files name the same `BusName`, the system one wins.

```ini
[Launcher Provider]
BusName=org.example.Notes
# 1-64 characters, no control characters; shown next to every row from this provider.
Name=Notes
# Optional, 1-4 characters, no whitespace or control characters.
Prefix=n:
```

A file with a missing or invalid `BusName` or `Name`, or an invalid `Prefix`, is skipped.

The provider serves `org.uq.Launcher1.Provider` at `/org/uq/Launcher1`:

- `Search(s query) → a(sssssd)`: rows of (id, title, subtitle, icon, actions_json, score).
  `actions_json` is a JSON list of strings, and `score` is between 0 and 1.
- `Activate(s id, s action)`: called when the user picks a row, with that row's first action
  (empty if it has none). It has 1 s to answer.

Which queries a provider gets:

- Queries starting with `>` or `=` never go to providers.
- A query that starts with any registered provider's `Prefix` goes only to the providers with
  that prefix, with the prefix stripped (and nothing is sent if only the prefix was typed).
- A provider without a `Prefix` gets every other query of 2 or more characters.
- It's only called while its name has an owner (never auto-started), and it has 300 ms to
  answer.

What the bridge does with the rows:

- Rows with an empty id, or an id over 512 bytes, are dropped. At most 20 of the rest are kept.
- Titles are truncated to 200 bytes and subtitles to 300 bytes.
- Each action is truncated to 256 bytes. Whole actions are kept up to 2 KiB in all, and
  `actions_json` that isn't a JSON list of strings means no actions.
- An icon must be an icon-theme name (`[A-Za-z0-9._-]`, at most 128 bytes) or an absolute local
  path (at most 512 bytes, characters `[A-Za-z0-9._-/+ @,~]`, no `//`, empty or `..` segments,
  nothing under `/dev`, `/proc` or `/sys`). Anything else becomes `system-search`. Icons are
  never treated as URLs.
- Scores are clamped to 0-1 and scaled by 0.9, so a provider never outranks an exact or prefix
  app-name match.

Rows are shown as plain text, labelled with the provider's `Name`. uQ never runs anything a
provider sends; picking a row only calls back its `Activate`.

### Screenshots and screen recording

**Print** takes a screenshot of an area (Settings › Shell › Screenshots can make it the screen or
the window instead): uQ's area picker dims the screen, the window under the pointer lights up with
its size, and you drag out an area, click a window, or press **Enter** for the whole screen
(**Esc** cancels). **Ctrl + Print** takes the screen and **Super + Print** the focused window.
Each screenshot is saved to `~/Pictures/Screenshots`, copied, and shown in a small preview in the
corner (Copy, Mark up and Open in uqview, Discard). Nothing opens a window. `uq-screenshot after 5`
counts down five seconds first, for a menu you have to open; look=see>do_ has it for 3 and 10.
There is a colour picker too (`pick a colour`, or `uqctl read color`; it needs `hyprpicker`).

**Shift + Print** records the screen: the same picker, with **Sound** to add what the computer
plays. While it records, the Status island shows a red dot, the time and a stop square; click it,
or press Shift + Print again, to stop. The video goes to `~/Videos/Screencasts` and the preview
shows its first frame: Copy puts the file on the clipboard (to paste into a chat or a folder),
Open plays it in reelo. `uq-record` uses `gpu-screen-recorder` (the GPU encodes, the CPU when it
can't), or `wf-recorder` where that isn't installed. From a terminal: `uq-record` (start or
stop), `uq-record stop`, `uq-record status`.

### Clipboard history (uqlip)

`uqlip` keeps what you copy, text and images, so you can get it back. Press **Super + Shift + V**
(or click the Clipboard history island, which you can add in the bar editor) to open the history:
type to search (it looks through the whole text of every copy), Up and Down to choose, **Enter**
(or a click) pastes the entry into the window you came from, using Ctrl+Shift+V in terminals,
**Ctrl+Enter** only puts it back on the clipboard, **Ctrl+1** to **Ctrl+9** paste that row, the
highlighted entry shows in full below the list, **Ctrl+P** pins it, **Delete** forgets it, **Ctrl+Shift+Delete** forgets
everything not pinned, **Esc** closes.

- It opens in the centre of the screen, or as a dropdown from the Clipboard history island:
  choose in the island's settings or Settings > Clipboard (`uqctl clip config set popup island`,
  or `centre`). On a screen without the island it opens in the centre either way.
- The history lives in `~/.local/share/uq/uqlip/`, readable only by you. Newest first; copying
  something again moves it to the top; pinned entries are never trimmed.
- Copies a password manager marks secret (`x-kde-passwordManagerHint`) are never read, and
  neither are copies from the apps on the ignore list (KeePassXC, Bitwarden, 1Password and Proton
  Pass to start with; change it in Settings > Clipboard).
- Text that looks like a secret (API keys and tokens such as `ghp_…` or `sk-…`, JWTs, private
  keys, card numbers) is skipped, and Settings > Clipboard > Forgetting can forget copies after a
  number of hours, or at every login. Pinned entries are never forgotten.
- Settings > Clipboard pauses recording, forgets the history and sets the limits. From a
  terminal: `uqctl clip list|copy|pin|unpin|delete|clear|pause|resume|status|config|watch`.
- `uqlip` is a user service (`uqlip.service`) started with the shell. It needs the compositor to
  offer `ext-data-control` or `wlr-data-control` (Hyprland does).

### Game controllers and the on-screen keyboard (uqpad)

Plug in or pair a game controller (Xbox, PlayStation, Switch, 8BitDo, a Steam Deck's own pad) and
it drives the whole desktop: windows in every layout, the bar and its islands, look=see>do_, the
app menu, popups and Settings. There is nothing to set up.

| | On the desktop | Hold **Select** | Keyboard up |
|---|---|---|---|
| **D-pad** | arrow keys | focus the window on that side | move over the keys |
| **A** / **B** | Enter / Escape | maximise / close the window | type the key / close |
| **X** / **Y** | on-screen keyboard / look=see>do_ | float / next layout | Backspace / Space |
| **L1** / **R1** | previous / next field | previous / next workspace | text cursor left / right |
| **L2** / **R2** | right click / click | send the window to the previous / next workspace | Shift / click |
| **Left stick** | scroll | move the window | move over the keys |
| **Right stick** | pointer (its click: middle click) | pointer | pointer (its click: signs) |
| **Start** | app menu | power menu | Enter |

- **Select**, tapped, walks the bar: the pointer jumps to the first thing on it, left and right
  step to the next, **A** clicks it, **X** opens its menu, up and down turn the wheel on it (volume),
  **B** leaves. With Select held, the left stick click opens notifications and the right one quick settings.
- **uqRadial**, the ring of shortcuts: click the **left stick** and a ring of up to twelve shortcuts
  and pinned apps opens in the middle of the screen. Hold the click, point either stick at one and
  let go to run it; or tap the click, aim with a stick, the d-pad or **L1**/**R1**, and press **A**
  (**B** closes). It starts with the app menu, look=see>do_, the on-screen keyboard, a screenshot,
  notifications, quick settings, the power menu and the window switcher. Settings › Controller ›
  uqRadial changes what is on it: two dozen built-in actions (media, mute, lock, close or float the
  window…), any app, or a command of your own; `uqctl pad radial list|add|remove|move|reset` does
  the same. SUPER+` opens it from the keyboard (arrows aim, Enter runs, number keys pick) and the
  pointer aims and clicks on it too.
- **Inside a popup** (an island's popup, a status dropdown, a tray menu, the Control Center, the
  notification centre, the power menu, a password prompt) the d-pad steps from one thing to the
  next and **A** clicks what the ring is on. On a slider, left and right change it. **B** closes.
- **Games keep the controller.** While a game has focus (a Steam game, gamescope, Big Picture, an
  emulator, a Windows game under Wine, or any window whose program has the controller open) uQ
  stands back, and takes over again when you leave the game. Hold **both stick clicks** for a
  moment to switch by hand; a note on screen says which way it went. While the on-screen keyboard
  is open, the controller types on it even over a game, and goes back to the game when it closes.
- **The on-screen keyboard** floats over everything and never takes the focus from what you are
  typing into. Drag the bar at its top to move it. It works with a mouse or a touch screen too:
  `uqctl osk toggle`, or the button in Settings › Controller. `⇧` once is one capital, twice is
  caps lock; **Ctrl**, **Super** and **Alt** hold for the next key, so Ctrl then C copies. `#+=`
  shows the signs, which include characters a US keyboard lacks (£, €, ¥).
- Nintendo pads confirm with their **A** (the right-hand button) on their own; Settings ›
  Controller › Feel can set it either way, with pointer and scroll speed and the stick dead zone.
- `uqctl pad status` shows what is connected, `uqctl pad buttons` prints the whole button list,
  `uqctl pad pause` and `resume` switch it off and on.
- `uqpad` is a user service (`uqpad.service`) started with the shell. It reads controllers straight
  from the kernel (nothing is grabbed, so games read them too) and sends ordinary keys and clicks
  through the compositor's virtual-keyboard and virtual-pointer protocols. Settings live in
  `~/.config/uq/uqpad.toml`.
- Other apps can use the keyboard: `uqctl osk show` and `hide`, and the socket
  `$XDG_RUNTIME_DIR/uq/uqpad.sock` (one JSON line each way; `{"cmd":"status"}` answers with `osk`,
  whether the keyboard is open, `paused`, `pads`, and `osk_in_games: true`, meaning the controller
  drives the keyboard while it is open even when the app counts as a game). romforge's fullscreen
  search uses it this way.
- **It opens by itself** when a text field gets the keyboard while you are using a controller (a
  pad used in the last five minutes), and goes away with the field, unless you opened it yourself.
  Settings › Controller › On-screen keyboard › **Open it by itself** sets never, with a controller
  (the default) or always (`osk_auto = "off" | "pad" | "always"` in `uqpad.toml`). uqpad hears
  about text fields through the Wayland input-method protocol (apps report them through
  text-input), and leaves that protocol alone when Fcitx, IBus, kime or Maliit is running.
- **The lock and login screens have a keyboard of their own**: the keyboard button on the card,
  Down from the password field, or X on a controller. The arrows move over its keys, Enter or Space
  types, Esc puts it away; a click types too and leaves the field focused. It types straight into
  the field and nothing outside the lock or login screen sees the keys. The login screen starts
  uqpad itself, so a controller can log in.

### Notifications

The Notifications island in the bar shows the latest app's icon (or a bell), how many
notifications there are, and a mark while Do Not Disturb is on.

- Left click, or `SUPER+N`, opens or closes the notification centre. `SUPER+N` doesn't work over
  the lock screen.
- Right click turns Do Not Disturb on or off. Quick settings has the same toggle.
- The latest summary shows only while you hover the island, or always with the
  `notif.show_summary` setting. It never shows while the screen is shared, and screen readers
  only hear the count and the Do Not Disturb state.

`uqctl notif backend <name>` picks who shows them:

- `auto` (the default) uses noti-fi when its socket answers, otherwise uQ's built-in server.
- `notifi`, `builtin`, `swaync`, `mako` or `dunst` uses that one. If noti-fi isn't running, or
  the chosen daemon isn't installed, uQ uses the built-in server and logs a warning. For swaync
  and mako uQ only checks that they're installed, not that they're running.
- mako has no centre, so `SUPER+N` and the click do nothing with it. dunst's centre brings back
  the last notification from its history.

The built-in server only takes the notification name when nothing else owns it. If another
daemon got there first, the island says "Notifications handled by <name>" and uQ leaves it
alone. uQ never starts, stops or masks another daemon. To stop one auto-starting, mask it or
remove its D-Bus activation file:

```bash
systemctl --user mask swaync.service
# or remove the file in /usr/share/dbus-1/services/ whose Name= is org.freedesktop.Notifications
```

The built-in server's Do Not Disturb isn't kept across shell restarts.

With noti-fi, its popups and list stay on its own monitor choice. To have them follow the focused
monitor, as uQ's OSD does, add `"screen": "focused"` to noti-fi's `rules.json`. uQ doesn't write
that file.

### Lock, idle and power

- `SUPER+L` locks the screen. Scripts can lock too (ignored when already locked):
  `qs ipc -p /usr/share/uq/shell call uq lock`.
- `SUPER+Escape` opens the power menu on the focused monitor: Lock, Log out, Suspend, Restart and
  Shut down. Restart and Shut down count down 30 s and then run; Esc, Cancel, a click outside the
  menu or locking the screen aborts the countdown. The app menu's restart and shut-down buttons
  open the power menu at that countdown.
- The lock screen can also show what is playing, the battery and how many notifications each app
  has, never what they say: Settings › Shell › Corners and lock screen. All are off at first.
- `SUPER+CTRL+L` is the recovery bind: it restarts `uq-lock.service`, or runs `hyprlock` if that
  fails.

The lock screen is a separate Quickshell instance, `uq-lock.service`, run through
`/usr/lib/uq/uq-lock-run` (which keeps Quickshell's PAM relay lines out of the journal). If it or
the shell is killed, the session stays locked and the lock comes back on its own.

It takes your password or, once you've enrolled a finger, your fingerprint:

```bash
fprintd-enroll
```

Whichever succeeds first unlocks. The PAM stacks are `/etc/pam.d/uq-lock` (password, via
`system-local-login`) and `/etc/pam.d/uq-lock-fingerprint` (fingerprint only). Both are marked
`backup` in the package, so your edits are kept on upgrade. The lock runs only PAM's auth phase,
not the account phase, so account checks such as password or account expiry don't stop an
unlock; faillock still applies, since it hooks the auth phase.

The screen locks before the machine sleeps: uQ holds a logind delay inhibitor and releases it
once the lock is secure (or after 2 s at the latest).

Idle stages and their defaults:

| Stage | Default | Setting |
|-------|---------|---------|
| Dim the screens | 4 min | `dim` |
| Lock | 5 min | `lock` |
| Screens off | 6 min | `screen-off` |
| Suspend, on battery only and only behind a secure lock | 20 min | `suspend` |
| Screens off after locking | 30 s | `locked-screen-off` |

```bash
uqctl idle set dim 120        # seconds, or off
uqctl idle set suspend off
```

Any input removes the dim. While media is playing, dim and screens off wait, but lock still
happens (unless the `idle.media_blocks_lock` setting is on). Stay awake in quick settings blocks
every stage.

**Shut down in…** (quick settings, System tab) turns the computer off after 15 minutes,
30 minutes, 1 hour, 2 hours, or a time you type under Custom (`45`, `90m`, `1h30` or `1:30`, up
to 24 hours). While it's set, the tab shows the countdown, the time it will happen and Cancel. A
notification warns 5 minutes and 1 minute before, with a Cancel shutdown button. It goes ahead with
the screen locked, and survives the shell restarting, but not logging out. If the computer was
asleep when the time came, it doesn't shut down on waking; a notification says it was skipped.

uQ is also a polkit authentication agent: when an app asks for admin rights (`pkexec`, a
settings app), a dialog opens on the focused monitor. The first agent to register for the session
wins, so if another one is running (KDE's, GNOME's, lxpolkit) it handles the prompts instead. The
dialog hides while the screen is locked and comes back after you unlock.

The lock uses Hyprland's `hyprland-lock-notify-v1` protocol (see Credits).

Your own Hyprland settings go in `~/.config/hypr/uq/user.lua`, which uQ loads last and never
rewrites.

## When something goes wrong

Every warning and error uQ logs has a code, like `HYPR-003`, that says what happened and what to
do about it. **Settings › Problems** lists what went wrong in the last hour, day or week, in plain
words, and every crash of the shell, the lock screen, uQ's programs and apps built on uQ. A crash
also shows a notification. What can be fixed with a click has a button for it, there and in the
notification; the rest has a command to copy or a page to open. **Copy report** makes a Markdown report with the versions,
the screens, the problems logged before it and the crashed part's last lines, with window titles,
names and addresses taken out, ready to paste into an issue. It also lists apps installed more
than once (say from the AUR and as a Flatpak), with the copy worth keeping and why, and removes
the others for you.

In a terminal:

```bash
uqctl log --summary            # what went wrong since this boot, one line per problem
uqctl explain HYPR-003         # what a code means and what to do
uqctl fix CLIP-002             # do what a problem's Fix button does
uqctl crashes                  # crashes, newest first
uqctl report --crash latest    # save the newest crash's report and print where
```

Details, the list of areas and how apps join in: [docs/diagnostics.md](docs/diagnostics.md).

## Develop

```bash
cargo test --workspace                     # unit, golden, D-Bus and Lua-mock tests
cargo test -p uqd --test verify_config -- --ignored   # needs Hyprland installed
scripts/lint-shell.sh                      # no bare Text, Label or Qt.createQmlObject in shell/
for t in tests/shell/*.sh; do bash "$t"; done
QT_QPA_PLATFORM=offscreen qmltestrunner -import shell -input tests/qml
scripts/smoke-shell.sh                     # needs Hyprland, quickshell, jq, a DRM card and a seat; 77 = skipped
```

To use the installed uQ and work on a checkout on the same machine (a nested dev desktop,
side-by-side app runs, and installing a dev build with a rollback), see
[docs/developing.md](docs/developing.md) and `uq-dev --help`.

## Credits

- `crates/uqctl/protocols/hyprland-lock-notify-v1.xml` is vendored unchanged from
  [hyprwm/hyprland-protocols](https://github.com/hyprwm/hyprland-protocols),
  Copyright © 2025 Maximilian Seidler, under the BSD 3-Clause License (its full text is in the file).
- Theme credits are in [`themes/CREDITS.md`](themes/CREDITS.md).
