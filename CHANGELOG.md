# Changelog

All notable changes to uQ are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and uQ uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Release candidates are tagged
`vX.Y.Z-rc.N`; their package version is `X.Y.ZrcN`.

## [Unreleased]

## [0.3.122] - 2026-12-29

### Fixed

- **The menu on a window's tab works again.** Close, End task, Minimise and the rest did nothing, and most rows were missing. The question a tab's X asks ("Minimize to Tab?") and the "+N" list of windows had the same fault.
- **Connect, Pair and Forget on the Bluetooth page work again**, and so do the buttons on each printer on the Printers page.
- **Hyprland's own boxes, such as "Application Not Responding", no longer get uQ's close button or a tab in the bar.** Hyprland refuses to close them, so the button did nothing. Use the box's own buttons.

## [0.3.121] - 2026-12-29

### Security

- A malformed message from another program can no longer cut uQ off from D-Bus (zbus 6.9.0, RUSTSEC-2026-0724).

## [0.3.120] - 2026-12-28

### Fixed

- **The system monitor in the bar shows every graphics card.** On a laptop with two, only the NVIDIA or AMD card was read, so the built-in one looked as if it did nothing while it drew the whole desktop. The bar now shows the busiest card and a click lists them all. Intel cards, and NVIDIA cards on the open driver, are read too.
- **A graphics card that has switched itself off stays off.** The bar no longer wakes it to ask how busy it is, and shows it as asleep.

## [0.3.119] - 2026-12-26

### Changed

- The files that build and check uQ are updated. Nothing changes in how it looks or works.

## [0.3.118] - 2026-12-23

### Fixed

- **Two windows swapped with Super+drag both stay on screen.** On a busy computer, one of them could now and then end up off the side of the screen after you let go.

## [0.3.117] - 2026-12-23

### Fixed

- **The overview, Alt+Tab and the bar's tabs show a picture of every window.** Now and then all of them stayed blank until you opened it again.
- **Closing a window from the overview or a tab can no longer restart the bar.** While its live picture was showing, Hyprland could cut uQ off as the window went away.
- **A window that changed its title no longer looks like screen sharing.** After a browser went to another page, taking its picture hid the pictures and what notifications say for a moment, over and over.
- A live picture comes back after its window changed size.
- **Stepping through a popup with a controller lands on what the ring shows.** Now and then the pointer went one further, so A pressed the wrong button.

## [0.3.116] - 2026-12-23

### Security

- **Names from outside are plain text in Settings' tooltips and dialog titles too.** A Wi-Fi network's or a Bluetooth device's name written like a web page could make Settings fetch a picture from the internet when you chose to join, pair or forget it. The rest of Settings and the bar already showed such names as plain text.

## [0.3.115] - 2026-12-22

### Fixed

- **Every tab in Settings opens.** kyko's Plugins tab reported "kyko failed." instead: a function on the app's page had the same name as one of Settings' own. An app's page can no longer get in the way like that.
- **Links to a Settings page work while Welcome is open.** Opening a page from the bar, a notification or `uqctl settings` did nothing until Welcome was finished.
- **Settings goes back to the tab you left on every page.** On most pages it opened the first tab again.
- **Screen readers say what each setting is.** About 150 drop-downs, fields, sliders and number boxes on the apps' pages had no name; they take it from their row now. A page's tabs and what they show are told apart as well.
- **Text files and Markdown open in uQword** when nothing else was chosen for them, as pictures, PDFs, video and torrents already open in uQ's own apps. Before, they opened in nothing.
- When a part of the system can't start, the Settings page says so in plain words and what to do. Before, Printers, Bluetooth and others showed the raw error.
- The Sound page says that the sound service isn't running and what to do, not only "can't connect".
- Privacy says "Needs Bindle" where an "Open Bindle" button would lead nowhere.
- The arrow of a drop-down no longer sits on the end of a long choice, and "Use default" on an app's own setting says what the default is.
- **"Changed this session" opens as a proper window.** It was a box as narrow as its button, with the list cut off, and Esc didn't close it.
- The search results in Settings no longer run past the window's right edge.
- Changing the theme while Settings is open no longer makes every app's page read everything again, and once more after each later change.
- look=see>do_ says that the emoji search didn't answer. It said that none was installed.
- The shared controls for apps (uq-qml 1.1.1: toast, menu rows, drop-downs, buttons, switches) show every text as plain text. Before, a name from outside written as web markup, such as a torrent's or a file's, could make the app fetch a picture from the internet when a toast or menu showed it.
- The uq-speed kit for apps (1.0.1) no longer fails after all its checks passed. An app that uses the desktop portal could leave a mounted folder behind that couldn't be deleted; whatever an app leaves is now ended, unmounted and removed, and never changes the result.

## [0.3.114] - 2026-12-22

### Fixed

- **No more cut-off pictures of hidden windows.** In the overview, Alt+Tab and under the bar's tabs, some apps' windows on another workspace, or minimised, showed only a corner of their picture on an empty card. Hyprland gives only that part when such a window changed size while hidden, so uQ now shows the app's icon until the window has been on the screen again.

## [0.3.113] - 2026-12-22

The best ideas from macOS and Windows, done uQ's way: an overview of every workspace, text copied
from anything on the screen, answers and switches in look=see>do_, app sets, timers and more.

### Added

- **The overview: every workspace at a glance.** Super+Tab shows a card for each workspace with live pictures of the windows on it, the minimised windows, and a new workspace to go to. Click a window or a workspace to go there, type to find a window by its name or app, and drag a window onto another workspace to move it. By keyboard: the arrows and Enter, Ctrl and a number to move a window, Ctrl+W to close one. uqRadial and touchpad gestures can open it too.
- **Copy text and QR codes from anything on the screen.** Super+Shift+T, then drag over the text, click a window or press Enter for the whole screen: the words are on the clipboard, and a card shows what was read. Screenshots have a Copy text button too. A QR code says what it is (a link to a site, a Wi-Fi network with its password) and a link opens only when you press Open. Everything is read on your own computer; text needs `tesseract` and its data for your language (`tesseract-data-eng`), QR codes need nothing. `uqctl read` does the same from a terminal.
- **Pictures of windows in Alt+Tab and on the bar.** Each card in the switcher shows its window, and resting the pointer on a tab in the bar shows the window behind it. Settings › Shell › Show pictures of windows turns them all off, and while the screen is shared uQ shows icons instead.
- **look=see>do_ converts.** Type `5 miles in km`, `180 c in f`, `2 cups in ml` or `3pm in tokyo` and the answer is there; Enter copies it. A bare `5 miles` offers the likely ones. Money (`20 usd in gbp`) needs exchange rates, which are off until you turn them on in Settings › Privacy: uQ then asks the European Central Bank for them once a day, and your amounts never leave the computer.
- **look=see>do_ flips switches.** `dark`, `do not disturb`, `night light`, `next wallpaper`, `record`, `screenshot`, `copy text` and more are rows of their own that say what Enter will do now ("Turn on light mode").
- **look=see>do_ finds what you copied.** Search finds text in the clipboard history, and Enter copies it again.
- **Show the desktop with Super+D**, and press it again to come back to where you were. Nothing is minimised or moved.
- **Alt+` goes through the windows of one app.** Alt+Tab still goes through all of them.
- **A guide to every shortcut.** Super+/ shows them all on one card, grouped, with your own keys. Type to find one.
- **Profiles that turn on by themselves.** Settings › Profiles › **Automatic**: use a profile while a game is open, on the battery or below a level, with a screen connected, or on days and times you choose, and hold notifications back (Do not disturb or a noti-fi focus mode). When it ends, what was on before comes back. If you change the profile yourself meanwhile, your choice stays.
- **Your desktop monitor's brightness.** Quick settings and the brightness keys now set the light of a monitor on a cable, not only a laptop's panel, one screen at a time or all together, and Settings › Displays › **Brightness** has a slider for each. It needs a monitor that listens (DDC/CI, often a switch in its own menu) and the optional `ddcutil`. When the screen dims because you are away, uQ still dims the picture and leaves the monitor's own light alone.
- **App sets: open a whole setup at once.** Save the windows you have open now as a set, with the workspace each is on, and open them all again from Settings › Startup › Session, look=see>do_ (type the set's name) or `uqctl sets open <name>`.
- **Clear voice for your microphone.** One switch in quick settings (or `clear voice` in look=see>do_, or Settings › Sound › Input) takes fans, keys and hum out of what others hear, in every app. It works on this computer, nothing is sent anywhere, and it rests while nothing is recording. It needs the optional `noise-suppression-for-voice`.
- **More on a bar tab.** A tab shows its app's unread count and how far a copy or download has got, for apps that say so, and marks one that wants you. Its right-click menu has the app's own actions ("New private window") and **End task**, for a window that no longer answers.
- **The clock popup looks ahead.** Go through the months, click a day for what is on it, and add calendars by their address (iCal) in the clock island's settings. Timers and alarms are there too: type `timer 10 min` or `alarm 7:30` in look=see>do_, the bar counts down, and it rings on every screen.
- **The lock screen can show more**: what is playing with its buttons, the battery, and how many notifications each app has, never what they say. All off until you turn them on in Settings › Shell › Corners and lock screen.
- **Quick settings the way you want them.** Edit, at the bottom, moves and hides its parts, and Put back undoes it all. The Sound tab also has a volume for each app that is playing.
- **Screen corners.** Push the pointer into a corner to open the overview, show the desktop, open quick settings, lock and more. Each corner is chosen on its own and all are off until you choose.
- **Small helpers.** A screenshot after 3 or 10 seconds with a countdown (`uq-screenshot after 5`), a colour picker (`pick a colour` in look=see>do_, needs the optional `hyprpicker`), and a code on the screen that lets a phone join your Wi-Fi or hotspot by pointing its camera at it.

### Fixed

- **A new shortcut in uQ no longer pushes yours out.** When an update brought a shortcut on keys you already use, uQ dropped yours. Now yours stays, and the new one starts switched off in Settings › Keyboard shortcuts.
- **A very quick Alt+Tab always switches.** On a busy computer the switcher could stay on the screen after Alt was let go, because Hyprland didn't pass that on once Tab had been pressed.
- **The lock screen's clock follows your 12-hour setting.** It always showed 24 hours, because it looked for the setting in the wrong part of uQ's settings file.
- **A picture of the window past the screen's edge no longer hides itself.** Hyprland announced uQ's own pictures of windows as screen sharing, and uQ blanks them while you share.
- **A setting you search for opens on the right tab** when Settings wasn't open yet, instead of on the tab you used last.

## [0.3.112] - 2026-12-22

Scroll bars are thin and stay where you can see them, in uQ and in every app.

### Added

- **Scroll bars** in Settings › Look and layouts › Windows: how wide they are (Thin, Medium, Wide) and whether they hide until you scroll. Both apply at once to the shell, Settings, uQ's own apps, KDE and other Qt apps, and GTK apps. An open GTK app takes a new width the next time it starts, and Chromium and Electron apps keep their own width.
- The kits carry both for apps: uq-theme 1.4.0 (`scrollSize`, `scrollAutoHide`), uq-qml 1.1.0 (`UqScrollBar`, `UqScrollView`), uq-consts 1.3.0 and uq-tokens 1.3.0 (`uq-scrollbar.css`). Widgets in the bar read `ctx.Theme.scrollSize` and `ctx.Theme.scrollAutoHide`.

### Changed

- **Every scroll bar is thin and never hides by itself.** Some faded out when idle, some were wide and some lists had none at all. Now a list with more than fits always shows a thin bar at its edge, in uQ's colours, with room of its own so that it never covers a row.

## [0.3.111] - 2026-12-22

Settings you changed stand out, here and in uQ's own apps.

### Added

- **Changed settings are highlighted**, like KDE's System Settings does. A setting that isn't at its default is tinted with a bar at its left, and a button on the row says what the default is and puts it back. A dot on a page in the sidebar and on a tab shows where to look. The highlighter button beside Search in Settings turns this off and on, in Settings and in the settings windows of uQ's apps alike; it is on to begin with.
- App pages in Settings can mark their settings too (`changedSettings` and `resetSetting`, in `docs/settings-pages.md`), and the native app kits carry the same mark: **uq-changed** 1.0.0 (new), uq-page 1.1.0, uq-theme 1.3.0 and uq-tokens 1.2.0. `uqctl clip config` and `uqctl pad config` list each setting's default.

## [0.3.110] - 2026-12-22

Settings › Problems now sees what goes wrong in the whole computer, not only in uQ, and every problem comes with a way out of it: a button that fixes it, a fix uQ makes by itself, a page to open or a command to copy.

### Added

- **Fix buttons.** Settings › Problems and uQ's own notifications have a button that does what used to be written there as a command: restart notifications, the clipboard, the bar or controller support, set the look up again, turn protection back on. One that could lose something asks first. How it went is said, and a fixed problem leaves the page until it happens again.
- **Commands to copy**, for what needs an administrator or a look first, each with a copy button, and **Copy report** on every problem, about the app it belongs to.
- `uqctl fix CODE` does the same in a terminal, and `uqctl explain` and `uqctl log --summary` say what each problem's fix is.
- **More of what matters is said when it happens**, with its button: an app that crashed, the graphics card, a drive or the hardware failing, too much heat, settings that couldn't be read, a screen that didn't lock, the clipboard or controllers that stopped, and what apps mark as important in their code lists. The same problem isn't said again for hours.
- **uQ fixes some problems by itself** (shortcuts that stay off after a new one was recorded, a bar that kept old icons, noti-fi waiting for the bar) and speaks up only when they come back.
- **A bar that can't stay up is noticed.** It used to start again every second forever with nothing said; now a notification offers your restore points.
- Apps' code lists can say `restart`, `run`, `command`, `ask`, `notify` and `auto`, and `uqctl integrations check` refuses a warning that leaves the person with words only.
- **Settings › Problems shows the computer's own problems**: an app that was closed because memory ran out, any app that crashed, graphics, drive, hardware and heat faults, freezes, a time the computer stopped without shutting down, and a time it didn't wake from sleep. Each says what it means and what to do, like uQ's own.
- **A notification when an app is closed because memory ran out**, which used to look like a crash with no reason, when a background service keeps stopping and is given up on, and after login when the computer didn't shut down or wake up properly the last time.
- **Stopped services** on Settings › Problems: background programs that stopped by themselves, why and since when, with a button that starts each again.
- **Hide** on every problem, for one you know about. The page says how many are hidden and can list them again.
- Problems whose fix is on a Settings page have a button that opens it. Apps can name one for their codes too (`page` in their code list).
- Script errors in the shell and in Settings, which only showed in the log, are problems with a code (`SHELL-004`, `SETTINGS-004`).
- **One report for every app**: `uqctl report --app oysterav` (or any app of uQ's) gives its problems and crashes of the last week, what each code means, the versions it stands on and its log, with names and addresses taken out.
- uq-diag 1.1.2: apps in Python, Node and Electron, and small Rust tools, can log with problem codes and leave crash records like the rest. An app's check now fails on a warning without a code.

### Changed

- The same crash is listed once with how often it happened, and **Dismiss all** clears the list.
- Reports name every uQ app's version, once each, and the background services that are stopped.

### Fixed

- **Settings pages of apps with a database no longer refresh in a loop.** Reading an SQLite database touches its files, which uQ took for a change and read again, for as long as Settings was open (appOFholding, romforge). A watched file that is the same as before is no longer a change, and a hidden page waits until it is shown to catch up.
- **Settings fits again when you make its window narrower.** The tabs of a page with many of them move under its title as they should, instead of pushing the page's switches out of the window.
- **noti-fi could be locked out after a restart.** When noti-fi restarted (an update, for one), uQ's bar took over showing notifications for a moment and couldn't give that back, so noti-fi gave up after five tries and stayed off. The bar now waits for it.
- **Settings › Problems and `uqctl log` lost the newest problems on a busy day.** They read the log from its oldest line and stopped after a set amount; they now keep the newest.
- Problems logged by system services (scdr, XZram), by apps started from the launcher and by things the desktop starts on demand (RomForge's search, Settings itself) never reached the page. A line with a known code is now found wherever it was logged.
- Many small requests from the shell at login were refused as "busy" and lost; they now wait their turn.
- The app launcher logged an error for every row each time its results changed, and the window menu some as it closed.
- Two drives of the same model that report no serial number shared one warning; each now gets its own.

## [0.3.109] - 2026-12-21

The bar and Settings do less in the background.

### Changed

- The uq-speed kit for apps (`native/uq-speed`): `check-uq-speed.py` opens an app's window in CI and fails when it opens slowly, keeps working while idle or doesn't quit.
- The uq-loc and uq-nav kits (1.0.1) check the files inside a CI container too. git refused to list a checkout owned by another user, so both passed there without looking at anything; now they list it, and fail when there is nothing to check.
- **The bar starts fewer programs.** The Security island reads oysterAV when its event log changes and once a minute, not every 30 seconds; Tailscale's state follows the system's routes and is asked for once a minute, not every 10 seconds.
- **The Security island no longer repeats oysterAV's own warnings.** oysterAV 0.28 tells you about a threat itself, with buttons to put the file back, delete it or keep it, so the island only sends a notification for what oysterAV hasn't told you. It still turns red while a threat needs you.

### Fixed

- **Settings pages of apps with a database no longer refresh in a loop.** Reading an SQLite database touches its files, which uQ took for a change and read again, for as long as Settings was open (appOFholding, romforge). A watched file that is the same as before is no longer a change, and a hidden page waits until it is shown to catch up.
- **Settings fits again when you make its window narrower.** The tabs of a page with many of them move under its title as they should, instead of pushing the page's switches out of the window.

## [0.3.108] - 2026-12-21

uQ now watches your drives and warns you when one starts to fail.

### Added

- **A warning when a drive starts to fail.** uQ looks at what each drive reports about itself every hour, and a notification says which drive has a problem, what it holds and what to do: once per problem, and again when it gets worse. It doesn't stop at the drive's own "passed", since a hard disk with a thousand unreadable spots still passes. Settings › Problems › **Drive health** lists every drive with its condition, temperature, age and wear, and `uqctl drives` does the same in a terminal. It needs the optional udisks2 package and never asks for a password.

## [0.3.107] - 2026-12-21

The clipboard history popup is laid out more clearly.

### Changed

- **The clipboard history is laid out more clearly.** It has a title with how many items are kept, the list and the preview each sit in a frame of their own, pinned and recent items have their own headings, and the shortcuts at the bottom are drawn as keys. The highlighted item has Copy, Pin and Forget buttons, so the mouse can do what the keys do, and the preview shows pictures too. The window no longer changes size as you move through the list or search.

### Added

- **The clipboard history can open as a dropdown from its island** on the bar instead of in the centre of the screen. Choose in the island's settings or in Settings › Clipboard; the shortcut follows it too. The centre stays the default.

- The launcher provider guide (`docs/integrating.md`) says how a provider puts what it starts in a scope of its own (`app-<provider>-<app id>-<pid>.scope` in `app.slice`, asked of systemd on the session bus), so a game started from Spotlight counts as an app rather than as part of the bus. romforge's provider does this.
- Drawings for systems whose files have no type of their own (PlayStation, PS2, PS3, PSP, Xbox 360, PC Engine CD, Neo Geo CD, 3DO, CD-i, CD32, PC-FX, Jaguar CD, arcade boards), for apps that know the system another way. uQportal picks them from the folder a game is in.
- `.nsz`, `.xcz` (Switch) and `.wua` (Wii U) are recognised as games, and a `.cso` shows as a PSP disc.

### Changed

- **ROM icons look like what the game came on.** Each of the 65 is drawn on its own (`scripts/rom_icons/`): the ribbed NES cartridge, the notched Game Boy one, the arched N64 one, HuCards, the 3DS card with its tab, floppies, a cassette, the UMD, the small GameCube disc and so on, in place of three shared shapes with a label. Each drawing keeps its sticker in a layer named `art`, so a file manager can put the game's cover there; uQportal does.

### Fixed

- **DS and Dreamcast files get their icon.** shared-mime-info now calls DS ROMs `application/vnd.nintendo.nitro.rom` and has a type of its own for `.gdi`; uQ named the old ones, so both showed a plain file.

## [0.3.106] - 2026-12-14

uqRadial: click the left stick (or press Super+`) for a ring of shortcuts and pinned apps.

### Added

- **uqRadial, a ring of shortcuts for controllers.** Click the left stick and up to twelve shortcuts and pinned apps sit in a ring in the middle of the screen: hold the click, point a stick at one and let go, or tap it and pick with the d-pad and A. Settings › Controller › uqRadial puts your own apps, commands and two dozen built-in actions on it (`uqctl pad radial` from a terminal). SUPER+` opens it from the keyboard, and the mouse works on it too.

## [0.3.105] - 2026-12-14

Typing now works the same with a controller or a mouse alone, on the desktop, the lock screen and the login screen.

### Added

- The uq-nav kit for apps (`native/uq-nav`): `UqTapArea` (a click target that Tab reaches and Return, Space or the Menu key presses), `UqFocusRing` (the keyboard's mark) and `check-uq-nav.sh`, which fails CI on a click target the keyboard can't reach. With it an app's own window works from the keyboard alone and from a controller alone.
- **The on-screen keyboard opens by itself when a text field gets focus** while you use a controller, and goes away when the field does. Settings › Controller › On-screen keyboard › "Open it by itself" chooses never, while you use a controller (the default), or always. uqpad learns about text fields through the Wayland input-method protocol, and stands aside when another input method (Fcitx, IBus, Maliit) is running.
- **An on-screen keyboard on the lock and login screens.** Click the keyboard button on the card, press Down from the password field, or press X on a controller; the arrows move over the keys, Enter types, Esc puts it away. It types straight into the field, nothing outside the lock screen sees it. It opens by itself when you start using a controller there.
- **Controllers work on the login screen**: the login screen starts uqpad, so the d-pad, A, B and X move, log in, cancel and bring up the keyboard.

### Fixed

- **A quick Alt+Tab sometimes did nothing.** When Alt came up before the shortcut reached the shell, the switcher opened and missed the release; it now switches at once.

## [0.3.104] - 2026-12-14

The desktop now works the same from the keyboard alone and from a controller alone, with the things other desktops offer and uQ lacked.

### Added

- **Alt+Tab window switcher.** Hold Alt and press Tab to go through your windows, newest first, then let go of Alt to switch. Alt+Shift+Tab goes the other way, the arrow keys move in the grid, Esc closes it, and the mouse can click a window too. On a controller, the home button opens it.
- **Move or resize a window with the arrow keys.** Super+R (or "Move or resize with the arrow keys" in a window's menu) moves the window with the arrows; Tab switches to resizing, Shift+arrows always resize, Enter or Esc ends it. A small panel at the bottom says what the keys do and has buttons for the mouse and the controller.
- **Alt+Space opens the window's menu**, the one a right-click on its bar icon shows.
- **Super+B takes the keyboard to the bar.** Left and Right (or Tab) go along its icons, Enter or Space opens one, Menu or Shift+F10 right-clicks it, Up and Down scroll it, Esc goes back.
- **Super+Ctrl+O shows or hides the on-screen keyboard.**
- **Controller button guide.** Hold Select (Back/View) for half a second to see what every button does; let go to hide it. A tap still walks the bar as before.
- **Using a controller keeps the screen awake**, also in games that don't stop the screen from dimming themselves.

### Fixed

- **A controller used through Steam no longer acts twice.** uqpad skips the virtual pad Steam Input makes and reads the real one.
- **Bar icons that only answer a tap can be reached** by the controller's walk and the keyboard's.

## [0.3.103] - 2026-12-14

Four appearance options from KDE: your own accent colour (or one taken from the wallpaper), a theme for day and one for night, saving your look as a theme, and how text is drawn.

### Added

- **Pick your own accent colour, or take it from the wallpaper.** Settings › Appearance › Theme has an Accent colour card: the theme's own, From wallpaper, or a colour you pick. uQ nudges a picked or wallpaper colour until it is easy to see against the theme's background, and From wallpaper follows the wallpaper as it changes (a grey wallpaper keeps the theme's own accent).

- **Use one theme by day and another by night.** Under the light and dark schedule, choose a Day theme and a Night theme. When the schedule or the light and dark switch flips, uQ moves to that theme as well as to its light or dark look. Leave them on "The theme in use" to keep today's behaviour.

- **Save my look as a theme.** Appearance › Import and export saves the theme in use with your rounding, font changes and accent colour baked in, as a new theme under your own name, so you can come back to it or share it.

- **Choose how text is drawn.** Appearance › Fonts has Text drawing: smooth edges on or off, how strongly letters snap to pixels (none, slight, medium, full) and colour stripes (sub-pixel) for your screen. uQ writes it for fontconfig, GNOME and KDE apps alike; open apps change when they restart.

## [0.3.102] - 2026-12-14

The Security island's dropdown is tidied, and it can update oysterAV's definitions and signatures itself.

### Added

- **Update definitions & signatures, from the Security island.** The dropdown's first action fetches every set oysterAV uses (ClamAV and its extra feeds, YARA rules, maldet's signatures) without opening oysterAV or Settings, and without a password. It keeps going if you close the dropdown, says Updating…, Done or Not updated with oysterAV's own words, and sends a notification if something fails. Needs oysterAV 0.25.0 or later; an older one says so.

### Changed

- **The Security island's dropdown reads like the other islands'.** Every line used to be centred on its own, so labels and values zig-zagged and long values wrapped in the middle. It is now left-aligned, with the labels in one column and the values lined up beside them, the system checks a step below the status rows, and a warning that has its own row is no longer said a second time above it.

## [0.3.101] - 2026-12-14

look=see>do_ opens a calculator when you type maths, and emoji, paths and web addresses get panels of their own.

### Added

- **look=see>do_ opens a calculator when you type maths.** Any sum, with or without `=`, becomes a panel with the sum, its answer and a scientific block and number pad. Click a key to type it; keys you type on the keyboard light up on the pad. A sum still being typed keeps the panel (`12 *` shows 12, open brackets are closed for you), `=` on the pad carries on from the answer, and C starts again at 0.
- **Maths in words and in the usual signs.** `what is 15 percent of 240`, `5 squared`, `square root of 81`, `12 divided by 4 times 3`, `2x3`, `1920 x 1080`, `√9`, `2²`, a trailing `=`, and functions without brackets (`sqrt 16`, `sin 30°`). Words the calculator doesn't know (`7-zip`, `c++`) stay searches, and so does a bare number.
- **Each kind of result brings its own panel.** Emoji from a `:` search show as a grid you move through with the arrow keys, with the chosen one's name underneath. A typed path shows as steps you can click to go back up. A web address gets Open in browser and Copy address buttons. The pill's icon shows what look=see>do_ is doing: calculator, terminal, emoji, folder, browser or search.

### Changed

- **Settings pages open at once.** Settings used to build each page the moment you clicked it, which held the window up for a tenth to almost half a second on the bigger pages, and it kept only the last eight pages, so going round the sidebar built most of them again. It now builds the pages you haven't opened yet in the background a moment after the window opens, a little at a time so the window never stutters, the pages you open most first, and keeps every page once built. Resting the pointer on a page in the sidebar, or moving to it with the arrow keys, gets that page ready first.
- **No more pages filling in in front of you.** A page that is still waiting for its first answers (an app's page asking its app, a page reading from the system) is no longer shown with empty rows that fill in a moment later: the page you were on stays until the new one has its answers, for at most 0.4 s, and then the new page fades in, whole. A page that was built and read in the background is shown at once and not read again if it read in the last few seconds.

### Fixed

- **The picker's last row said "Remove from the pinned root.squares".** It says "Remove from the pinned squares" again.
- **look=see>do_'s hint line said "Tab next group" while Tab was completing a path.** It now says what Tab, Enter and Shift+Enter do for the result chosen.

## [0.3.100] - 2026-12-14

uQ's own boot splash, and no more Hyprland teardrop.

### Added

- **uQ's boot splash, "Framed".** With Plymouth on (Bindle's boot splash module installs it and quietens the boot), startup and shutdown show your theme's colours with your uQ wallpaper in a rounded card, the uQ wordmark, three breathing dots in your accent colour and "Starting up", "Shutting down" or "Restarting"; a disk password is asked in the same picture. It follows your theme and your uQ wallpaper's style (Orbit when the wallpaper isn't one of uQ's own or is a slideshow): uqd asks uq-settings-helper to note them in `/etc/uq/boot-splash.conf`, and root's `uq-boot-splash` redraws the picture (as `nobody`, from uQ's own files only) and rebuilds the initramfs in the background.

### Fixed

- **The Hyprland teardrop no longer shows on a uQ desktop.** Hyprland puts its own logo wallpaper (or its anime one) and its own dialog on screen whenever it runs without uQ's settings: after a crash, when start-hyprland restarts it in "safe mode", and when uQ's base config fails to load. uQ now starts Hyprland through `/usr/lib/uq/uq-hyprland`: after a first crash your own uQ desktop comes straight back, and after a second within 5 minutes you get uQ's recovery desktop (uQ's colours, a terminal, Super+Shift+E to log out) instead of Hyprland's safe mode. The generated config also repeats "no Hyprland logo" and paints the theme's background behind the wallpaper, so the moment before the shell draws one shows your theme instead of grey.
- **The shutdown banner shows up.** It printed while Hyprland still owned the screen, so it was never seen; it now waits for the desktop and login screen to stop. Both banners stay quiet when the boot splash is on.

## [0.3.99] - 2026-12-13

uQportal's permission, email, account, "Install as app" and print windows now open on uQ, and an app's own "start at login" switch agrees with Settings › Startup.

### Fixed

- **An app's own "start at login" switch and Settings › Startup no longer disagree.** Turning off an app on the Startup page kept a choice that overrode its file, so emobie's, uQbit's or appOFholding's own switch still said on, and turning it on there did nothing while uQ kept it off. For a file in your own autostart folder, the page now moves the file to `~/.local/share/uq/autostart-off` to turn it off and back to turn it on, so both always show the same, and whichever you changed last wins. An app that is off from an earlier version is moved the same way at login.

- **Apps asking for a permission, to send by email, for your details, to install a web app or to print get uQportal's windows, not GTK's.** uQ's portal routing sent only the file picker and Open with to uQportal, so the five windows it added on 2026-12-08 were never used on uQ. They now go to uQportal (GTK's where uQportal isn't installed). An old `hyprland-portals.conf` written by a newer `uqportal enable` is now recognised as uQportal's in full when uqd tidies it at login.

## [0.3.98] - 2026-12-12

scdr's bar icon stays put, and you can drag other apps' icons into the order you like.

### Added

- **Drag other apps' icons to put them in the order you like.** Press on an icon in the Tray island or in the Status island (a tray icon or an app's widget, such as scdr or hauler) and drag it sideways; it takes its new place when you let go. A click still does what it did. The order is saved in `shell.bar.options.tray.order` and is the same in both islands, so an icon keeps its place when the Tray island comes or goes.

### Fixed

- **scdr's icon no longer turns into "…".** The Status island showed at most four widgets from other apps and counted the ones that were hidden (bindleUP with nothing to update, uQbit while it isn't running), so the fifth one, often scdr, moved under the "…" button as other apps came and went. Widgets now fill the room the island has, hidden ones don't count, and "…" only shows when they really don't fit.

- **Prebuilt -bin packages survive a version bump by hand.** `packaging/aur-bin/mkbin.sh` writes the file to unpack as `${source[N]%%::*}` and the provided version as `$pkgver`, so a -bin PKGBUILD whose `pkgver`, `source` and `sha256sums` were changed by hand no longer unpacks the previous release's file (`bsdtar: Failed to open ...` in `package()`).

## [0.3.97] - 2026-12-11

"Show in folder" from other apps opens the file manager you chose.

### Fixed

- **"Show in folder" from other apps opens your default app for folders.** Browsers, download managers and Qt or GTK apps ask `org.freedesktop.FileManager1`, and uQportal and Dolphin both offer it. The bus started whichever file it read first (uQportal, by name), so with Dolphin as your default uQportal still opened. uQ now writes `~/.local/share/dbus-1/services/org.freedesktop.FileManager1.service`, which the bus reads before the system's, copying the default app's own file: at every login and whenever Settings › Default apps changes Files. With no default set, Dolphin answers when installed, as for uQ's own "Show in folder". A file you put there yourself is never touched.

## [0.3.96] - 2026-12-11

Apps that ask to keep the screen awake are listened to, and the printing service's web page opens even when Bindle turned it off.

### Added

- **uQ answers apps that ask to keep the screen awake** (the Inhibit portal): a video player, a call or a presentation that asks holds off every idle stage (dim, lock, screens off, suspend) until it lets go, the same way Stay awake does. An app that asks to hold off suspend gets a logind sleep lock for as long as it asks. Apps can also follow the session's lock state through the portal's monitor. Problem code START-010 says when the backend couldn't start.

### Changed

- **Settings › Printers › "The printing service's web page" turns that page on first.** Bindle 0.1.107 turns CUPS's web page off so printing can stop when idle (with it on, CUPS never stops). Open now switches it back on (no password for an administrator), waits for CUPS to answer, then opens it; a refusal is shown in words.

## [0.3.95] - 2026-12-11

Windows move once and straight to where they go: no slingshot when a tab joins a Full window, and every drop, resize and Super+drag is one smooth move.

### Fixed

- **Pulling a tab onto a Full window no longer slingshots it.** The window shown slid off the screen and came back while the pulled one joined it; now the Full window shrinks to its half and the new one slides into the other half, once. Every drop (a tab onto a Half, a pair or a Full window, on either side) is one move: the column, the widths and the view change together, and nothing is recentred on the way.
- **Making a window Full or Half from its tab** resizes it and moves the view in one go, and a Full window made Half no longer jumps to the whole screen first.
- **A window Super+dragged and let go of where it was goes back there.** Hyprland had stacked it into the window that slid into its place. A Super+drag onto another place is placed the moment it is let go, without a flash of it stacked.
- **A lone window is really Full** (it was a half-width column shown wide), so the next window opens beside it without the first one shrinking first.
- **Super+Left/Right from a Full window** in the scrolling layout moves to the next page instead of doing nothing.

### Added

- A motion check (`scripts/motion-live.sh`, CI job "motion") records every window move in all six layouts (opening, Full and Half, tab drops, Super+drag, paging, closing) and counts bounces, detours and blinks, with a GIF and a trace of each step.

## [0.3.94] - 2026-12-11

App pages in Settings look like the rest of Settings: rows beside their labels, an icon on every row.

### Fixed

- **An app's setting rows sit beside their label.** A row in an app's Settings page now fills the width it is given, as uQ's own do, so its control no longer drops under the label in a roomy card.

### Added

- **`uqctl integrations check` catches a page file named like a Settings component.** A page's `RuleCard.qml` lost to uQ's own `RuleCard`, so scdr's Rules tab couldn't load; the check now says to rename it.
- **App pages are asked to look like uQ's**: an icon on every row, one "Open *App*" button in the header, failures as error cards (docs/settings-pages.md). The page test kit uq-pagetest 1.1.0 lets rows take `iconName` and `wideControls`.

## [0.3.93] - 2026-12-11

Settings, tidied at 1920x1080: every page checked, cards line up, nothing cramped.

### Changed

- **Cards stack in two independent columns.** A short card no longer leaves a gap under it beside a tall one; each card goes to the shorter column, and a wide card still spans both.
- **Card titles line up.** A card's header is as tall as a button whether or not it has header buttons, so titles and dividers of two cards side by side sit on one line, and the "?" sits at the card's edge when there are no buttons.
- **Privacy and Shell use the same cards as every other page.** Shell is now three tabs: Launcher, Bar and windows, Notifications and idle. Long row texts moved into the row's "?".
- **Choice buttons have even padding everywhere** (Appearance's Switch automatically, the wallpaper display picker, presets, collections and rule days, Displays' display picker, Problems' Hour/Day/Week), and the Mirror image button is framed like the rotation buttons beside it.
- **Dropdowns keep room for their arrow**, so the longest choice no longer runs into it.
- **Banners line up with the cards** on a wide window, and an app page's banner spans the column like uQ's own.
- Rows that had no icon have one (Date and time, Idle, Layouts, layout options, Privacy, Shell). Startup › Apps lays out its rows two to a line like other wide cards; Startup › Background says "Couldn't read the list" instead of a cut-off sentence; the workspace rule hint is no longer cut off.

### Fixed

- **Keyboard shortcuts: "Restart the lock screen if it stops working"** showed its "Always on" text over its keys. It now sits beside the switch, and the reason is in the row's "?".
- The wallpaper Fit pictures could stack one per line instead of sitting in a row.

## [0.3.92] - 2026-12-10

The bridge says which calls fill it when it is too busy.

### Changed

- **When `uqctl bridge` turns the shell's calls away as busy, it says which calls are holding it** (`uqctl bridge: busy, refusing X: 64 calls waiting: GetTheme ×40, Dispatch ×24`), once per busy spell, in the shell's journal next to `SHELL-003`. SHELL-003 shows up at login on some systems, and on its own it doesn't say what filled the bridge.

## [0.3.91] - 2026-12-10

Apps from other distros: uninstall them from the app menu.

### Added

- **Uninstall… for apps from other distros.** An app that bindaru 0.1.24 installed from a .deb or .rpm in uQ's container (`uq-ubuntu`, `uq-fedora`) now has Uninstall… in the app menu's right-click menu. uQ asks first, then bindaru removes the app, its menu entries and, with its last app, the container (`bindaru box remove --entry`). `uqctl` AppOwner reports these as kind `container`.

## [0.3.90] - 2026-12-10

Apps installed more than once, found and tidied.

### Added

- **Apps installed more than once.** uQ notices when the same app is installed in more than one way (from the repos or the AUR, as a Flatpak, a Snap, an AppImage or a .deb/.rpm app in a container) and says so once in a notification. Settings › Problems lists each one with the copy worth keeping and why: the newest version first, then the most trusted source (Arch's own repos, or a Flathub app published by its own developer), then a sandbox; uQ's own apps keep their AUR package. **Remove…** hands a package to bindaru, uninstalls a Flatpak (its settings stay), moves an AppImage and its launcher to the Trash, or has bindaru remove a container app; **Keep all** stops listing an app you keep twice on purpose. In a terminal: `uqctl duplicates`.

## [0.3.89] - 2026-12-09

Privacy: see what is using the microphone, cameras and the screen, and decide which USB devices work.

### Added

- **See what is using the microphone, a camera or the screen.** An amber dot and an icon appear in the bar's status area while an app records sound, uses a camera or a screen is shared; click it for the apps. Sound and screen sharing come from PipeWire; cameras from uqd, which follows `/dev/video*` opens with inotify (no polling). Turn it off in Settings › Privacy.
- **"Allow this USB device?"** With USBGuard (Bindle's "Ask before new USB devices work"), a device plugged in later stays off until you answer: Keep it off, Allow this time or Always allow. A device that is also a keyboard gets a warning. Devices blocked before login are asked about too.
- **Settings › Privacy**, a page of its own: the new indicator, public IP lookup, launch history (moved from Shell), and where USB devices and oysterAV's network privacy are set.

## [0.3.88] - 2026-12-09

Ideas from other distributions' latest releases (Linux Mint 27, CachyOS, COSMIC).

### Added

- **Sleep modes in Settings › Power.** A new Sleep modes card says whether this computer can hibernate, and a Turn on… button switches hibernation on through Bindle (`bindle bindo hibernate on`, a swap file as big as memory, after the password). Once it works, Close the lid and Press the power button also offer Hibernate, Sleep then hibernate (hibernates before the battery runs out) and Sleep and save to disk (a power cut loses nothing). From Linux Mint 27's Sleep Modes page.
- **Hibernate in the power menu** when this computer can hibernate (the shell asks logind each time the menu opens).
- **See a keyboard layout before you add it.** Settings › Input › Keyboard draws the main keys of the layout picked in the Add row, with the Shift character above each, compiled by xkbcommon as for a real keyboard. Show keys on a layout in use shows that one. From Linux Mint 27's layout viewer.
### Changed

- **Crash reports leave out more.** Before a report is shared, Wi-Fi network names, UUIDs (disks', connections') and shortened IPv6 addresses (`fe80::…`) are replaced too, as CachyOS's bug reports now do.

## [0.3.87] - 2026-12-09

uQ draws Qt apps with its own style instead of Kvantum, and starts answering desktop portals itself.

### Added

- **Apps follow uQ's accent colour and Reduce motion.** uqd now serves the Settings portal: Firefox, Chromium, Electron, libadwaita and Flatpak apps read dark or light, the theme's accent colour, Reduce motion and high contrast from uQ, along with GNOME's interface, accessibility, window and privacy settings, and hear about a change at once. Before, the GTK backend gave them only dark or light and contrast.
- **uqd passes on notifications from Flatpak apps.** uqd now serves the Notification portal in place of the GTK backend: it sends each notification to the notification server with the app's ID in the `desktop-entry` hint, so noti-fi and other servers show the app's name and icon, and a click or button runs the app's action. Version 2 of the portal works too: markup bodies and icons sent as a file.

### Changed

- **Qt apps draw with uQ's own style, and Kvantum is gone.** Dolphin, Kate, qBittorrent and other Qt Widgets apps now use uQ's style by default (`native/uq-qstyle`, a Qt plugin in the uq package). It draws them with the theme's colours and corner radius: accent default buttons, check boxes and selected rows, rounded menus and fields, and outlines that keep at least 3:1 contrast in every shipped theme. qt6ct and kdeglobals name `uq`, and open windows follow a theme change at once. uQ no longer writes a Kvantum theme or depends on the `kvantum` package. On update, a qt6ct.conf or kdeglobals that named Kvantum moves to uQ's style, and the `~/.config/Kvantum` config and link uQ made are taken back (a kvantum.kvconfig of your own comes back from its `.before-uq` copy). Appearance → Theme → **Qt app style** chooses between uQ and Qt's plain Fusion; the old "Style Qt apps to match" switch is gone.
- **Releases open their own checksum PR.** After a stable release is published, the release workflow opens "packaging: uq X.Y.Z checksum", which puts the release tarball's checksum into `packaging/uq/` (`scripts/release-checksum.sh`), instead of that being a manual follow-up.
- **No more kitty fallback.** With no terminal chosen on Default apps, uQ uses the first one installed of kyko, kitty, foot, Alacritty, Ghostty, Konsole and xterm: for Super+Return, apps that need a terminal, the desktop menu's Open terminal and KDE apps. kitty is no longer an optional dependency; its docked tabs in look=see>do_ still work. Going back to the default terminal now also names kyko correctly in `xdg-terminals.list`.
- **Settings reads uQ's colour scheme without KDE's colour libraries.** It takes its palette from uQ's own reader (native/uq-theme) and hands Kirigami a fresh copy of the scheme on each theme change, so `kcolorscheme` and `kconfig` are no longer uq's build or install dependencies (Kirigami still brings them in).
- **uQ chooses which program answers each desktop portal.** The session is now `XDG_CURRENT_DESKTOP=uQ:Hyprland`, and uQ ships `uq-portals.conf`, which xdg-desktop-portal reads before Hyprland's file: the file picker and "Open with" go to uQportal (GTK's dialogs without it), Background to uqd, Secret to GNOME Keyring, and the rest as before. At login uqd removes a `~/.config/xdg-desktop-portal/hyprland-portals.conf` that `uqportal enable` or noti-fi wrote, since it would hide uQ's file; your own lines in it move to `~/.config/xdg-desktop-portal/uq-portals.conf`. A file of your own is left, with a note in Settings › Problems (START-007). Log out and back in after updating.

### Fixed

- **Window moves only take workspaces Hyprland can have.** The shell's helper refuses a workspace id above 4294967295 (Hyprland's highest), and a bare number sent as a special workspace's name (`"3"`) is refused instead of moving the window to a special workspace called 3; `special:3` still works.
- **Pins match the dock's way:** `org.telegram.desktop` and `org.telegram.desktop.desktop` count as the same pin in `uqctl pin` and in saved settings, as they already did in the dock. The id is kept as written.

### Documentation

- **The theming review is up to date.** `docs/notes/theming-review.md` now records that F2, F3, F6 and F12 were fixed in #109, F11 in noti-fi 0.27.2, and that satty's half of F30 no longer applies because screenshots are marked up in uQview; it also says why GTK 3's `settings.ini` is left alone.

## [0.3.86] - 2026-12-08

Apps' window rules can set how their workspace looks, and the shell copes better when things go wrong.

### Added

- **Rules from apps can set how their workspace looks.** An app's window rule may ask for a layout, gaps and no animations on the workspace it sends windows to (a `[window_rule.workspace_look]` table; see docs/integrating.md). romforge uses it so the game workspace is full-screen master, with no gaps and no animations, while its rule is on. Turning the rule off takes the look away again, and a layout or workspace rule you set yourself for that workspace always wins. The shell's layout name follows it.

### Security

- **serde_json 1.0.157** (RUSTSEC-2026-0649, RUSTSEC-2026-0650): a `RawValue` read from a `Map` is checked to be valid JSON, and nested `RawValue` input can no longer overflow the stack.

### Fixed

- **Pinning `firefox` and `firefox.desktop` no longer pins the app twice.** `uqctl pin add` and `pin remove` treat the two names as the same app, and a saved list that has both keeps one.
- **`uqctl notif backend` only accepts names that work:** auto, notifi, builtin, swaync, mako or dunst. Anything else (such as `shell` or `none`) is refused with the list.
- **`uqctl idle set lock -5` explains what's wrong** instead of failing to read the command line.
- **Launch counts are saved again if a save fails after clearing them**, and an app already at the highest count no longer causes a save.
- A latitude or longitude that rounds to zero is saved as `0`, not `-0`.
- **Grouped windows and shadows follow the theme.** Window groups' borders and tab bar use the theme's accent, border, surface and warning colours and its interface font, instead of Hyprland's defaults. Window shadows are lighter in light themes.
- **Easier to read in more themes.** The login screen's clock sits on a soft backing so it stays readable on any wallpaper; the "Click a window to choose it" hint is on a card, so it is readable in light themes; the power menu's "now" button text contrasts with its colour in every theme; and the fallback area picker for screenshots (slurp) uses the theme's colours.
- **Small corners and small text no longer go wrong with tiny theme values.** Window tabs and arrows in the bar use the theme's control corner size, which never goes below zero, and the launcher's small text never drops below one pixel.
- **Settings:** drop-down boxes put their padding on the correct side in right-to-left languages, and controls drawn by Kvantum change colour with the theme without restarting Settings.
- **The shell's helper (`uqctl bridge`) no longer hangs on when the shell has gone.** If it can't write to the shell any more, it stops at once instead of waiting for its input to close.
- **A flood of requests gets a quick "busy" answer instead of a stall.** When 64 calls are already waiting, the next one is refused straight away with the error `busy`, so the shell isn't left waiting on it.
- **uqd's events keep arriving after a hiccup.** If the helper's subscription to uqd's signals ends while uqd is still running, it subscribes again. A settings change with broken JSON is skipped instead of reaching the shell as an empty value.
- **Launching an app never waits long on uqd.** Counting the launch for the app menu now gives up after 2 seconds instead of 20. A launch with more than 256 arguments, over 64 KiB of arguments or a NUL character in them is refused.
- **Public IP lookups that were too soon run later instead of not at all.** A lookup asked for within 60 seconds of the last one now waits out the gap.
- **Weather, place search and the public IP lookup read at most 256 KiB** from the server, like stocks and news.
- **Widgets and Settings pages that wait for an app's bus name no longer wake on every app that joins or leaves the bus.** Each name is followed on its own, and a name nothing waits for any more stops being followed.
- **Restoring a minimised window goes back to the right workspace** after it was minimised more than once: the old workspace mark is cleared each time.
- **The VPN shown on the bar survives a brief NetworkManager or Tailscale hiccup, and clears when one lasts.** The shell asks again twice, two seconds apart, keeping the VPN on screen meanwhile. If the error lasts past about ten seconds it shows no VPN and goes back to its normal checks, instead of running `nmcli` or `tailscale` every two seconds for as long as the error lasts.
- **One turn of the mouse wheel is one step** on the bar's media and volume buttons. A smooth-scrolling mouse or touchpad no longer skips several tracks or jumps the volume.
- **A pinned app is the same app with or without `.desktop` in its name.** An app pinned as `firefox.desktop` no longer stays in the app menu island while it's open, and its window menu shows it as pinned. Apps whose own name ends in `.desktop` (Telegram) still launch from their pin.
- **The shell reads its settings again if uqd wasn't ready at login**, waiting a little longer each time, instead of running with defaults (and refusing pin changes) until something else changed a setting.
- **When `uqctl bridge` is too busy to take a request, the shell treats it as a failed request** and logs it once (`SHELL-003`), not once per request. Failed launches, window actions and setting changes from the bar are now logged instead of passing silently.
- The island editor's weather city search drops a lookup still in flight when you switch to another island.
- **A mistake in a hand-edited `state.toml` costs only that setting.** A value of the wrong kind or out of range (say `temperature = "warm"` under `[night]`) now loads as its default on its own, with a `STATE-002` line in the log; the other settings in the same table are kept. Before, the whole table (all of Night light, or all of the idle timings) went back to its defaults.
- **Launch counts of Flatpak apps and apps in subfolders survive a restart.** uqd's startup tidy-up also looks in Flatpak's app folders when the session doesn't list them, and finds entries such as `kde4/app.desktop`. It also trims a hand-edited list to the 2048 most-used apps.

## [0.3.85] - 2026-12-06

uQ 0.3.84's icons and wallpapers, now released.

### Fixed

- **0.3.84 was never published.** Its release build stopped because uq now needs `uq-icons`, which comes from the AUR. The build makes `uq-icons` from the same source first, so this release carries everything listed under 0.3.84.

## [0.3.84] - 2026-12-06

uQ's own icons and wallpapers, in your theme's colours.

### Added

- **uQ Ring is the default icon theme for every uQ theme.** `uq` now depends on `uq-icons`. Icons the pack doesn't draw (the bar's status icons, most third-party apps) still come from Papirus in the same light or dark variant, so they look as before. A pack picked in Settings still wins.
- **Three uQ icon packs: uQ Ring, uQ Island and uQ Line** (the new `uq-icons` package, CC0). Ring puts every app inside the uQ mark's ring and tail in the theme's accent; Island uses rounded tiles like the bar's islands, each app in one of the theme's colours; Line is quiet line icons in the theme's text colour. Each covers uQ's own apps, common apps and settings, folders, drives and file types (209 icons), and falls back to Papirus (then Breeze, Adwaita and hicolor) for the rest. They lead the gallery in Settings › Appearance › Cursor and icons, tagged CC0, with Install and use (Bindle module `icons-uq-ring`, `icons-uq-island` or `icons-uq-line`).
- **Icon packs that follow the theme.** Each uQ pack is drawn in every uQ theme's colours, light and dark. uQ uses the folder for the active theme, so the icons change when you change theme or switch between light and dark. Any icon theme can do the same by shipping `<name>-<theme>-<variant>` folders. Those per-theme folders are marked hidden, so the plain Icon theme list doesn't show them. For a theme of your own, the uQ packs use their Graphite colours.
- **uQ's own drawn wallpapers, in your theme's colours.** Five styles (Orbit, Islands, Contour, Aurora and Weave) drawn from each uQ theme's palette, light and dark, in the new **uQ** collection of Settings › Wallpaper › Collection (uq-wallpapers 1.1.0, CC0). A picture from it follows the theme: change theme or switch between light and dark and the wallpaper changes with it, on the desktop and in Settings' previews. A theme of your own gets the Graphite colours.
- The art is drawn in code (`art/`, `scripts/build-icon-pack.sh`), with no picture sources and no image model, and is tested in CI.

## [0.3.83] - 2026-12-06

uQ has event sounds (six free sound packs, a Sounds tab in Settings, a low-battery warning) and its own CC0 wallpapers with slideshow rules.

### Added

- **Sound packs.** Six packs ship with uQ, all CC0 (free for anyone): uQ (the default; soft pings and pops), Chime (tuned marimba and glockenspiel notes), Calm (water drops, wind chimes, wood), Desk (paper, latches, a typewriter bell), Retro (8-bit blips and coins) and Signal (synthetic beeps). Each has a sound for every standard event name, so GTK and other apps that play sounds use the pack too. Where each sound comes from is in /usr/share/licenses/uq/SOUNDS.md.
- **Settings › Sound › Sounds.** One switch for all event sounds, how loud they are, the pack (with a Listen button for each), and nine groups (notifications, alerts, log in and lock, devices and power, desktop feedback, windows, downloads, terminal, buttons) that each turn on or off. Every event can play the pack's sound, no sound, another pack's sound or a sound file of your own. Window and button sounds start off.
- **Sounds in the desktop.** The volume keys click, screenshots have a shutter, recordings start and stop with a sound, and logging in, logging out, locking, unlocking, waking from sleep and plugging the charger in or out each play their sound.
- **Low-battery warning.** At 10% and again at 5% on battery, a notification says how much is left and about how long, with its sound. Each warns once per discharge.
- `uqctl sound play|file|list`: play an event sound as Settings says, show which file it would play, or list everything.
- **uQ's own wallpapers.** The new `uq-wallpapers` package (optional, from the AUR) holds 46 pictures that anyone may use freely (CC0): 32 photos from Wikimedia Commons' reviewed Quality images and 14 paintings and prints from the Cleveland Museum of Art's open access collection, sized for screens up to 4K. They come in folders for morning, day, evening and night, the four seasons, landscapes, sea and lakes, cities, leaves and flowers, and paintings, so any of them works as a slideshow. Settings › Wallpaper › **Collection** shows them; a click uses one, **Use as a slideshow** uses a whole collection. Credits are in `/usr/share/uq/wallpapers/CREDITS.md`.
- **Wallpaper rules.** Settings › Wallpaper › **Changes**: show another picture or slideshow at a time of day, on dates, on days of the week, or while the theme is dark or light, the computer is on battery or plugged in, or Do not disturb is on. Every condition in a rule must hold; the first rule that fits wins. Ready-made sets over the collection: Time of day, Seasons (also for the southern half of the world), and Light and dark. `uqctl wallpaper preset`, `rules` and `collection` do the same from a terminal.
- **Slideshows shuffle and change at moments, not only on a timer.** A slideshow can show its pictures in a random order, change only at the moments you pick (the timer can be off), and also change at each login, after waking from sleep, or when the screen locks. Screens spanned by one picture stay in step.

## [0.3.82] - 2026-12-06

Popular icon packs, one click away, each with its licence.

### Added

- **Icon packs in Settings › Appearance › Cursor and icons.** A gallery of nine popular packs: Papirus, Breeze, Adwaita, Tela Circle, Tango, Colloid, Qogir, WhiteSur and Kora. Each tile gives the pack's licence; Tango, the one in the public domain, carries a CC0 tag (the others use free licences: GPL, LGPL or CC-BY-SA, and install as their own packages). An installed pack shows six of its icons and a Use button, which picks its light or dark folder to suit the current look; the pack in use is framed. **Install and use** has Bindle install the pack (`bindle apply --only --with icons-<pack>`, Bindle 0.1.84), shows Bindle's progress on the tile, then uses it. If it fails, the tile says why, with a Copy icon for Bindle's lines. Searching Settings for "icon pack", "papirus", "tango" or "cc0" finds it.

## [0.3.81] - 2026-12-06

Buttons on app pages that ask "Are you sure?" work again.

### Fixed

- **A page command that asks first never asked.** uQ Settings raised the "Are you sure?" question before the page knew the request was its own, so the page dropped it: the button showed "Working…" for ever and nothing ran. It hit every confirmed command without a preview, such as crumBS's Clean up, Move to trash and Put back. The question is now queued like every answer, so it reaches the page after the request id.

## [0.3.80] - 2026-12-06

Logging out no longer leaves a problem behind in Settings › Problems.

### Fixed

- **Controller support no longer "fails" at every logout.** When Hyprland closed, uqpad logged PAD-001 ("Controller support stopped") as an error and exited with a failure, so systemd marked it failed and Settings › Problems listed it after each logout or shutdown. The compositor hanging up is the session ending: uqpad now stops quietly with an info line and exit 0. A broken connection while the session runs is still PAD-001.

## [0.3.79] - 2026-12-06

The keyboard starts where you type in popups and dialogs, and F12 opens kyko's drop-down reliably.

### Fixed

- **The keyboard starts where you type.** A focus review of every popup, dialog, field and button found a few that opened with nothing to type into or press:
  - The Status island's dropdowns (network, sound, Bluetooth, battery) opened with the keyboard on the popup itself, so Up/Down, Space and Enter did nothing until Tab. They now start on the first control, and move to the first network or VPN when it shows up a moment later. The media popup starts on Play/Pause.
  - Settings: the Wi-Fi password dialog now starts in the password field, the "Type ERASE" box of Factory Restore in its field, a new shortcut of your own at its name, and "Fix this app" (when uQ couldn't tell the app) on the app list.
  - The password prompt for admin rights puts the keyboard back in the password field after you pick another account, and when a second request follows the first.
- F12 could open kyko's drop-down and close it again at once when uQ's own shortcuts hadn't been written yet (the fallback F12 in base.lua): kyko didn't recognise that bind as uQ's and added a second F12 of its own. The fallback now carries the name kyko looks for.
- New live checks on Hyprland for what earlier ones didn't open: the desktop's right-click menu, the screenshot area picker and kyko's F12 drop-down (keys go to them and never to the window behind, Esc or F12 closes them, and the window has the keyboard again), and the lock screen (typing reaches its field at once, a wrong password keeps the field ready, the right one unlocks for real through PAM, and the keyboard goes back to the window).

## [0.3.78] - 2026-12-06

Every app in the app menu has a right-click menu, and the app menu button shows the uQ mark.

### Added

- **A right-click menu for every app in the app menu.** Right-click an app (or press Shift+F10 or the Menu key on the one picked) for: **Open**; the app's own actions, such as a browser's New Private Window; the actions other apps add for it; **Add to favourites** or **Remove from favourites** (favourites are the apps pinned to the bar); and **Uninstall…**. The same menu is on apps in look=see>do_'s results. Arrow keys, Enter and Esc work in it.
- **Uninstall… goes the safe way.** For an app from a package, uQ opens bindaru at that package, and bindaru shows what goes with it and asks before anything is removed. For a Flatpak, the menu asks "Uninstall Paint Studio? Its settings and files stay." and then removes it (Flatpak asks for a password when it was installed for every user). uQ's own apps (uQ Settings and the rest of uq, Bindle, bindaru) don't offer Uninstall…, and neither do launchers you made yourself.

### Changed

- **The app menu button shows the uQ mark.** The three lines (☰) at the left of the bar are now uQ's own mark, the Q holding a u from the desktop backdrop and the login screen, drawn in the theme's accent colour. It follows every theme, dark or light, and turns to the accent's text colour when the menu is open. The mark is drawn once in `shell/logic/mark.js`, which the backdrop now shares.

## [0.3.77] - 2026-12-06

Esc closes any popup window, floating windows without a close button get one, and Windows drives use the new NTFS driver.

### Added

- **Esc closes popup windows, and every floating window gets a way to close.** Esc still goes to the app first, so a dialog that closes itself on Esc does just that. If the app leaves its popup (a dialog, or another window of an app that already has one) open, a hint says "Press Esc again to close", and a second Esc within a moment closes it, the way its own close button would. An Esc that the app used for something else, closing a menu or list inside the dialog, never closes the dialog. Terminals, games, video and anything under the launcher or a drop-down terminal are left alone. Settings › Shell › Windows has "A second Esc closes it" (the default), "Close it at once" and "Leave it to the app".
- **uQ's own close button on floating windows that have none.** Hyprland draws no title bars, so Qt and KDE dialogs, uQ's own apps, terminals and X11 apps had no X when floating. uQ now puts a small round close button in their top-right corner; apps that draw their own (GTK, Firefox, Chromium and Electron apps, Telegram, Steam) are left as they are. It can be turned off in Settings › Shell › Windows. A new live check on Hyprland presses real keys and clicks the button.

### Changed

- **Windows (NTFS) drives open with the kernel's new NTFS driver.** Linux 7.1 added a new built-in NTFS driver, and Arch builds it. uQ now asks the disk service to try it before the older ntfs3 driver, for every file manager. The difference matters for a drive Windows left hibernated or with Fast Startup on: the new driver opens it read-only, so nothing Windows still holds is lost, while ntfs3 opened it for writing. On kernels without the new driver, ntfs3 is used as before. Tested on Arch's 7.3 kernel with real NTFS, exFAT and FAT images.
- uQ now suggests `ntfsprogs`, `exfatprogs` and `dosfstools` (format, rename and check NTFS, exFAT and FAT32 drives) and `udisks2`. Arch moved mkfs.ntfs and ntfsfix out of `ntfs-3g` into `ntfsprogs`.

## [0.3.76] - 2026-12-06

The lock screen can't quietly stop locking, comes back after a crash, and stops trying fingerprints after repeated misses.

### Security

- **The lock screen can no longer quietly stop locking.** When another locker (such as hyprlock) took over the lock, Hyprland 0.57 doesn't tell uQ's lock screen, so it kept running with no lock. Its service still looked active, so every later lock (Super+L, idle, lid close, sleep) did nothing until the next login. Now uQ checks three seconds after every lock request that the session is really locked. If the lock screen is running without a lock, uQ restarts it. If the session is still open after that, or the lock screen can't run at all (the service failed, was skipped or is missing), hyprlock locks instead. Without hyprlock, a critical notification says the screen didn't lock (problem LOCK-001), not just a line in the log. The lock screen also starts over by itself when its lock ends without an unlock, or when the compositor doesn't confirm it within 15 seconds.
- **A crash while locked no longer strands you on Hyprland's "lock missing" page.** start-hyprland brings a crashed Hyprland back locked but in safe mode, without uQ's config, so nothing started the lock screen again and only a TTY could get you back in. A new lock guard (uq-lock-guard.service, `uqctl lock-guard`) keeps running across the crash, finds the new Hyprland, sees it locked with no lock screen and starts uQ's lock, which may now always take over a dead lock. The same guard locks before sleep and on logind's request while the shell is restarting, holding its own sleep delay until Hyprland reports the session locked.
- **Fingerprint unlock stops after repeated misses.** After 3 rounds of wrong fingers (up to 9 scans) the lock screen turns the fingerprint off and asks for your password, instead of letting the sensor be tried for as long as the lock lasts.
- **The login screen shows only PNG and JPEG avatars.** Any local account can set its own picture, and the login screen decoded whatever format it was in. It now checks each picture's first bytes and shows the initial instead for anything else, so no other image decoder runs on the login screen.
- **The login screen's failure count stays in a folder of its own.** When its usual state folder can't be written, the login screen now refuses a folder or link someone else made first under the runtime folder and uses a private one instead.

### Added

- **A live check of the real lock screen.** The new CI job "lock" runs uQ's lock screen and its PAM stack on a real Hyprland and types at it with a kernel keyboard: keys never reach the desktop while locked, a wrong password keeps it locked, kill -9 of the lock keeps it locked and a new lock takes over, the right password unlocks, and a denied lock now exits instead of idling.

## [0.3.75] - 2026-12-06

Apps that ask to start at login or run in the background now can, and Settings › Startup controls them.

### Added

- **Apps can ask to start at login, and you stay in charge.** Flatpak apps (Discord, Telegram, Spotify and others) turn on their own "start at login" or "keep running in the background" through the desktop portal's Background portal, which uQ never offered: their switch failed or did nothing. uqd is now uQ's Background portal backend, so the request goes through: the app's entry appears on Settings › Startup marked **The app asked to start at login**, with its own icon, and uQ starts it at login like any other. Turn it off there and it stays off, even when the app asks again. An app that asked without a command is started the way its own desktop file starts it.
- **Settings › Startup › Background.** Lists the apps that asked to run in the background with no window open, and lets you turn each one off. An app turned off is closed the next time it runs with no window, and can't turn on its own start at login. The first time a Flatpak app keeps running with no window, uQ allows it and says so in one notification.

## [0.3.74] - 2026-12-05

The mouse works in popups again.

### Fixed

- **Rows and tabs light up under the mouse again.** Island dropdowns, the uQ Island Menu, the Control Center, the power menu, the clipboard and the other popups stopped reacting to the pointer: nothing was lit as hovered, and the Control Center's tabs were awkward to use without the keyboard. The layer that lets a game controller walk a panel sat above everything in it, and on Qt 6.12 it took the hover from every row and tab below it. It now listens from underneath, so the pointer reaches the rows again. A new live check on Hyprland moves a real pointer over an island menu row and a Control Center tab, and clicks a tab.

## [0.3.73] - 2026-12-05

Telegram opens again.

### Fixed

- **Apps whose id ends in `.desktop` open again.** Telegram's id is `org.telegram.desktop` (its file is `org.telegram.desktop.desktop`). The app menu and look=see>do_ pass ids without the `.desktop` suffix, and uQ took one that already ended in `.desktop` as a file name, so it looked for a file called `org.telegram.desktop` and said "Couldn't open Telegram: no app called org.telegram.desktop". uQ now tries the id as written, then with `.desktop` added. The same fix covers app actions in the right-click menu, Startup apps and session restore.
- **Such apps also get their launch counts, per-app fixes and scopes right.** A launch is now recorded, matched to its Compatibility fix and named under the installed file's name, so Telegram's launches count towards its place in the menu (they were counted as `org.telegram` and pruned at login) and a fix set for it in Settings applies.

## [0.3.72] - 2026-12-05

Updating uq no longer leaves Hyprland in emergency mode.

### Fixed

- **An update of uq (bindleUP, paru, pacman) no longer drops every shortcut.** Hyprland reloads whenever a file its config `require`d changes, and pacman replaces `/usr/share/uq/hypr/base.lua` by removing it and writing it again, so each update reloaded into a missing file, stopped at the first line and kept only Hyprland's three emergency shortcuts. uqd's recovery (HYPR-005) could miss it, and it never came back for a version it had already reloaded for, such as a reinstall or a downgrade and upgrade in one session. `~/.config/hypr/hyprland.lua` now runs `base.lua` with `dofile`, which Hyprland doesn't watch, so an update doesn't reload Hyprland at all; the new `base.lua` is read at the next reload or login. If a reload ever finds `base.lua` missing, the error is raised after `generated.lua` has bound every shortcut, so it shows as a config error and uqd reloads once the file is back, instead of emergency mode.
- **The old `hyprland.lua` is replaced for you.** uqd (at login) and `uqctl setup` (which bindleUP runs after a uq update) swap the old three-line file for the new one when it is exactly uQ's; a file you edited is left alone.
- **uqd's recovery is sturdier.** A file pacman wrote again counts as a new version even with the same time and size (it is a new inode), its once-per-version memory is cleared after every clean reload, time spent waiting for pacman no longer counts against its two minutes, and it logs when it gives up.
- **Flatpak apps keep following the theme after it changes.** uQ gave Flatpak apps read-only access to `~/.local/state/uq/theme`, but uqd swaps in a new `theme/` folder on every change, so an app that was already open kept seeing the old, deleted one until it restarted. The global Flatpak override now grants the folder above it (`~/.local/state/uq`, read-only) and takes out the old entry uQ wrote. Any entry you wrote yourself is kept.
- **App kits for Flatpak builds: uq-theme 1.2.0 and uq-consts 1.2.0.** Inside a Flatpak an app's `$XDG_STATE_HOME` is its own folder under `~/.var/app`, so a Flatpak build of a uQ app looked for the theme there and never found it. The kits now read the host's folder (`$HOST_XDG_STATE_HOME`, else `~/.local/state`) when `$FLATPAK_ID` is set. Outside Flatpak nothing changes.

### Tests

- `tests/live/upgrade-in-container.sh` (CI job `upgrade`): real pacman upgrades, downgrades and reinstalls of a package owning `base.lua` under a real Hyprland 0.57 with this checkout's uqd. With the new file the shortcuts never drop; with the old one uqd brings them back after every update; a reload while `base.lua` is missing keeps the shortcuts.

## [0.3.71] - 2026-12-05

Every error, code and id can be copied.

### Added

- **A copy button beside every error, code and id.** Error lines in the shell (bar menu and editor, app menu, look=see>do_, Control Center groups), Settings error cards (which every app page uses), problem and crash rows on the Problems page, and the save and preview errors in Settings editors now carry a small "Copy to clipboard" icon. It copies exactly what the line says, ticks for a moment, and uses the shared selected/hover look. Field hints, "no matches", wrong-password and lock screen lines have none.
- **New kit `native/uq-copy` 1.0.0.** `UqCopy.qml` (the button), `UqErrorLine.qml` (an error label with its copy button), `UqCopyAction.qml` (a Kirigami action for `InlineMessage`) and `uq_copy.py` (GTK 4 and PyQt6 helpers). Apps vendor it unchanged; `check-uq-native.sh` knows it.
- **Widgets get `ctx.ErrorLine` and `ctx.UqCopy`.**

### Tests

- QML tests for the kit, the shell's ErrorLine and Settings' copy buttons (clipboard contents checked), Python tests for `uq_copy.py`, and a check that the shell and Settings copies match the kit.

## [0.3.70] - 2026-12-04

look=see>do_ shows a file in its folder.

### Added

- **Shift+Enter on a file shows it in its folder.** On any file or folder row of look=see>do_ (a name search, a search inside files, a typed path), Enter still opens it and Shift+Enter now opens the file manager on the folder it is in, with it picked. The line under the results says so while such a row is chosen. It follows the default file manager: uQportal and Dolphin are started with `--select`, any other one is asked through `org.freedesktop.FileManager1`, and when none answers the folder just opens.

### Tests

- The live look=see>do_ check presses Shift+Enter on a typed file and reads what the file manager was asked.

## [0.3.69] - 2026-12-04

Reset, backups and restore points cover the controller and the clipboard.

### Fixed

- **"Reset all settings" left two pages as they were.** The controller's settings (Settings › Controller, `uqctl pad config`) and the clipboard's (Settings › Clipboard, `uqctl clip config`) live in their own files, `~/.config/uq/uqpad.toml` and `uqlip.toml`, and a reset didn't touch them, a settings backup didn't hold them and a restore point didn't bring them back. Now a reset puts both back to how uQ comes, a backup file holds them, and every restore point keeps a copy, so the point a reset saves first brings them back too. The two services pick the change up at once. A backup or a restore point saved by an older uQ has no copy, and bringing one back leaves these two as they are. Clipboard history itself is not a setting and stays.

### Tests

- A check changes every switch and number of every settings section through a real uqd, then proves that a reset returns all of them to the defaults and that a backup file and a restore point each bring all of them back. A setting added later is covered without changing the check.

## [0.3.68] - 2026-12-04

Every menu marks a choice the same way.

### Changed

- **One look for a choice, everywhere.** The selected or current option is a solid fill in the accent colour with a frame. An item under the pointer is the same fill and frame seen through, and so is the item the keyboard is on, with the frame at full strength. This holds for the uQ Island Menu and every island's popup and settings, tray menus, the desktop's right-click menu, the app menu (categories and apps), look=see>do_ results, the clipboard list, the Control Center (tabs, theme and profile chips, power modes, Wi-Fi networks, Bluetooth and sound devices), the notification centre, the power menu, the password prompt, the login screen, and in Settings the sidebar, search results, every drop-down list, pop-up menus and the default-app pickers. Before, a selection was grey with an accent frame in one menu, plain grey in the next and solid accent in a third, and hover was one of three greys.
- A row that is the choice in effect shows as solid, not only with a ✓: an island's text style, size and clock style, the place on the bar, the sort order, Light or Dark in the desktop menu, a ticked or chosen row of a tray menu, the connected Wi-Fi network and Bluetooth devices, and the sound device in use.
- The fade between the two is the shell's quick one, and there is none under Reduce motion.

### For apps

- uq-consts 1.1.0: a `select` group (the frame's mix, the see-through strengths, the frame's width), the same colours in `UqThemeBase.qml` (`selectFill`, `selectText`, `selectFrame`, `hoverFill`, `hoverFrame`), and `UqPick.qml`, the component that paints a choice. The shell's own `UqPick` is held to it by a test.

## [0.3.67] - 2026-12-04

An audit of the uQ Island Menu, the Bar islands dialog and the edit panel at the bottom of the screen.

### Added

- **Settings for this island** in the uQ Island Menu (a right click on an island): edit mode comes on with that island's settings open, instead of Edit Islands and then finding it.
- **Undo** for the bar: Ctrl+Z in edit mode, an Undo button on the edit panel and in the Bar islands dialog, and "Undo the last change" in the uQ Island Menu. It takes back the last thing changed from the bar (an island removed, moved or resized, an option, a reset), up to 30 steps since the shell started, and chooses again the island that was chosen then.
- **Place on the bar** in every island's settings: Left, Centre or Right, beside Move left and Move right. Before, an island added from the dialog always went to the end of the right zone and could only be dragged or stepped from there.
- **Show in the bar** for two islands that had no options: App menu, workspaces and dock (Workspaces, Pinned apps) and Status (Network, VPN lock, Bluetooth, Sound, Battery, What is playing). The settings are `shell.bar.options.system` and `shell.bar.options.status`; everything is on by default.
- Notifications: "Always show the latest summary" in the island's own settings (the same switch as in Settings › Shell).
- An island added from a right click on the bar's empty space lands where the bar was clicked (it went to the left end of the right zone).
- A dock icon's right-click menu (Pin, Unpin) offers the uQ Island Menu, and a dock icon that can't be pinned opens it.

### Changed

- The edit panel at the bottom of the screen has Undo where Reset the bar was. Reset the bar is in the dialog (All islands) and in Settings › Shell, and Undo puts the bar back after it.
- The Bar islands dialog lists under "Add to the bar" only the islands that aren't on the bar (it listed every island type, so each island on the bar had two rows).
- Settings › Shell: Reset the bar sits under Bar, beside Edit the bar (it was under Windows).

### Fixed

- **An island's settings popup cut its right edge off.** The popup was as wide as its widest row wanted, while its rows were laid out wider: "On", "Off", the ticks of the clock's style and date, "Delete" and the font box ran past the frame.
- An island's settings popup on a short screen (a 768-line laptop) ran off the bottom. It now scrolls, as the dialog's two columns do; each shows a thin bar when there is more, and follows the keyboard.
- With the Bar islands dialog open, the edit panel was under the dialog's dim: it looked switched off, and a click on Done only closed the dialog. It stays lit, and while the dialog is open it shows only what works then (Close the list, Undo, Done).
- The dialog uses the height the screen has (it stopped at a fixed height and scrolled with room to spare).

## [0.3.66] - 2026-12-04

### Added

- **Clock styles.** The bar's clock can draw the time six ways: **Digital** (as before), **Digital, blinking colon** (the colon fades out and in once a second), **Flip clock** (each figure on a card that flips over when it changes), **Clock face** (a small dial with hands, also at the Icon size), **In words** ("Half past two", to the nearest five minutes) and **Binary** (columns of dots for 8, 4, 2 and 1). Choose one in the clock's own settings on the bar (edit mode) or in Settings › Date and time › Clock in the bar › Style. "Show seconds" adds seconds cards, a second hand or seconds dots. With Reduce motion on, cards change without flipping and the colon stays lit. The setting is `shell.bar.options.clock.style`.

### Fixed

- Prebuilt `-bin` packages keep their licence under their own name (`/usr/share/licenses/<package>-bin`) instead of the source package's. `packaging/aur-bin/mkbin.sh` writes the move; the shared workflow's file comparison allows for it.
- A release whose own `SHA256SUMS` lists a package that the shared -bin workflow then replaces with its build gets that line corrected, so the list and the asset agree.

## [0.3.65] - 2026-12-04

### Fixed

- **The mouse wheel only scrolls in Settings.** Scrolling a page with the pointer passing over a drop-down box, slider, number box or row of tabs changed that setting: the wheel went to the control instead of the page. On every page, an app's included, the wheel now scrolls the page and never changes a control. An open drop-down list still scrolls with the wheel.

### Added

- `native/uq-wheel` 1.0.0: the same guard as a kit for the apps' own windows (Qt Quick, Qt Widgets in C++ and in Python). `scripts/wheel-live.sh` turns a real wheel over each kind of control in a headless session; CI runs it.

## [0.3.64] - 2026-12-04

### Fixed

- **Removing uQ no longer leaves dead links behind.** uQ switches its boot and shutdown banner on when it is installed, but removing the package left five links to the removed units in `/etc/systemd/system/*.wants`. They are now taken away with the package. Swapping between `uq` and `uq-bin` keeps the banner on.
- **`uqctl wallpaper set` refuses a file that isn't a picture.** It took any file (a text file, a video), which the wallpaper cannot show. It now checks the file is a JPEG, PNG, WebP, JPEG XL or AVIF picture, the kinds the wallpaper shows, and says so otherwise.
- **Release builds of split packages make their -bin package.** The shared AUR -bin workflow
  stopped with "already been built" when an app's release handed it the packages next to the
  PKGBUILD (XZram, hauler).

## [0.3.63] - 2026-12-03

### Fixed

- **No more "Failed to resolve user 'greeter'" after installs.** On a system without greetd (it is optional), uQ's folder for the login screen named a user that didn't exist, so pacman's last step printed that line and "error: command failed to execute correctly" after every install or update. uQ now declares the `greeter` user itself, with the same line greetd uses.
- **Apps opened from a Settings page count toward the launcher's ranking.** "Open" buttons on app pages (and `uqctl launch name.desktop`) counted launches under `name.desktop`, which the launcher never looked up. Each app now has one count, and counts kept apart by earlier versions are added together at the next login.
- **`uqd --help` and `uqlip --help` no longer start a second copy.** uqd, uqlip and the settings helper answer `--version` and `--help` and leave; `uq-session --help` says what it is instead of starting Hyprland.

### Changed

- The family check (`compat/compat.py aur`) also looks at the prebuilt `-bin` packages on the AUR: one at the same version as its source package has to refuse the same partner versions. It found romforge-bin without them.
- `docs/companion-pages.md` lists all nineteen app pages (uQbit, the file picker and kyko were missing).

## [0.3.62] - 2026-12-03

### Changed

- **Dates and times go through jiff.** chrono and chrono-tz are no longer maintained, so the light/dark schedule, the night light, the world clock, news dates, history and reports use jiff, and sunrise and sunset are worked out by uQ itself (the same NOAA equation the `sunrise` crate used). Saved schedules and state read as before. cargo-deny now runs with no ignored advisories.
- **One HTTP stack with the apps.** The weather, news and stock fetches use reqwest 0.13 with rustls on ring, as hauler does.
- **Smaller, faster binaries.** Release builds use thin LTO and one codegen unit, and are stripped.
- **qt6ct is optional.** plasma-integration (a dependency) themes Qt apps; qt6ct is only the fallback where it is missing. The Qt 5 optional dependencies (plasma5-integration, kvantum-qt5) are gone: AV-Morning-Star, the last Qt 5 app, moved to Qt 6.

## [0.3.61] - 2026-12-03

### Added

- **The Security island says when protection is gone.** With oysterAV 0.10.0's tamper protection, the island no longer just hides when something is wrong. If oysterAV's program disappears while its protection was on, the island stays on the bar, turns red and reads *oysterAV missing*. If oysterAV is installed and tamper protection is off, it reads *Protection is off*, and the first row of its popup turns it on (it asks for an administrator's password). Each sends one critical notification and shows up in Settings › Problems (`SEC-001`, `SEC-002`). Removing oysterAV after turning protection off yourself hides the island as before.

## [0.3.60] - 2026-12-03

### Changed

- Dolphin starts from its most informative settings, set once (a later change in Dolphin is
  kept): the full path in the location and title bars, tooltips on hover, a full-width status
  bar with the zoom slider and free space, archives browsed as folders, folder sizes as the
  size of everything inside, exact dates and times, "Copy To" and "Move To" in the right-click
  menu, and the Details view with Size, Modified and Type columns.
- Dolphin's Places panel gets more quick links, once: Videos and Projects (when the folders
  exist), Root, Recent Files and Recent Locations.
- uQ depends on `kio-admin`: Dolphin's "Open as Administrator" and "Act as Administrator" are
  there by default.

## [0.3.59] - 2026-12-02

### Fixed

- **"Run on" in Fix this app reaches Electron apps again.** Electron 38 dropped the `ELECTRON_OZONE_PLATFORM_HINT` variable uQ set, so choosing Wayland or X11 for an Electron app (Discord, VS Code, Obsidian, Slack…) did nothing. uQ now also adds Electron's `--ozone-platform=` flag (and the size flag), as it does for Chromium browsers. The hint under Run on says that on X11 files can't be dragged out of the app into most other apps.
- **uQ warns when files dragged out of browsers and Electron apps would drop as nothing.** They hand the file over through the Documents portal, and Dolphin and other Qt apps read it from there without falling back. uqd asks the portal for its folder at login (which also starts it) and logs START-005 for Settings › Problems when it doesn't answer.

### Added

- **A live check for dragging files out of Electron apps** (`scripts/electron-dnd-live.sh`, CI job `electron-dnd`): a stand-in Electron app drags files into Dolphin, a Qt and a GTK app on headless Hyprland, then checks input after an aborted drag. On Hyprland 0.57 an Electron app under XWayland can't drag into any Wayland app (Hyprland only bridges drags the other way), so uQ keeps Electron on Wayland.

## [0.3.58] - 2026-12-02

### Changed

- Dolphin feels more at home on uQ: the Places panel gets Screenshots under Pictures (once; remove
  it and it stays gone), the right-click menu loses Plasma's Activities submenu (uQ has no
  activities), and the Terminal panel (F4), which only said "Konsole is not installed", is hidden
  until Konsole is. Shift+F4 still opens uQ's terminal.
- **PDFs open in uQview.** uQview 0.2.0 reads PDFs, so Settings › Default apps offers it (marked as a uQ app) for PDF documents, and at login uQ gives it PDFs when you have never chosen an app for them, as it does for pictures, videos and music.

### Fixed

- **Dolphin's "Open with › Other application…" lists your apps.** Outside Plasma, KDE apps showed an empty "Choose application" window, because only Plasma's session names the menu file they read the list from (KDE bugs 486184 and 486209, a common report on Hyprland). uQ's session now sets `XDG_MENU_PREFIX` to the menu that is installed (Plasma's, else Arch's) and rebuilds KDE's app cache at login. A prefix you set yourself, or your own `applications.menu`, is kept.
- **Screen sharing works on an install without Bindle.** `xdg-desktop-portal-hyprland` (the part that lets browsers, Discord and OBS share a screen or window on Hyprland) is now a dependency; it was only an optional package of Hyprland, so a plain `uq` install from the AUR had no working screen share.

### Security

- **Password prompts and the clipboard history stay out of screen shares.** uQ's password prompt (polkit), the keyring's unlock prompt, GnuPG's pinentry and the clipboard history show as a black box in a shared screen, a recording or a screenshot, so a call or a stream never shows a password field or what you copied.

## [0.3.57] - 2026-12-02

### Changed

- One keyring: GNOME Keyring, which the login screen unlocks, now also keeps KDE apps' passwords
  (Dolphin's network folders, Kate). Once per person, uQ points KDE Wallet at it
  (`~/.config/kwalletrc`: `[KSecretD] Enabled=false`, `[Migration] MigrateTo3rdParty=true`), and
  what a `kdewallet` already holds is copied over the first time a KDE app opens it (KDE Wallet
  asks for that wallet's password once). The login screen no longer opens a KDE wallet, and
  `kwallet-pam` is no longer an optional dependency. Someone who set `[KSecretD] Enabled` themselves
  keeps their choice.
- The media keys go through the shell (`uq:media-next`, `uq:media-play-pause`,
  `uq:media-previous`) and act on the playing player through Mpris, as Now playing does. playerctl is
  no longer used. A shortcut set to a media action in Settings › Shortcuts follows.
- Brightness is uQ's own: `uqctl brightness [up|down|N%]` reads `/sys/class/backlight` and sets it
  through logind (no root, no udev rule), on the same scale as before. brightnessctl is no longer a
  dependency; pacman lists it as an orphan after the update if nothing else needs it.

## [0.3.56] - 2026-12-02

### Added

- **Screen recording.** Shift+Print opens the area picker: drag out an area, click a window, or press Enter (or Screen) for the whole screen; Sound adds what the computer plays. While it records, the Status island on the bar shows a red dot, the time so far and a stop square: click it, or press Shift+Print again, to stop. The video is saved to `~/Videos/Screencasts` and shown in the same preview card as screenshots, with a still of its first frame: Copy puts the file on the clipboard, Open plays it in reelo. The new `uq-record` records with `gpu-screen-recorder` (hardware encoding, with a CPU fallback), or `wf-recorder` where that isn't installed.
- **The shell draws the area picker for screenshots too.** Print (an area) now opens uQ's own picker in place of slurp: windows light up under the pointer with their size, so a click takes just that window, and the selection shows its size as you drag. slurp is only used when the shell isn't running.

### Changed

- **Ctrl+Print takes a screenshot of the screen** (it was Shift+Print, which now records). A Shift+Print you set yourself in Keyboard shortcuts stays yours.

## [0.3.55] - 2026-12-02

### Added

- **Set as wallpaper, from Dolphin.** Right-click a picture in Dolphin and pick *Set as wallpaper*: the same change Settings makes, so `uqctl undo` takes it back. When it can't be done (uQ isn't running), a notification says why. kyko, oysterAV and crumbs add their own entries (*Open in kyko*, *Scan with oysterAV*, *Uninstall with crumbs…*); `docs/integrating.md` lists them and how an app adds one.

### Fixed

- **Plasma's "Set as Wallpaper" submenu is hidden in Dolphin on uQ.** It came with plasma-integration and only works with plasmashell running. uqd turns it off in `~/.config/kservicemenurc` while nothing there names it; Dolphin's Configure › Context Menu turns it back on.

## [0.3.54] - 2026-12-01

### Added

- **Settings › Accessibility has an on-screen keyboard switch.** On, the keyboard is up now and each time you log in. Closing it only puts it away for now; the Control Center, a controller's X button and `uqctl osk toggle` still show and hide it at any time.

## [0.3.53] - 2026-11-30

### Added

- **Night light.** Settings › Displays › Night light makes the screen's colours warmer: a switch, a warmth slider, and when it is on (all day, sunset to sunrise, or hours you set). Sunset and sunrise use the place set for the weather; until one is set, your hours are used. Quick settings has the same switch and warmth slider on its Display tab. It needs `hyprsunset`, which the package now installs.
- **Settings › Accessibility**, a new page: **screen zoom** (up to 8×, the view follows the pointer), a **colour filter** for the whole screen (greyscale, inverted, and three for colour blindness), **Reduce motion**, and the way to text size, pointer size and screen scale.
- **Zoom shortcuts**: Super+Ctrl+= zooms in, Super+Ctrl+- zooms out and Super+Ctrl+0 stops zooming. They are in Keyboard shortcuts with the rest.
- **Keyboard: special keys** (Settings › Input). What Caps Lock does (Escape, Ctrl, swap with Ctrl, Super, Backspace or nothing), a Compose key for characters such as é, the key for a key's third character such as €, and whether Num Lock is on when you log in.
- **Touchpad: more of what it can do.** Tap and drag, keeping a drag when a finger lifts for a moment, right-click by corner or by two-finger click, scrolling with two fingers or the edge, and left and right together as a middle click.
- **Pointer and windows** (Settings › Input › Mouse): a window can take the keyboard when the pointer moves onto it, and the pointer can hide while you type or after it stays still.
- **Suspend when plugged in.** The idle stages (Settings › Shell) have their own time for suspending on mains power; it was only possible on battery.
- `scripts/access-live.sh`: a check on a real Hyprland with a real hyprsunset for the colour filters, the zoom shortcuts (pressed on a virtual keyboard) and the night light. It runs in CI.
- **The lock screen and the login screen follow the 12 or 24-hour clock.** They always showed 24 hours. The login screen picks the change up through the settings helper, with no password for an administrator, like the theme.
- **For apps: the page test kit is pinned.** The stand-ins a Settings page is tested against (`templates/settings-page-tests`) are now the kit `uq-pagetest` 1.0.0, with a loader for a page's `logic.js` and a reader for `page.toml` in Node. An app lists it in `uq/native.toml` as a folder (`dir = "tests/uq"`), and `check-uq-native.sh` keeps every file the same as uQ's and copies new ones with `--sync`.
- **For apps: two CI jobs to call instead of copy.** `app-tag-release.yml` tags a merged release PR and starts the release; `app-page-check.yml` runs a page's tests and `uqctl integrations check` with the uqctl of a named uQ release.
- **For apps: the small page helpers, once.** The kit `uq-page` 1.0.0 (`native/uq-page/uq-page.js`) has the five helpers every page's `logic.js` wrote for itself: `isCancelled`, `isObject`, `plural`, `clip` and `withNote`. A page imports it with `.import "uq-page.js" as UqPage`; pages take it up as they are next changed.
- **For apps: one set of file helpers for Rust.** The kit `uq-fs` 1.0.0 (`native/uq-fs/uq_fs.rs`, no dependencies) has the all-or-nothing file write (synced, keeps the file's permissions, leaves no temp file behind), "is this program installed", the XDG folders and percent-decoding that eleven repos each had their own copy of.
- **Game controllers drive the desktop.** Plug in or pair an Xbox, PlayStation, Switch or other controller and it works at once: the d-pad is the arrow keys, A and B are Enter and Escape, the right stick is the pointer with the triggers as its buttons, the left stick scrolls, Start opens the app menu and Y opens look=see>do_. Hold Select for windows: the d-pad moves focus, the left stick moves the window, A maximises, B closes, X floats, Y goes to the next layout, the shoulders change workspace and the triggers send the window along. It works the same in all six layouts because it calls what the keyboard shortcuts call. README has the whole table; `uqctl pad buttons` prints it.
- **A tap of Select walks the bar.** The pointer jumps to the first thing on the bar and a ring marks it; left and right step along every island, status icon and tray icon, A clicks, X opens its menu, up and down turn the wheel on it, B leaves.
- **A floating on-screen keyboard.** X on the controller opens it (also `uqctl osk toggle` and Settings › Controller). It floats over everything, can be dragged anywhere, and never takes the keyboard focus from the window you are typing into. With a controller the d-pad moves over the keys, A types, X is Backspace, Y is Space, the left trigger is Shift and Start is Enter; a mouse or a touch screen works too. It has Ctrl, Super and Alt (held for the next key), arrows, Tab, Esc and Del, caps lock, and a signs layer that includes £, € and ¥.
- **The controller works inside popups too.** With a bar popup, a status dropdown, a tray menu, the Control Center, the notification centre, the clipboard, the power menu, the desktop menu or a password prompt open, the d-pad steps from one thing in it to the next, a ring shows where you are and A clicks it. On a slider, left and right change it. B closes the popup.
- **The on-screen keyboard is in the Control Center** (System tab), and it follows your theme: colours, corners, gaps, border, font and text size.
- **Games keep the controller.** While a Steam game, gamescope, Big Picture, an emulator, a Windows game under Wine, or any window whose program has the controller open is focused, uQ leaves the controller alone, and takes it back when you leave. Holding both stick clicks switches by hand, and a note on screen says "Controller left to the game" or "Controller on".
- **The keyboard over a game.** While the on-screen keyboard is open the controller types on it, even when a game (or an app that reads the controller itself, such as romforge's fullscreen mode) has the focus; it goes back to the game when the keyboard closes. `uqpad`'s `status` says so with `osk_in_games`, so apps can open uQ's keyboard for their text fields (`uqctl osk show`).
- **Settings › Controller.** What is connected, on and off, pause, the games rule with lists for windows that always or never count as games, pointer speed, scroll speed, the stick dead zone, which button confirms (Nintendo pads use their A on their own), and the button list.
- `uqpad`, the service behind it (`uqpad.service`, started with the shell), with `uqctl pad status|pause|resume|buttons|config` and problem codes `PAD-001` to `PAD-004`.
- `scripts/pad-live.sh`: a check on the real shell and Hyprland that presses a controller's buttons (a real kernel gamepad in CI) and checks what the desktop did. It runs in CI.

### Changed

- Input's Keyboard and Touchpad tabs are files of their own, and the root helper's login-screen code moved to `service/greeter.rs` (the 400-line limit).
- **A dialog from an app you are not using no longer takes the keyboard.** When an app in the background opens a dialog by itself, what you are typing stays in the window you are in, and the dialog waits for a click. A newly started app, and a dialog of the app you are using, get the keyboard as before.

### Internal

- **Live test scripts share their helpers.** The 16 `scripts/*-live.sh` checks each carried the same exit helpers, `hyprctl` wrapper, socket waits and virtual keyboard and pointer set-up. Those are now in `scripts/lib-live.sh`, which each script sources; a script that needs one to differ still defines its own. No check changed what it tests.

## [0.3.52] - 2026-11-30

### Fixed

- **A dialog keeps the keyboard when the pointer leaves it.** With a dialog (or any floating window) open, moving the pointer onto the window behind it took the keyboard away from the dialog without a click, and the next keys went to the wrong window. The keyboard now only moves on a click, as it does between ordinary windows.
- **Closing a window gives the keyboard back to the window you used before it.** In the Scrolling layout it could go to a different one.
- **A window always ends up with the keyboard.** In the Scrolling layout, floating a window that had the screen to itself (Super + V), or closing one from its own "are you sure?" dialog, left the keyboard with no window at all until the next click.

### Added

- A live check of where the keyboard goes (`scripts/focus-live.sh`, in the `windows` CI job): about 90 cases with real keyboard and pointer input in the Dwindle and Scrolling layouts. Opening, closing, clicking and hovering windows, tabs, an app's dialogs, second windows, popup menus and "are you sure?" boxes, floating, fullscreen, minimising, workspaces, the scratchpad, the shell's popups and notifications.

## [0.3.51] - 2026-11-30

### Added

- **Every status icon on the bar has a dropdown of its own.** A click on the network icon shows Wi-Fi and your saved VPNs, the Bluetooth icon shows your devices, the speaker shows volume with the output and input device, the battery shows the time left and the power mode, and the music note shows what is playing. Each one has a link to its Settings page, closes on Esc or a second click, and the button at the end still opens all of quick settings. A middle click on the speaker still mutes and the wheel still changes the volume.
- **Apps' tray menus are drawn by uQ.** A right click on a tray icon (and on the noti-fi bell, and on a row of the "+N" list) used to open a plain grey menu from the toolkit. It now opens a uQ menu with the theme's colours: check boxes and radio buttons show their state, submenus open in place with a Back row, and the arrow keys, Enter and Esc work.
- **12-hour or 24-hour clock from the time itself.** The calendar under the time has a 12-hour / 24-hour switch, and a right click on the time has a **24-hour clock** row. It is the same setting as Settings › Date and time. The weather's hourly forecast follows it too (it always showed 24-hour times).
- **Quick settings: turn a VPN on or off** (Network tab), **choose the microphone** (Sound tab, beside the output device), **Pair a new device…** (Bluetooth) and **Lock, Sleep, Log out, Restart and Shut down** (System tab; Restart and Shut down ask first, with the usual countdown).
- **Quick settings: the Settings button goes to the right page.** It reads **Sound settings…**, **Network settings…**, **Display settings…** or **Power settings…** and opens that page, not whichever page Settings showed last.
- `scripts/status-live.sh`: a check with real clicks for the status dropdowns, the VPN switch, the Settings links, the Restart question and the clock switch. It runs in CI.

### Fixed

- **Quick settings: "Set up in Settings" did nothing.** A click on that row under Wi-Fi or Bluetooth now opens the Network or Bluetooth page.
- **Quick settings: a long tab gave no sign that it scrolls**, and Tab could move the focus to a row out of sight. A slim scroll bar now shows, and the focused row scrolls into view.
- **Quick settings: the battery row could be missing** on laptops whose combined battery reports no power supply, and it showed no time while charging. It now reads, for example, "Charging 82% · 35 min until full".
## [0.3.50] - 2026-11-30

### Added

- **Three more window layouts: Monocle, Grid and Columns.** Monocle shows one window at a time, filling the screen (Super + arrows goes through them). Grid gives every window the same size in rows and columns, and Columns puts them side by side at equal widths. Pick one as the default in Settings › Look and layouts › Layouts or in the Welcome tour, per workspace in Workspaces, from quick settings, or with Super + Alt + O, G and C (beside D, M and S for Dwindle, Master and Scrolling).
- **Move a window up or down with Super + Shift + Up and Down**, beside left and right.
- **Animation styles** (Settings › Look and layouts › Motion). Windows can open with a pop (as before), a slide from the screen edge or a GNOME-like zoom; workspaces can slide sideways (as before), slide up and down, fade, or slide and fade. **Springy windows** lets windows overshoot slightly and settle when they move, resize and open.
- **Dim unfocused windows** and **Wobbly windows** (Settings › Look and layouts › Effects). Dimming darkens every window but the focused one by an amount you choose; wobbly windows bend as you drag them. Both are off by default.

### Changed

- **Super + Shift + arrows and Super + Ctrl + arrows now work in every layout.** They only did anything in the Scrolling layout. Now the first moves the window (its column in Scrolling, a swap with its neighbour elsewhere, 40 px at a time when it floats), and the second makes it narrower or wider (its column in Scrolling, the main area in Master, its split in Dwindle, the window itself when it floats). Wider always means the focused window gets wider, whichever side of the screen it is on.
- **Super + V floats a window in the middle of the screen.** A window that would float at nearly the size of the screen is brought down to 60% of it, so you can see that it floats.
- **Tiled windows glide when they move or change size.** Hyprland used its one-second default for this; it now takes under half a second with the same curve as windows opening, and the scratchpad slides in from the top.

### Fixed

- **The resize grips between windows work in Dwindle and Master.** Dragging the gap between two columns did nothing outside the Scrolling layout (the log filled with `Unknown dwindle layoutmsg`). Layouts that size the windows themselves (Monocle, Grid, Columns) show no grips.
- **Floating a window in the Scrolling layout keeps the keyboard on it.** Focus jumped to the window beside it, so a second Super + V floated that one too instead of tiling the first again.
- **Super + arrows in Monocle** go to the next and previous window (they did nothing, as no window has a neighbour there).

## [0.3.49] - 2026-11-30

### Added

- **Type a path in look=see>do_ to open it.** `/etc/fstab`, `~/Documents/`, `$HOME/…`, a `file://` link, or a path under your home folder such as `Documents/Taxes` now gets its own rows: a path that exists is the top hit, and under it are the entries that complete what you have typed so far, folders first (hidden ones once you type a `.`). **Tab** fills in the chosen row, and on a folder steps into it, so you can walk down a path without typing it all. **Enter** opens a file in its default app and a folder in the file manager.

### Changed

- **Folders found in look=see>do_ open in the file manager.** With a file manager set for folders (Settings › Default apps) that one is used, as before. With none set, uQ now opens Dolphin when it is installed, where the system could previously pick any app that says it opens folders (an editor, for one).

## [0.3.48] - 2026-11-27

### Fixed

- **The app menu and look=see>do_ leave out apps that can't start any more.** A launcher whose program is gone (an AppImage you deleted, or one a removed package left in `~/.local/share/applications`) no longer shows, and neither does a launcher that is only a symlink to another one listed (an app that ships `app.desktop` as an alias of `org.example.App.desktop`, which showed it twice). The entries come back by themselves if the program is installed again.

## [0.3.47] - 2026-11-27

### Fixed

- **The login screen no longer starts audio and portal services it never uses.** The `greeter` account (whose home is `/`) used to get PipeWire, WirePlumber and the desktop portals at every boot, which logged "failed to create directory /.local/state/wireplumber" and left a failed `xdg-desktop-portal-gtk` behind at login. uQ now keeps those units from starting for that account only.
- **No "Cannot open ~/.face" warnings when you have no avatar picture.** The app menu checks which avatar files exist before showing one, as the lock screen already did, so `uqctl log` no longer lists the missing `~/.face` and AccountsService icon at every start.

## [0.3.46] - 2026-11-27

### Added

- **Settings › Default apps has three tabs: Apps, File types and Links.** Apps gains Calendar, Archives and Torrents. File types lists every type of file an installed app can open, by group and searchable, and Links does the same for kinds of link (email addresses, magnet links, Steam, Zoom and so on). Each row opens a picker of the apps that can open it. Every choice can go back to the system's with one button.
- **uQ's own apps are the defaults where you haven't chosen.** At login, uQview opens pictures, reelo opens videos and music, and uQbit opens torrents and magnet links, but only for kinds you never chose, and only once each: a later choice or a reset is never undone. The Default apps page marks uQ's own apps and has **Use uQ's apps** to switch every kind to them.
- **Settings › Startup has four tabs: Apps, Session, Services and Environment.** Session and Services are new.
- **A startup app can wait for the network or start only on mains power.** "Start when" on each app chooses: right away, wait for the network (up to a minute), or only when plugged in. A delayed app counts down to its start, and an app stopped with Stop now says Stopped instead of Finished.
- **Restore your session (Startup › Session, off by default).** uQ remembers the apps you have open and their workspaces, and at the next login opens them again on those workspaces. Apps that already start at login aren't opened twice.
- **Commands at logout (Startup › Session).** Commands such as a backup or a sync run one after another as you log out; uQ waits up to 10 seconds for them.
- **Startup › Services lists your background services.** Each shows whether it is running, can be started, stopped or restarted, turned on or off for login, and shows its recent log lines. uQ's own services are listed but locked, and **Show every service** adds the ones the system starts on demand.

### Fixed

- **Choosing reelo or uQview covers every type it opens.** A picture, video or music app used to get only the 6 or 7 common types; it now gets every picture, video or sound type it says it opens, such as AVIF, HEIC, Ogg video or Opus.
- **A choice in `hyprland-mimeapps.list` no longer silently wins over the page.** The page shows that list's choices as the current ones, says the list exists, and choosing an app takes the same type out of it, so the choice made on the page is the one used.

## [0.3.45] - 2026-11-27

### Fixed

- **Num Lock no longer comes back on by itself.** Hyprland keeps a Num Lock state per keyboard and tells apps the OR of them whenever focus moves, and `numlock_by_default` turned it on for button-only "keyboards" (power and sleep buttons, the display's brightness keys, laptop hotkey devices) and emobie's typing device. After you turned Num Lock off, the next window or the lock screen got it back on. Those devices now start with it off. A new CI job (`numlock`) checks this on a real Hyprland with real keyboards. If you have a second real keyboard you never type on, set `numlock_by_default = false` for it in `user.lua`.

## [0.3.44] - 2026-11-27

### Added

- **uQ and its apps say which versions of each other they work with.** A new `compat/family.toml`
  lists every package of the uQ family, the contracts between them (integration files, the theme
  files, problem codes, `uqctl`, `bindle`'s commands, `oyst-cli scan` and `status`, `uqbit status`,
  `uqview` and kyko) and the level of each one every package needs. `compat/compat.py` writes one
  `conflicts+=(…)  # uq-compat` line into every PKGBUILD from it, so pacman refuses a set of
  versions that would break, and bindleUP (Bindle 0.1.51) holds an update back until the partner
  it needs is on the AUR. uQ's own line asks for Bindle 0.1.47 or newer (the Restore page), kyko
  1.3.3, oysterAV 0.5.0, uQbit 0.6.1 and uQview 0.1.6. See docs/compat.md.
- **CI checks the family together every day** (`.github/workflows/family.yml`): the manifest,
  every repo's PKGBUILD line and what its files use, that the latest releases meet each other's
  needs, that the AUR's versions install together (and which are behind their release), and every
  app's integration files at its latest release against uqctl from uQ 0.3.41, the latest release
  and main.
- `scripts/popups-live.sh` (CI smoke job): every island popup, the island menu, quick settings, the notification centre, the VPN details and real tray apps' icons, menus and "+N" list on Hyprland, with real clicks and keys.

### Fixed

- **Welcome's Apps step lists every app, each with its AUR package.** It still said to download
  scale_tail, XZram, appOFholding, hauler, emobie and romforge from GitHub, which Bindle no longer
  does, and left out kyko, uQview, reelo, uQbit, bindaru and AV Morning Star. A test keeps the list
  the same as `compat/family.toml`.
- **The Security island doesn't half-read a summary it doesn't know.** A summary from oysterAV in a
  schema other than 1 now reads as unavailable instead of showing whichever fields happen to
  match.
- **One Security notification, however many screens.** The Security and Storage cleanup islands used to read oysterAV and crumBS once per screen, so with two monitors every change in security state sent two notifications and every check ran twice. They now share one reading, taken only while the island is on the bar, and a missing oysterAV is looked for every 5 minutes instead of every 30 seconds.
- **The Status island's media button can resume a paused track.** It showed a play icon even while playing and disappeared as soon as playback paused. It now shows play or pause and stays while a player is open.
- **Widget popups and the dock's Pin/Unpin menu take the keyboard.** Esc closes them, Enter picks, they look like the other island popups and opening another bar popup closes them.
- The Keyboard layout island no longer misses a layout switch that lands while it is already reading the keyboards.
- Opening a bar popup closes quick settings, the app menu or the notification centre first, and the notification centre joins the bar to its focus grab a moment after opening, as quick settings does, so it always gets the keyboard.


## [0.3.43] - 2026-11-26

### Changed

- **The lock screen now looks like the login screen.** It shows the login wallpaper (or uQ's backdrop in your theme's colours when none is set), the clock at the top and the avatar, name and password field on the same card as the login screen. The background and card are shared components (`shell/auth/AuthBackdrop.qml`, `AuthCard.qml`), so the two can't drift apart again.

## [0.3.42] - 2026-11-26

### Added

- **Settings › Restore: every way back in one place.** Reset every uQ setting to its default, save the settings to a file and bring a file back, and restore the newest restore points. With Bindle 0.1.47 or later it also runs Bindle's Rebase and Factory Restore and keeps its installer on the computer, each explaining what stays and what goes and showing Bindle's output as it works; with snapper, it lists, takes and deletes snapshots, rolls back to one, and sets how many automatic ones are kept. Tabs Bindle or snapper can't serve on this computer are hidden.
- **`uqctl reset`** puts every setting back to uQ's defaults, and **`uqctl backup save|restore FILE`** saves the settings to a file and brings them back. Each saves a restore point first (`auto:before_reset`, `auto:before_backup`), so it can be undone; launch counts and Welcome stay as they are. uqd has `ResetAll`, `ExportSettings` and `ImportSettings` for them.

## [0.3.41] - 2026-11-25

### Fixed

- **A window can be dropped on the left half of the screen too.** A tab dragged out of the Open windows island onto a page with one window (Full, or alone on half the screen) used to put its window on the right whatever half it was dropped on. It now takes the half it is dropped on, and the window already there slides over to the other half.
- **Drops work on a pair whose sides aren't equal.** After the gap between two windows was dragged with the resize grip, which side a drop landed on was still worked out from the screen's middle, so the preview and the drop could replace the window the pointer wasn't over. The side now follows the gap between the two windows, for tabs and for windows moved with Super+drag, and both sides are made Half after the drop. A pair swapped with Super+drag used to come back with one side at Hyprland's default width and a sliver of the next window showing; it now ends up as two Halves. A window alone at another width (left so by the grip) is made Half too when another joins it.

## [0.3.40] - 2026-11-24

### Fixed

- **An update of uq no longer leaves Hyprland in emergency mode.** When Hyprland reloaded while the package was rewriting `/usr/share/uq/hypr/base.lua`, it could read the file half-written, fail its `require`, and keep only its three emergency shortcuts until the next reload. uqd already reloaded again when such a file was *missing*; it now does the same for a file that failed to load (Hyprland's `require("…"): …` errors), and waits until the files have stopped changing and no pacman transaction is running. Each version of a file gets one such reload at most, so a file that really is broken can't make a reload loop (HYPR-005).

## [0.3.39] - 2026-11-23

### Changed

- **The terminal chosen in Settings › Default apps is everyone's terminal.** It is now written to `~/.config/kdeglobals` (`TerminalService` and `TerminalApplication`, which Dolphin's **Open Terminal Here** and other KDE apps read) and put first in `~/.config/xdg-terminals.list` (which xdg-terminal-exec reads; GLib, and so GTK apps, start terminals through it), replacing the terminal named there. Before, those apps only got kyko or kitty, and only when nothing was named. Going back to uQ's default takes the old choice out again and leaves a terminal set elsewhere alone.

## [0.3.38] - 2026-11-23

### Added

- **F12 shows and hides kyko's drop-down terminal.** A new default shortcut, *Show or hide the drop-down terminal*, in Settings › Shortcuts › Apps and desktop, runs `kyko toggle` (kyko 1.1 and later leave the key to uQ instead of binding it again). Where it comes from, its size and how much the screen behind dims are on kyko's own page, Settings › Apps › kyko.

### Changed

- **kyko's drop-down moves once.** Hyprland's own layer fade is off for kyko's surface (the `uq-base:shell-popups` rule), since kyko slides and dims at uQ's motion speeds itself.

## [0.3.37] - 2026-11-23

### Added

- **Problems from apps run outside their services.** An app's diag list
  (`/usr/share/uq/diag/<app>.toml`) can name syslog `identifiers`. `uqctl log`, crash reports
  and Settings › Problems then also read lines logged under those names, wherever they came
  from (a terminal, the app's window), not only from the app's listed units. Bindle uses it so a
  bindleUP stage that fails shows up on the Problems page (`BINDLE-004`). It merged after the 0.3.36 tag, so it ships here.

### Fixed

- **`uqctl integrations check` accepts `uq/native.toml`.** The file that pins the uQ kits an app vendors (`native/check-uq-native.sh`) sits in the app's `uq/` folder, and the check reported it as not belonging there, failing the app's CI.
- **Super+Return opens the terminal chosen in Settings › Default apps.** The shortcut always opened kyko (or kitty), whatever was chosen there; the desktop menu and look=see>do_ already followed the choice. It now runs `uqctl launch --terminal`, which starts the chosen terminal the way the launcher starts apps, and falls back to kyko, then kitty, when uqctl can't.
- **Flatpak apps, and apps under `/usr/local`, can be chosen in Settings.** Default apps, Startup's **Add an app**, Apps and scaling, Keyboard shortcuts, Profiles and the Shell page read only `~/.local/share/applications` and `/usr/share/applications`, so a Flatpak browser could not be made the default web browser. They now read every `$XDG_DATA_DIRS` folder, as uqd and the launcher do.
- **Default apps gives an app only the file types it opens.** Choosing a picture viewer made it the default for GIF, WebP, TIFF and SVG too even when it can't open them, so those files opened in an app that failed; the types it doesn't list keep the app they had.
- **Settings' sidebar no longer shows a category heading twice** when it opens straight on a page further down the list (`uqctl settings --page default-apps`, a search result, a notification).
- **Startup: Run now** no longer says "Started 90 s after login" for an app started by hand, and is greyed out while an app still waits for its delay (it starts by itself; pressing it gave an error).

## [0.3.36] - 2026-11-22

### Added

- **`native/uq-consts` (1.0.0): one source for the values uQ shares with Bindle and its apps.** `consts.toml` holds uQ's paths, the folders packages install integrations into, uQ's D-Bus names, the `uq_api`, motion, corner and type-scale values and the Graphite fallback palette; `gen.py` writes it out for Rust, C++, QML, Python, JS and shell. uQ compiles the same Rust file, and a test holds the shell's `Motion.qml` and `Theme.qml`, the Graphite theme and uqd's paths to it.
- **`UqThemeBase.qml`**, part of uq-consts: a whole QML `Theme` singleton for native apps (colours with fallbacks, `radiusControl`, `radiusInner`, one type scale, motion), so uQ's apps stop keeping their own copies.
- **`native/check-uq-native.sh`**: one CI check for every kit an app vendors, listed in its `uq/native.toml`, with `--sync` to update them from a uQ checkout. It replaces the per-kit scripts and `check-diag-codes.sh`.
- **uq-theme 1.1.0**: `tokens.json`'s new `motion`, `uqkdetheme.*` (the KDE colour-scheme follower noti-fi and hauler each had a copy of) and `uq_theme.py` for Python apps.

### Changed

- **look=see>do_'s docked terminal takes tabs in kyko too.** With kyko as the terminal, the next `>` command opens a new tab in the docked window (through `kyko @ --to unix:… launch --type tab`), as it already did with kitty, instead of a new docked window. This needs kyko 1.0.0, which added `--listen-on`.
- **`tokens.json` carries Reduce motion.** It gains `"motion": {"fast", "base", "slow", "reduce"}`, all 0 while **Reduce motion** is on, so uQ's native apps can follow it. Its keys are now written in alphabetical order.
- The companion-pages check now covers kyko and uQbit too.

## [0.3.35] - 2026-11-22

### Added

- **Settings › Problems: what went wrong, in plain words.** A new page under System lists every crash of the shell, the lock screen, uQ's programs and apps built on uQ, each with **Copy report**, **Open** and **Dismiss**, and one card per warning or error logged in the last hour, day or week: what it means, what to do, which part logged it and how often. **Copy a report** makes one for a problem that isn't a crash.
- **Every warning and error has a code.** uQ's 179 warnings and errors (uqd, uqlip, the settings helper, the shell and Settings) now start with a code such as `[HYPR-003]`, from one list of 64 codes in 25 areas with a title, what it means and what to do (`crates/uq-core/src/diag/codes.toml`). A test fails on a warning without a known code. `uqctl explain HYPR-003` prints one; `uqctl explain` lists them.
- **`uqctl log`** reads uQ's warnings and errors from the journal with their codes: `--since 2h`, `--min info`, `--only HYPR` (an area or one code), `--coded` (leave out Qt's lines), `--summary` (one line per problem with how often and what to do) and `--json`.
- **Crash reports.** uqd watches Quickshell's crash folder and uQ's own. Each new crash gets a report (`~/.local/state/uq/crashes/<id>/report.md`), a `CRASH-00N` line in the journal and, when it is recent, a notification. The report has what crashed and where, the versions (uQ, Hyprland, Quickshell, Qt, Mesa or NVIDIA, Bindle, noti-fi, kyko, kernel), the screens, the theme and profile, the problems logged in the 15 minutes before, the last setting changes and the crashed part's last 150 log lines. Window titles, the home folder, user and computer names, and e-mail, IP and MAC addresses are taken out. `uqctl crashes` lists them; `uqctl report --crash latest` (or `uqctl report` for now) saves one and prints where.
- **A panic in uqd, uqlip, uqctl, the settings helper or Settings** now leaves a crash record that shows on the Problems page, instead of only a line in the journal.
- **`native/uq-diag`** (1.0.1): the same log format and crash records for other apps, in Rust (`uq_diag.rs`) and Qt 6 C++ (`uqdiag.h`, `uqdiag.cpp`, with a crash signal handler), with a drift check like uq-theme's. Apps list their own codes in `/usr/share/uq/diag/<app>.toml` and appear in `uqctl log`, `uqctl explain` and the Problems page. See `docs/diagnostics.md`. `uqctl integrations check` checks an app's `uq/diag/<app>.toml`. Bindle, noti-fi, uQview, reelo and uQbit use it.

### Changed

- uQ's programs log one way: under systemd each line starts with its priority, so the journal files warnings as warnings (they were all "info" before), with no colour codes or second timestamp. uqlip now logs its warnings by default (it logged only errors).

## [0.3.34] - 2026-11-22

### Fixed

- **Theme icons no longer load off the GUI thread.** The app menu's icons and a notification's picture were decoded asynchronously, and when the source was a theme icon (`image://icon/...`) that ran Quickshell's icon provider, and so `QIcon`, on Qt's image reader thread, racing the GUI thread's own icon loads. That race is what crashed noti-fi's notifd (segfault or abort in `QIcon::pixmap`); uQ's shell had the same pattern. Files and notification image data still decode in the background; theme icons load on the GUI thread (`L.asyncImageOk`).

### Security

- `url` 2.5.9 (RUSTSEC-2026-0592, a stack overflow in `Url::origin()` on deeply nested `blob:` URLs; used by `uqctl` through reqwest).

- **The edge strip covers the sliver after a window is made Full.** When a new window opened Full beside another, the few pixels of the window it pushed off the screen could stay uncovered: Hyprland moves that window a few hundred ms after it reports the Full one, with no event for it. The screen pages now read the windows again twice in the 700 ms after such a change.

## [0.3.33] - 2026-11-22

### Changed

- **Every shell popup comes and goes the same way.** Quick settings, the app menu, the power menu, the island popups, the desktop menu, the clipboard history, the notification centre, the polkit prompt, the volume and brightness OSD and new notifications now share one card (`shell/core/UqCard.qml`): it fades in and grows slightly from the side it opens from in 140 ms, and fades out in 100 ms. Before, three of them faded in 140 ms in QML while the rest appeared at once and got Hyprland's 300 ms layer fade on top, so popups opened at different speeds. Hyprland's layer animation is now off for those surfaces (`base.lua`), the bar and wallpaper keep it, and all of it is instant under Reduce motion.
- **Hover colours fade instead of snapping** on every row, button, tab, chip and switch in the shell and the greeter (100 ms). A quick settings switch's knob now slides across, and the OSD's level bar glides to each new level.
- **One set of corners.** Rows, buttons and fields inside a card use the theme's radius minus 2 (`Theme.radiusControl`), chips inside them minus 4 (`Theme.radiusInner`), never below 0, so a square theme is square everywhere. Notification buttons and the notification centre's buttons were 2 px rounder than every other button.
- **Keyboard focus is the accent colour everywhere.** Text fields (the app menu's search, the clipboard search, the polkit password) showed focus in the text colour while rows, tabs and sliders used the accent.
- The power menu, the polkit prompt and the clipboard history use the same surface colour as every other popup.

## [0.3.32] - 2026-11-22

### Added

- **UK or US dates in the bar.** Settings › Date and time › Clock in the bar has a Date row beside the 12/24-hour Time row: UK ("Sat 21 Nov", weeks from Monday) or US ("Sat, Nov 21", weeks from Sunday). The clock island, its accessible name and the calendar's heading and first weekday follow it (`shell.date_format`).
- **Celsius or Fahrenheit.** Settings › Region › Temperatures sets the unit uQ shows temperatures in: the weather island and its forecast, and the system monitor's processor and graphics card readings (`shell.temp_unit`). The system monitor still warns at 90 °C.
- **The VPN is a lock with details.** While a VPN or Tailscale exit node is up, the status island shows a lock beside the network icon (the icon theme's VPN icon, as the other status icons) in place of the VPN's name and country. A click opens a dropdown with its name, type (WireGuard, OpenVPN over UDP or TCP, OpenConnect…), server, interface and VPN address, and where the internet sees you: city, region and country, public address and provider. With uQbit installed and set to use only the VPN, it also says "Torrents: only through tun0" (or that they are stopped while the VPN is down). The server, place and address are left out while the screen is shared. The public IP lookup (Settings › Shell › Privacy) now keeps ipinfo's address, city, region and provider for this; coordinates and the rest are still dropped. `scripts/barinfo-live.sh` checks it all on Hyprland in CI, with screenshots.
- **Theme other apps (Settings › Appearance › Other apps, on by default).** Every Qt, KDE, GTK, libadwaita and Flatpak app now stays on uQ's colours, fonts, icons, widget style and corners, even after another app changed their settings. Until now uQ only created those settings files and left any file that already existed alone, so pressing OK once in the qt6ct app (Fusion, its own "darker" colours, DejaVu fonts) or in KDE's colour settings took Qt apps such as qBittorrent off uQ's look for good. At every login and theme change uqd now puts its own keys back into `qt6ct.conf`, `kdeglobals`, Kvantum's config and GTK's `gtk.css`, keeps everything else in them, and keeps a copy of each file as it was (`<file>.before-uq`, later ones in `.before-uq.last`). Switch it off to leave those files alone.
- **GTK and libadwaita apps take the theme's corner radius.** Windows, popovers, cards and boxed lists use the theme's radius and buttons, entries and rows two pixels less, as uQ's own apps do; linked button groups stay square inside. The rules are generated from libadwaita's and adw-gtk3's own stylesheets (`scripts/gen-gtk-corners.py`).
- **Flatpak Qt apps use the KDE platform theme**, so apps on the KDE runtimes read uQ's colours, fonts and icons from `kdeglobals` like Qt apps outside Flatpak (a `QT_QPA_PLATFORMTHEME` you set in the global override is kept).

### Changed

- **kyko is uQ's terminal.** SUPER+Return, terminal apps launched from the menu, the desktop's "Open terminal" and the KDE terminal setting now use [kyko](https://github.com/asafelobotomy/kyko) (images, ligatures, the kitty keyboard protocol, splits and sessions that survive a restart). kitty is still used where kyko is not installed, and a terminal you chose in Settings is kept.
- **The calendar under the clock frames today** in the accent colour, instead of only making it bold.
- **Settings pages open at once when you go back to them.** The eight pages shown most recently stay open in the background, so switching back to one shows what it last read straight away and reads again behind it, replacing the values when the answers come, instead of an empty page that loads from scratch each time. Apps' pages (Apps in the sidebar) get the same: a page can declare `refresh()` to read again when it is shown, and `keepAlive: false` to be closed as before (`docs/settings-pages.md`). Bluetooth and Network still close when you leave them, since they answer pairing and password questions while open. A page whose app is uninstalled is closed.
- **The corner size on the Look page is every app's corner size.** It used to round only Hyprland's windows; the shell, uQ's apps, Qt (Kvantum) and GTK apps now draw with the same radius.

### Fixed

- **The strip over a sliver of the next page's window shows at once.** After a window opened, scrolled the screen or changed a column's width, the few pixels of the window beside it at the screen's edge could stay uncovered until the next window event, since uQ worked the strips out before the move. The pages are read again when such a move finishes.

## [0.3.31] - 2026-11-21

### Fixed

- **An app's dialogs share its tab.** Preferences, "Save changes?" and other windows an app opens from one of its windows had a tab of their own in the Open windows island, and while a modal dialog was open the app's own tab did nothing when chosen. Now the dialog sits in the app's tab, the tab shows as focused while either has focus, and choosing it brings the app into view with the dialog in front and focused. Minimising or moving the app's window takes its dialogs along, and restoring it brings them back.
- **Super+drag goes where the preview shows.** Dragging a window to the other half of a shared screen could drop it into the column of a window that slid under the pointer, stacked under it, instead of on the half the screen showed. It now lands on that half.
- **No resize grip at the screen's edge beside a window on another page.** Dragging it made the window on screen shrink from its far side instead of moving its edge.
- **A minimised window's tab greys at once.** It used to drop out of the Open windows island for about 200 ms and come back greyed.
- **No sliver of the next window at the screen's edges.** The gap at a screen's edge is wider than the gap between columns, so 5 px of the window on the page beside the one shown peeked in. A strip of wallpaper now covers it while it's there (not where a floating window reaches the edge, and not over the scratchpad).

### Added

- `scripts/windows-live.sh`, a window handling run on the real shell and Hyprland, with a CI job of its own (`windows`): opening, Half and Full, tabs dragged along the bar and onto the screen, the resize grip, Super+drag, minimise and restore, floating, fullscreen, workspaces, the scratchpad, an app's dialog and closing, each checked and timed (latency, the shell's frames and CPU). The timings land in the job summary.

## [0.3.30] - 2026-11-21

### Fixed

- **The app menu's search box takes your typing when you open it from its bar button.** Opened from the button, the menu's click-outside grab listed both the menu and the bar, and Hyprland hands the keyboard to whichever window comes first on a new grab's list, in no set order. When that was the bar, which takes no keyboard, typing went nowhere until the pointer moved onto the menu. The bar now joins the grab a moment later, so the menu always gets the keyboard. Quick settings had the same problem from its Status button. `scripts/dialog-focus-live.sh` now opens each popup and types straight away, from IPC, from a tap of Super and from a real click on the app-menu button.

## [0.3.29] - 2026-11-21

### Added

- **`native/uq-theme`, one theme-follow module for native apps** (uq-theme 1.0.0). Qt 6 C++ (`uqtheme.h`/`.cpp`) and Rust (`uq_theme.rs`) copies that read and check `tokens.json` and follow it with a file watch, including uqd's swap of the whole `theme/` folder, with a drift check for CI. Bindle, bindaru, uQview, appOFholding, reelo and XZram use it in place of their own copies, and stop checking the file once a second.

### Fixed

- **Shut down in… shows the time in your clock format.** With the 12-hour clock chosen in Settings › Date and time, quick settings said "at 23:05"; it now says "at 11:05 PM".
- uQ's weekly check of the companion Settings pages now covers uQview's page too (13 pages).

## [0.3.28] - 2026-11-20

### Added

- **Shut down in… on quick settings' System tab.** Pick 15 min, 30 min, 1 hour or 2 hours, or Custom to type a time (`45`, `90m`, `1h30`, `1:30`; up to 24 hours), and uQ shuts the computer down then, the same way the power menu's Shut down does. While it's set, the tab shows a live countdown, the clock time it will happen and Cancel. Notifications warn 5 minutes and 1 minute before, each with a Cancel shutdown button. It still goes ahead with the screen locked, survives the shell restarting, and is dropped (with a notification) instead of firing if the computer was asleep when it came due. The package now depends on libnotify for `notify-send`.

## [0.3.27] - 2026-11-20

### Changed

- **look=see>do_'s terminal stays docked under it.** A `>` command opens the terminal beneath the pill at the drop-down's size and keeps it there: clicking it to type in it no longer closes look=see>do_ or turns it into a loose floating window, and the terminal no longer opens tiled or full screen when its window rules don't take. The next `>` command opens a new tab in the same terminal (kitty, over a remote-control socket only that window listens on; other terminals get a new docked window and the old one is minimised to the Open windows island). When look=see>do_ closes (Esc, Super+Space, or focus going to another window) the terminal is tucked away, and it grows back in under the pill the next time look=see>do_ opens.

## [0.3.26] - 2026-11-20

### Added

- **Mark up and Open in the screenshot preview.** With [uQview](https://github.com/asafelobotomy/qview) installed, the preview has a Mark up button that opens the capture straight in uQview's Mark up (arrows, boxes, text, numbers, highlighter, pixelate, crop) and an Open button. Marking up a screenshot had gone with satty in 0.3.9. The caption now says which folder the capture went to next to its name.
- **`uqctl wallpaper set -- PICTURE`** uses a picture as the wallpaper on every display (or one, with `--output`), optionally with `--fit fill|fit|center|tile|span`. It stops a folder slideshow there, shows in Settings, and `uqctl undo` takes it back. `uqctl wallpaper get` lists each display's wallpaper. uQview's Set as wallpaper uses it.

## [0.3.25] - 2026-11-20

### Added

- **A Printers page in Settings.** It shows every printer, which one is the default, what each is doing (ready, printing, paused, out of paper, can't be reached…) and the documents waiting, live. You can make a printer the default, pause and resume it, print a test page, cancel one document or all of them, change its name, location and printing defaults (paper size, two-sided, color, quality, paper type and tray, and the rest of its options), and remove it. **Add a printer** looks for printers on the network and USB ports and adds them without a driver when they can (most printers since about 2010), or with a matching installed driver; a network printer that isn't found can be added by its address. It talks to CUPS directly over its local socket, as you: no password prompt and no terminal, and changing printers is allowed to administrators, as CUPS decides. When printing is installed but switched off, **Turn on printing** starts it. This replaces system-config-printer, the last default settings window that didn't follow the uQ theme; the printing service's own web page is linked for the rare printer that needs more. The package gains an optional dependency on cups.
- **reelo is uQ's media player.** The new [reelo](https://github.com/asafelobotomy/reelo) (libmpv in a Qt Quick window that follows the uQ theme, with MPRIS for the media widget and keys) is an optional dependency, and its **Media player** page under Settings › Apps is checked with the other companion pages. Bindle installs it and makes it the default player in place of VLC/mpv.

## [0.3.24] - 2026-11-20

### Added

- **A calculator that replaces KCalc.** look=see>do_'s `=` calculator now takes `×` `÷` `−` and
  `**`, `mod` and `7 % 3`, implied multiplication (`2pi`, `3(1+1)`), desk-calculator percentages
  (`2450 + 18%` is 2891), factorials (`5!`), degrees (`sin(30°)`), `1,234,567`, `1e-3`,
  `0xff`/`0b101`/`0o17`, a trailing `in hex`, `in bin` or `in oct`, `ans` (the last result you
  copied), and cbrt, asin, acos, atan, sinh, cosh, tanh, log2, exp, floor and ceil. Whole numbers
  up to 2^53 print in full. Bindle no longer installs KCalc on uQ.
- **The Calculator key opens it.** A new default shortcut, "Open the calculator", binds the
  keyboard's Calculator key to look=see>do_ at `=`. Change or turn it off in Settings > Keyboard
  shortcuts.

## [0.3.23] - 2026-11-20

### Fixed

- **Open KDE and Qt apps change with the theme.** uqd rewrote `kdeglobals` on a theme change but never told running apps, so Dolphin, Kate, Okular and other windows using the `kde` platform theme kept the old colours, style and icons until restarted. uqd now sends the signals Plasma sends after changing `kdeglobals` (KGlobalSettings palette and style, KIconLoader icons).

### Changed

- **Every companion page is checked.** The weekly companion check now covers all twelve apps with a uQ Settings page (oysterAV, appOFholding, hauler, bindaru, romforge, emobie and Bindle as well as the first five), and `docs/companion-pages.md` lists them.

## [0.3.22] - 2026-11-20

### Added

- **Bar widgets can hide themselves.** A widget whose root item sets `property bool hidden: true` stays loaded but takes no room in the Status island, the "…" list or quick settings, and keeps watching for the moment to come back (`docs/integrating.md`). Bindle's bindleUP icon uses it to show only when updates are ready.

### Fixed

- **Widget popups get their `ctx`.** A widget popup that declared `property var ctx` (as the template and the docs show) was never handed it, because the property starts out `undefined` and that was read as "this popup has no ctx". Its text and buttons stayed empty. The bar popups, island popups and quick-settings detail views now hand `ctx` to any popup that declares it.

## [0.3.21] - 2026-11-20

### Fixed

- **The shell's helpers stop with the shell.** `uqctl bridge`, `uqctl clip watch`, `nmcli monitor` and the notification `gdbus monitor` kept running after the shell stopped or crashed, until their next write failed, so a restarted shell could briefly run two of each. They now end as soon as the shell does. Apps opened from the shell still outlive a shell restart.
- **No error from a widget answer that arrives too late.** A widget's D-Bus answer that arrived after the shell reloaded or the widget was removed logged `TypeError: Cannot call method 'deliver' of null`. It is now dropped quietly.
- **No more "Unable to assign [undefined] to bool" from the window tabs.** A tab drawn a moment before its window's details arrived logged it, up to dozens of times a day.
- **A clean logout.** Hyprland closed before the shell was stopped, so at every logout and shutdown the shell lost its compositor and `uq-shell.service` ended as failed. The shutdown hook in `base.lua` now stops the shell and uqlip and waits for them (up to 5 s) before Hyprland closes. `scripts/shutdown-live.sh` checks it on a real Hyprland in CI.
- **uqlip no longer logs an error when the session ends.** When the compositor closed, uqlip logged `the Wayland connection ended` and `this compositor can't be watched: no data-control protocol` as errors. It now treats a hung-up connection as the session ending, exits cleanly and stays quiet. Real connection errors are still logged, once, with their actual cause.
- **The lock screen stops looking for fprintd when it isn't installed.** It retried `fprintd-list` for as long as the screen stayed locked, logging "Process failed to start" each time. It now checks once per lock and, with no fprintd, offers the password only.

## [0.3.20] - 2026-11-20

### Changed

- **Dolphin and every other KDE or Qt app now follow the uQ theme by default.** KDE apps ignored qt6ct's palette: they showed Breeze's light backgrounds, a Fusion-style look and recoloured red Breeze folders. The session now uses plasma-integration's `kde` platform theme (falling back to qt6ct if it isn't installed), and uqd writes uQ's colours, icon theme (Papirus), Kvantum widget style and fonts into `~/.config/kdeglobals` on every theme change, so apps switch live between velvet, gruvbox, forest and the rest, dark and light. uqd also creates the GTK, qt6ct and Kvantum files itself, so `uqctl setup --apps` is no longer a manual step (files you wrote are never replaced). The uQ shell keeps qt6ct. The package now depends on plasma-integration, papirus-icon-theme, adw-gtk-theme, inter-font, ttf-jetbrains-mono and xdg-desktop-portal-gtk.
- **Flatpak, Electron and Qt 5 apps follow the theme too.** When Flatpak is installed, uqd adds read-only access to uQ's theme files (GTK css, kdeglobals, Kvantum and the rendered theme) to the user's global Flatpak override, keeping anything already there. xdg-desktop-portal-gtk passes dark or light to Flatpak, Electron and browser apps through the settings portal. Qt 5 apps use the same kdeglobals look with the optional plasma5-integration and kvantum-qt5.

## [0.3.19] - 2026-11-19

### Fixed

- **Windows stay solid when you change workspace or screen.** The workspace animation faded windows out and in, so for a moment the wallpaper showed through. Windows now slide instead, and never turn transparent. `scripts/workspace-solid-live.sh` checks it on a real Hyprland and keeps a before/after GIF.

## [0.3.18] - 2026-11-19

### Fixed

- **A dialog that needs typing keeps the keyboard.** When a window took the focus while a uQ popup (app menu, quick settings, look=see>do_, power menu, clipboard history or a bar popup) was open, the popup kept the keyboard for itself even though Hyprland showed the window as focused, so text typed into a file manager's "New folder" dialog went nowhere. The popup now closes when another window takes the focus. `scripts/dialog-focus-live.sh` checks it on a real Hyprland.

## [0.3.17] - 2026-11-19

### Fixed

- **look=see>do_ finds more documents.** The file index now follows linked folders (a Documents folder that is a link to another drive was never searched), matches several words in any order (`tax return` finds `Tax_Return-2026.pdf`), and fills shallow folders first, so a full index no longer leaves out top-level files.

### Added

- **ROM and retro-platform files are recognised and have icons.** uQ installs `uq-roms.xml` (shared-mime-info) and one icon per platform, so Dolphin, other file managers and `xdg-open` show "Super Nintendo ROM", "Game Boy Advance ROM", "Wii disc image" and so on, with a cartridge, card or disc icon labelled with the platform. It covers NES/Famicom Disk System, SNES, N64, Game Boy, GBC, GBA, DS, 3DS, Switch, GameCube, Wii, Wii U, Sega (SG-1000 to Dreamcast), Sony (PBP, Vita), Xbox, Atari, PC Engine, Neo Geo, WonderSwan, MSX and a few home computers, plus `.cue` and `.chd` discs. Existing freedesktop types (`application/x-nes-rom` and the rest) are reused and only gain extensions, a plainer name and an icon; ambiguous extensions (`.bin`, `.iso`, `.rom`, `.md`) are left alone. `scripts/gen-rom-mime.py` generates the files and `tests/shell/rom_mime.sh` checks them.

## [0.3.16] - 2026-11-19

### Changed

- **The boot and shutdown banner turns itself on.** Installing or updating uQ enables `uq-banner-boot.service` and `uq-banner-shutdown.service`. Settings → Login screen → **Startup banner** switches it off (it creates `/etc/uq/banner-off`, which the units check), and updates keep it off. They still never touch the bootloader or the kernel command line.

## [0.3.15] - 2026-11-19

### Added

- **More for startup apps.** The Startup page can space the apps' starts a few seconds apart, start an app that failed at login once more, say how long after login each app started, and run or stop an app right now (`RunAutostart` and `StopAutostart` on `org.uq.Desktop1`). An app set to start hidden that has its own option for it (Steam, Discord, Telegram, Signal, Element, Slack, Nextcloud, Syncthing GTK, 1Password) is given that option. Profiles can carry Start hidden.
- **Start hidden for startup apps.** Each app on the Startup page has a minimise button: when it is on, the app starts out of the way. An app with a system tray icon is sent to the tray, and an app without one is minimised to its tab on the bar (restore it from there). The row says which happened. It only touches the windows of the app uQ started at login.

### Documentation

- **Providers outside `/usr`.** docs/integrating.md says that `Activatable=true` also works with a service file in the user's own `~/.local/share/dbus-1/services/`, for an app that can't install into `/usr`, and that `Activate` only returns (uQ launches nothing for a provider).

## [0.3.14] - 2026-11-19

### Added

- **The login screen follows your theme.** When you change theme (or its dark and light variant), uqd asks the root helper to match the login screen to it. A polkit rule (`49-uq-greeter-theme.rules`) lets an active local administrator (group `wheel`) do this one thing without a password; everything else about the login screen still asks. A theme the login screen doesn't ship, such as your own, leaves it as it was. Picking a different login theme in Settings is replaced at the next theme change.
- **A uQ backdrop.** With no wallpaper chosen, the desktop and the login screen now show uQ's own faceted backdrop with the uQ mark, drawn in the active theme's colours (dark or light), so the wallpaper changes colour with the theme. Picking a picture, folder or colour in Settings works as before.
- **A uQ boot and shutdown banner.** `uq-banner-boot.service` and `uq-banner-shutdown.service` print the block-letter uQ on the console in the login screen theme's accent. They are off until enabled: `run0 systemctl enable uq-banner-boot uq-banner-shutdown`. They never touch the bootloader or the kernel command line.

## [0.3.13] - 2026-11-18

### Changed

- **Num Lock is on by default,** on the login screen and in the desktop (and so on the lock screen). To turn it off, add `hl.config({ input = { numlock_by_default = false } })` to `user.lua`.
- **The app menu, quick settings and the power menu open without a stall.** They used to create a new window each time, and the shell waited 30 to 40 ms for that window's first frame. Their windows now stay in place, out of sight and out of the way, and the menu fades in and out instead (the shell uses a little more memory at rest).

### Security

- `uqlip.service` can only open Unix sockets and can't create namespaces or change its personality, so a flaw in what it reads from the clipboard can't reach the network.

## [0.3.12] - 2026-11-18

### Added

- The Security island shows a running oysterAV scan: its oysterAV icon takes the accent colour and pulses (steady under Reduce motion), it reads "Scanning 42%", and its popup shows a progress bar. Needs oysterAV with `scan_progress` in `status summary`; an older oysterAV shows "Scanning" without a percentage.

## [0.3.11] - 2026-11-18

### Changed

- **The shell moves at one speed.** Slides, resizes, the bar editor's scrim and the resize grips
  now share two motion tokens (`Motion.fast` 100 ms, `Motion.base` 140 ms, ease-out) instead of
  mixed 100 to 160 ms values and easings, and all of them stop under Reduce motion.
- **The Security island waits for oysterAV's first-time setup.** Until setup has run (oysterAV's
  summary says `setup_completed: false`) the island is red and reads "Set up", sends one
  notification, and a left click opens the Setup tab of oysterAV's Security page in Settings
  instead of the popup. An older oysterAV that doesn't report it is treated as set up.

## [0.3.10] - 2026-11-18

### Added

- **A clipboard history.** `uqlip` follows the Wayland clipboard (the `ext-data-control` protocol,
  or `wlr-data-control` on older compositors) and keeps a private history of text and images in
  `~/.local/share/uq/uqlip/` (owner-only files): newest first, duplicates move to the top, up to
  200 entries and 16 MiB each, pinned entries are never pruned. Copies a password manager marks
  secret (`x-kde-passwordManagerHint`), copies from ignored apps (KeePassXC, Bitwarden, 1Password,
  Proton Pass by default) and anything while paused are never read. `uqctl clip` lists, searches,
  copies back, pins, deletes, clears and pauses; `uqctl clip watch` streams changes and
  `uqctl clip config` changes the settings. **Super + Shift + V** opens the history in the shell:
  search by typing, Up and Down to choose, Enter to put an entry back on the clipboard, Ctrl+P to
  pin, Delete to forget, images shown as thumbnails. A new Clipboard history bar island shows
  the count (add it in the bar editor), and Settings has a Clipboard page for pausing, forgetting,
  the apps that are never kept and the limits. `uq-shell.service` starts the daemon.

## [0.3.9] - 2026-11-18

### Changed

- **Screenshots end in a floating preview, never a new window.** After Print, Shift+Print or
  Super+Print the capture is saved to `~/Pictures/Screenshots`, copied, and shown in a small card
  in the corner of the screen with **Copy**, **Discard** and a close button. It goes away after
  12 seconds, or stays while the pointer is on it. The satty mark-up window and the notification's
  "Open" button are gone; without the shell running, a notification says where the file is.

### Fixed

- **Print stopped working after the first screenshot.** `wl-copy` stays running to serve the
  clipboard and inherited the lock that keeps two captures from running at once, so every later
  press quietly did nothing until something else was copied. The lock is now let go before the copy
  starts. A failing area picker or grim is also reported instead of ending silently.

## [0.3.8] - 2026-11-17

### Changed

- **The Security island shows oysterAV's own icon**, tinted green, yellow or red by the security
  status (a coloured ring if the icon isn't installed), and its popup gets an "Open oysterAV" row.
  oysterAV's tray icon no longer also shows in the Tray or Status island while the bar has a
  Security island.

### Fixed

- **Qt apps no longer show Kvantum's grey bevelled buttons.** uQ's Kvantum theme named a base
  theme that Kvantum never used, so every Qt app fell back to Kvantum's built-in grey 3D style
  with a blue accent, whatever the uQ theme. uqd now also writes `Kvantum/uq/uq.svg`, flat rounded
  artwork drawn from the theme's colours (buttons, the default button, tabs, fields, check boxes,
  radios, sliders, progress bars, list selections, menus), and a full `uq.kvconfig`. OK, Cancel and
  Apply, tabs and the rest now match uQ's own windows in every theme, light or dark, and follow
  theme changes. Apps pick it up when they next start.

## [0.3.7] - 2026-11-17

### Added

- **A text style for every island** (`shell.bar.options.all.text`), set on the Bar editor's "All
  islands" page. Islands with no text of their own use it; an island's own text, even the
  theme's, still wins.
- **Edit mode opens the Bar editor.** Editing the bar (right-click an island, Edit Islands, or
  SUPER+ALT+B) now also opens a dialog with every island on the bar, every island type to add, the
  chosen island's own settings (size, text and what it shows) and an "All islands" page to set one
  size or text style for the whole bar. The screen under the bar dims while it is open, so the
  bar stays lit and shows each change. Esc closes the dialog and edit mode goes on; S on the edit
  panel opens it again.
- **A Storage cleanup island (crumBS).** Shows how much space `crumbs scan` says can be freed and
  turns amber at a size you choose (`shell.bar.options.crumbs.warn_gb`, 5 GB by default). Its popup
  lists the biggest categories and opens crumBS's Storage page. Hidden without crumBS.
- **The System monitor shows the graphics card.** Use, video memory and temperature, for NVIDIA
  (through `nvidia-smi`) and AMD (through sysfs). Options choose which readings the island shows:
  processor, memory, graphics card, temperature (`shell.bar.options.sysmon`).
- **The Security island's notifications can be switched off** (`shell.bar.options.security.notify`).

### Changed

- **Other apps follow the uQ theme.** Sessions now run `uqctl setup --apps`, so GTK, Qt and
  terminal apps get uQ's colours from the first login. When Qt app theming is on, uqd also keeps
  qt6ct's fonts and a per-theme marker in step (so running Qt apps reload their palette when only
  the colours change), and writes uQ's colour scheme into `~/.config/kdeglobals` so Kirigami and
  KDE apps (Dolphin, Kate) stop being Breeze Light. A kdeglobals that already holds another
  colour scheme is left alone. With `adw-gtk-theme` installed (new optional dependency), uqd sets
  the GTK 3 theme to `adw-gtk3` or `adw-gtk3-dark`, and `gtk-3.0/gtk.css` defines libadwaita's
  colour names, so GTK 3 apps follow the theme too.

## [0.3.6] - 2026-11-17

### Added

- **A Security island in the bar.** A green, amber or red ring shows oysterAV's security state,
  checked every two minutes. Click it to see the reasons and open oysterAV's Security page in
  Settings. It sends one notification when the state gets worse, and hides itself when oysterAV
  isn't installed. It is in the default bar of new users; add it to an existing bar with Edit,
  Add an Island.


## [0.3.5] - 2026-11-17

### Changed

- **An unfocused tab's icon no longer shows the close ×.** The × now appears only on the focused
  tab, so a stray click on a background tab switches to it instead of closing it.

## [0.3.4] - 2026-11-17

### Changed

- **Icon-only tabs keep their icon on hover.** The close × appears after the pointer rests on the
  tab for 400 ms, and a click before then goes to the tab instead of closing the window.
- **Settings cards are as tall as their rows**, not stretched to match the card beside them, so
  short cards no longer have blank space under them.
- The look=see>do_ notice after a `>` command now reads "Click the terminal to switch to it."
- **Minimised tabs are a little less faint** (70% opacity, was 50%), so they stay readable.

## [0.3.3] - 2026-11-17

### Added

- **look=see>do_ opens on Recents and five pinned squares.** Under the search pill: the apps you
  opened lately (from look=see>do_ or the app menu), then five squares for the apps you choose.
  A square opens its app (Alt+1 to 5 too); an empty square, **Edit**, or a right click lets you
  pick, change or remove the app. Both go away as soon as you type.
- **A `>` command drops your terminal down from the pill.** Enter opens the default terminal
  floating under the pill with the command running in it. look=see>do_ stays until you click the
  terminal, which focuses it and closes look=see>do_. Shift+Enter still runs the command in the
  background.

### Changed

- **Packaging: building uq skips its test suite by default.** CI runs the full suite before every
  tag, so `makepkg` and AUR helpers no longer spend about a minute on it. `UQ_CHECK=1 makepkg ...`
  runs it.
- The search field is now a pill of its own, with the results card below it.

### Fixed

- **Updating uq can no longer leave Hyprland in emergency mode when `base.lua` is missing for
  more than a second.** Hyprland reloads when a file it read goes away and not when it comes
  back, and uqd's recovery looked once, a second after the failed reload: a package that takes a
  few seconds to unpack left the file missing at that look, and Hyprland stayed on its emergency
  binds ("a lua config error resulted in no binds") until a manual reload. uqd now keeps looking
  every second for up to two minutes and reloads once the file is back.

## [0.3.2] - 2026-11-16

### Changed

- **Settings rows no longer stretch across a wide window.** On a big window a label sat at one
  edge of a card and its switch or field at the other. Every page, and every app's page built on
  the shared components, now lays its cards out in a centred block with one rule: no column is
  wider than 44 grid units (about 800 px), a second column appears once there is room for two
  (about 1400 px), and a card that spans both columns puts its plain rows two to a line.
  `SettingRow` also caps itself at that width wherever it is used.
- **Open-window tabs keep their titles until they are icons.** A tab used to drop its title as
  soon as it narrowed below Large. Now the title stays (elided) at every size but Icon, and an
  icon-sized tab shows the title in a tooltip when you hover it.
- **A minimised window's tab is an icon, greyed, at the end of the tabs.** Whatever the tab order,
  minimised windows come last, the one minimised most recently at the very end. Choosing one brings
  the window back as the last column on the workspace, focused. (Its icon no longer closes the
  window when clicked; middle click and the menu still do.)

## [0.3.1] - 2026-11-16

### Fixed

- **Terminals themed by uQ no longer print a foot error.** foot 1.28 refuses the `[colors]` section
  uQ wrote to `foot.ini` (`invalid section name: colors`), so every new foot window opened with an
  error line. uQ now writes `[colors-dark]`, which foot 1.26 and newer read. foot 1.25 and older do not
  know that name.

- **Choosing a minimised window's tab now leaves that window focused.** The window came back and
  took focus for a moment, then focus snapped back to the window you had been in: the shell's
  column policy sizes a returning window like a new one, which focuses it and hands focus back to
  whatever had it. Restoring a window now ends by focusing it (pointer kept where it is), so the
  window you chose is the one that has focus when the sizing is done.

## [0.3.0] - 2026-11-16

### Fixed

- **Moving a window with Super+drag no longer sets the rest of the desktop off.** Hyprland lifts a
  tiled window out of its layout the moment the move starts, and the shell took that for a window
  closing or turning floating: it scrolled the view, moved focus about, hid and showed pages,
  made the window left alone Full and fitted the lifted window to the screen, all while the
  pointer held it. The mouse binds now send a start and an end event (two extra `hl.bind` lines
  each in `generated.lua` and `base.lua`), and the shell waits for the end and then looks at the
  windows as they are. Hyprland also now needs the pointer to travel 8 px
  (`binds.drag_threshold`) before a click on a window becomes a move, so a plain Super+click no
  longer lifts the window and reflows the others. A Full window that is moved comes back Full
  (Hyprland un-maximizes it for the move). Checked on a live Hyprland in CI
  (`scripts/drag-live.sh`).
- **look=see>do_'s Web, Open windows, Settings and Files groups can be switched off and
  reordered.** Settings → Shell → Search providers only listed the calculator and Run, though the
  launcher already honoured a saved off switch for the others; they are listed now, and the
  Files group orders all its file types together. Open windows follows its switch too.
- **Run's row says what it does.** It read "in a terminal-less scope"; it now says "Runs in the
  background, without a terminal".
- **Print opens one area selection, with no full-screen capture first.** `uq-screenshot` used to
  grab the whole screen, then open satty over it (the screen went lighter) with its own crop
  tool, so you saw a second selector after the first. Now you pick the area with slurp, only
  that area is captured, and satty opens for marking it up. A second press while a capture is
  open does nothing, so a Print binding of your own in `user.lua` can no longer start a second
  selector beside uQ's (remove that binding, uQ's own does the job).

### Added

- **Keyboard shortcuts for windows in the scrolling layout.** Super+F makes the window Full, or
  back to Half. Super+Shift+Left/Right moves its column, and Super+Ctrl+Left/Right makes the
  column narrower or wider. They are listed under Windows in Settings → Keyboard shortcuts, so
  you can change them. Checked on a live Hyprland in CI (`scripts/drag-live.sh --scenario keys`).

- **look=see>do_ can do things: a Commands group.** Type `lock`, `suspend`, `log out`,
  `restart` or `power off` for the power actions, or `profile` / a profile's name to switch
  profiles or go back to normal. The ones that end the session are never the top hit, so a
  half-typed word can't log you out on Enter. It has its own switch under Settings → Shell →
  Search providers.
- **Shift+Enter runs a row's second action.** On a `>` row it runs the command in your chosen
  terminal and keeps the window open until you press Enter; on a provider's row it calls the
  row's second action (emobie's "type it").
- **Settings → Shell → Screenshots → Print key.** Choose what Print captures: an area (the
  default, marked up in satty), the whole screen or the focused window. Shift+Print and
  Super+Print keep taking the screen and the window.
- **App pages in Settings can look like Settings' own pages.** A page that says `uq_api = 2`
  may use `SettingsPage`, `SettingsTab`, `SettingsCard` and `HelpTip`, so it gets the same tabs,
  cards and two-column layout, and `UqAppIcon`, which shows an app's icon from the icon theme
  (or its first letter). The page test kit has stand-ins for all five, and
  `uqctl integrations check` refuses a page that uses them while saying `uq_api = 1`. Pages that
  say `uq_api = 1` work as before.
- **App pages can show progress and preview a change (`uq_api = 3`).** A command with
  `output = "ndjson"` can be run with `ctx.command.stream(id, args, onEvent, onDone)`, which
  hands the page each JSON line as it arrives (for a progress bar) instead of one answer at the
  end. A command with `confirm` can also say `preview = "<command id>"`: Settings first runs that
  read and shows what it would change, grouped, with sizes and whether each can be put back,
  before the person confirms; a plan that would be refused offers no Confirm. The page test kit's
  `FakeContext` has `stream`, and `uqctl integrations check` refuses these in a page that says
  an older `uq_api`.

### Changed

- **A window moved with Super+drag lands by the same rule as a tab dropped on the screen, and
  shows where first.** While you hold it, the screen outlines the half of the page it would take
  (the frame a dragged tab shows); let go over the left or right half and it joins that half. Before,
  Hyprland put it down by its own rule (near an edge a new column, else stacked into the column
  under the pointer), which moved other columns about and could differ from a tab drop. Moved and
  put back where it was, it now stays in its place.

- **Spotlight is now look=see>do_.** The launcher on Super + Space has a new name, and its
  names inside uQ follow: the shortcut is `uq.lookseedo`, the layer namespace `uq-lookseedo`, the
  IPC surface and the Hyprland global `uq:lookseedo`, and the four-finger gesture action
  `uq:lookseedo`. Stored shortcut overrides, custom shortcuts, profiles and gestures using the
  old names are converted when uQ loads them. Scripts calling `qs ipc ... call uq open
  spotlight` need the new name.
- **Tiled windows can't be resized from the screen's outer sides.** Super + right-drag took a
  tiled window by whichever edge was nearest, the outer ones too, moving the window off its side
  of the screen. It is now unbound by default: tiled windows resize only by the grips in the gaps
  between them (side by side, or stacked). To resize floating windows with the mouse, bind
  **Resize the window with the mouse** again in Settings → Shortcuts.
- **Dependencies updated:** zbus 6, minijinja 3, quick-xml 0.42 and toml 1.2, and the CI
  actions (checkout 7, upload-artifact 7, download-artifact 8). No change in behaviour.
- **Packaging: `uq` depends on the pin it is tested with** (`uq-hyprland-pin>=0.56.2`, from
  `_pin` in the PKGBUILD), so an updated uQ can't be installed beside an older pin that allows a
  Hyprland its config doesn't support. After an upgrade, pacman now says to log out and back in:
  uqd and the shell keep running the old version until then.

## [0.3.0-rc.8] - 2026-11-16

### Fixed

- **Dragging tabs in Open windows works in every sort.** Before, a tab could only be dragged
  into a new place while the island sorted by screen order; in any other sort it lifted and
  followed the pointer, then nothing happened. Now the window moves to where its tab was
  dropped (first or last when dropped at an end, otherwise just after the tab on its left), and
  the island switches to screen order so the tabs match the windows.

## [0.3.0-rc.7] - 2026-11-16

### Added

- **Spotlight searches your files.** Files and folders in your home folder and on drives under
  `/mnt`, `/media` and `/run/media` show grouped by type: Folders, Documents, Images, Audio,
  Video, Code, Archives and Other files. With `plocate` installed, files elsewhere on the system
  show as System files.
- **Spotlight searches inside files.** A Contents group lists files whose text holds what you
  typed, with the line that matched. With KDE's Baloo indexing, it uses Baloo, which also reads
  PDFs and office files; without it, Spotlight reads your text and code files for a moment.
- **Spotlight finds settings and open windows.** Every page and setting in Settings shows under
  Settings and opens there. Open windows show under Windows; choosing one focuses it, or brings
  a minimised one back.
- **Type a web address in Spotlight** (`example.com`, `https://…`, `localhost:3000`) to open
  it in your default browser.
- **KDE Wallet unlocks at login.** The login screen's PAM file, `/etc/pam.d/uq-greetd`, opens
  KDE Wallet with your password the way KDE's own login screen does, so Dolphin and other KDE
  apps stop asking for it. It needs `kwallet-pam` (now an optional dependency) and a wallet
  named `kdewallet` with your login password; without them, logging in works as before. If you
  changed that file yourself, pacman keeps yours and leaves a `.pacnew` to merge.

### Changed

- **Spotlight matches more carefully.** An app's description and keywords, and a setting's
  label, match by whole words, not letters scattered through them, so typing "report" no
  longer lists unrelated apps.

### Fixed

- **Spotlight no longer looks broken while you type.** The window resized after the panel did,
  so while results arrived the panel was cut off with no bottom edge; now it grows inside a
  window that stays put. A long list fades out instead of ending on half a row, the type label
  is shown only on the top hit, and a search with no results says "No matches".
- **Dolphin's "Open Terminal Here" opens kitty.** KDE apps look for a terminal in
  `~/.config/kdeglobals` and fall back to Konsole, so without Konsole the action did nothing.
  uQ now sets `TerminalApplication=kitty` there when kitty is installed and no terminal is named;
  a terminal you chose yourself is kept.

## [0.3.0-rc.6] - 2026-11-15

### Added

- **uQ tells logind when you are away.** After the first idle stage you have set (dim, lock
  or screens off; five minutes when none is), the session's idle hint is set, and cleared on
  your next input. Stay awake and other inhibitors hold it off. Schedulers such as scdr read it.

### Changed

- **Every app runs as an app.** The terminal shortcut (SUPER + Return), Settings opened from the
  bar or desktop menu, Welcome, and the browser a news link opens now run in a scope of their
  own in `app.slice`, as the launcher's apps always have. Before, they ran inside Hyprland's
  session or the shell's own service, so a scheduler such as scdr couldn't tell them apart from
  the desktop: focusing the terminal gave it no boost and dropped the boost from the app you
  left.

## [0.3.0-rc.5] - 2026-11-15

### Fixed

- **"Last activity" order in Open windows** no longer counts a notification backend's state
  updates as new notifications, so the newest app isn't shown as always active.
- **"By system usage" with more than one screen**: each screen's island no longer wipes the
  others' readings, which made most windows read 0% processor.
- **Window titles in Open windows tabs** keep updating while a title changes quickly (a progress
  bar in a terminal); before, they froze until it stopped.
- **Progress notifications** (built-in server) update their card in place instead of recreating
  every popup and centre card on each update.
- **uqd** no longer retries a failing file write about every second (its own temporary file
  woke it again); it waits the minute it was meant to.
- **Fewer wakeups**: the bridge follows only uqd's and the notification server's names on the
  bus, not every client joining and leaving; edge indicators do no work while switched off; a
  focus change asks Hyprland only for the window list; the opening-order map of Open windows
  forgets closed windows; Settings' Welcome page reaps the programs it starts; no "Could not
  load icon" warning per tab when the icon theme lacks the fallback icon.

## [0.3.0-rc.4] - 2026-11-15

### Added

- **Full and Half windows.** In the scrolling layout, Open windows tabs have **Full** (the
  screen's width) and **Half** buttons, as the tab's width allows: an Icon-size tab turns into a
  close button under the pointer; Small shows Full or Half (whichever the window isn't) under the
  pointer; Medium shows both; Large adds the title. The focused window's tab grows to Medium.
  A window opened from a Full window gets a screen of its own right after it; one opened from a
  Half window opens Half beside it; the last window left on a workspace becomes Full.
- **Resize windows by dragging the gap between them.** Between two columns, the gap moves and
  only the gap: one column widens by what the other gives up, and their outer edges stay put.
  Between two windows stacked in a column, the upper one's height changes and the lower one gets
  the rest. A small grip and a resize cursor show in the gap under the pointer.
- **Drag tabs to reorder windows.** In the scrolling layout, dragging a tab in Open windows to a
  new place moves its window's column to match, so the tabs and the windows stay in the same
  order.
- **Drop a tab on the screen.** Drag an Open windows tab down onto the screen below and its
  window joins the screen shown there, as half of it: beside a Half window alone it fills the
  empty half; on a Full window both become Half; on two Half windows it takes the half it is
  dropped on, pushing that window out to that side. Dropped on its own screen, a Half window on
  its own moves to the other half (the tabs keep their order) and two Halves swap. While
  dragging, a see-through copy of the tab rides under the pointer and the place the window would
  take is outlined.
- **Windows sharing a screen are framed.** Two Half windows on one screen get a light frame
  round them together; a window on its own has none.
- **Minimise from the tab's close button.** A tab's X first asks "Minimize to Tab?" (Always
  minimize instead of close / Never minimize instead of close / Cancel), and the answer is kept;
  change it in the Open windows island's settings (**A tab's close button**). X on a minimised
  window's tab closes it.
- **Whole screen pages.** In the scrolling layout, windows fall into pages a screen wide (a Full
  window, two Half ones, or a Half on its own), and the view always shows one whole page: no
  window is left cut by the screen's edge. Beside a Half window alone on its page the rest of the
  screen stays empty: the next page's window is hidden until its own page is shown, so it doesn't
  show there or while the view slides past.
- **Fill the rest.** An island can grow into the bar's empty space beside its zone (edit mode →
  the island's settings → **Fill the rest**). Open windows does unless you turn it off; the
  centre zone stays centred.
- **Windows that want attention get a dot.** When a window's app sends a notification, or the
  window asks for attention (Hyprland marks it urgent), its Open windows tab gets a dot in the
  theme's accent colour on the app icon until you focus the window. A window scrolled out of the
  strip marks **+N** instead, and the window list says **Wants attention**. Notifications from
  the app you are using mark nothing.

### Changed

- **Open windows follows the screen.** Tabs are in the order windows sit on screen (the new
  default order, **Screen order**); a minimised window keeps its place, dimmed. Choosing a
  window from **+N** centres the strip on it.
- **The bar fits every screen exactly.** Islands sit on a grid that spans each screen's bar,
  from a laptop to 4K, and keep about the width of their size. They are as far apart as windows
  are, and the bar lines up with the windows below it, following Settings → Look. A separator
  leaves a little more room between its neighbours.

### Fixed

- The screen-edge indicator's window frame matches real windows (their top, height, border,
  rounding and colours) instead of sitting lower and shorter.
- An Open windows tab's close button no longer pokes out past the tab's frame when the tab is
  at its narrowest Medium width.

## [0.3.0-rc.3] - 2026-11-14

### Added

- **A Tray island for other apps' icons.** Other apps' tray icons (Steam, Discord, password
  managers…) can have an island of their own, apart from uQ's Status island (network, sound,
  battery, quick settings). It shows as many icons as fit its size and a **+N** button listing
  the rest; clicks, menus, the wheel and tooltips work as before. While it is on the bar, Status
  shows no tray icons. A new user's bar has it before Status; on your own bar, add **Tray icons
  of other apps** from **Add an Island** (until then Status keeps showing them).
- **Each island's text, your way.** In edit mode, an island's settings now have a **Text**
  section: the **font** (the theme's, its monospaced font, or any installed font, found by
  name), **formatting** (bold, italic, all capitals) and the **text size** (70% to 150% of the
  theme's, in steps of 10%). **Use the theme's** puts it back. Only the island itself changes;
  its popup keeps the theme's text.
- **Keep windows on screen.** A floating window that opens bigger than its screen, or hanging
  under the bar or off an edge, is shrunk and moved so all of it shows, on whichever screen it
  is on (any size or scale). This also happens when it turns floating, moves to another
  workspace, or screens are added or rearranged. A window you drag part-way off screen yourself
  stays where you put it. On by default; Settings → Shell → Windows → **Keep windows on
  screen**.
- **Custom island size.** Drag an island's edge past Large and it becomes **Custom**, growing
  one Icon size at a time (up to 24 wide); drag it back in to shrink it, step by step, back to
  Large. + and − in edit mode and **Narrower**/**Wider** in the island's settings do the same.
  A Custom island shows what it shows at Large, with more room, and still steps down to fit a
  small screen.
- **Edit the bar on the bar.** Right-click any island for the **uQ Island Menu**: **Edit
  Islands**, **Add an Island** and **Remove**. In edit mode (also Super+Alt+B, or **Edit the bar**
  in Settings → Shell) drag islands between the left, centre and right of the bar, drag an
  island's edge to resize it, and click it for its settings; Esc (or **Done**) finishes. From the
  keyboard: ← → choose an island, Shift+← → move it, + and − resize it, Enter opens its settings,
  Delete removes it, A adds one. Changes apply at once on every screen and are kept; your current
  bar carries over as it was.
- **Four island sizes.** Every island is **Icon** (a square), **Small**, **Medium** or **Large**:
  2, 4 and 6 times the Icon size, and each shows more as it grows (the clock adds the date, the
  weather its city and the day's high and low, Status its volume and tray icons). Islands never
  overlap or get cut off: when they don't all fit a screen, the biggest step down a size, and
  only when every island is already an Icon are the least important left out (edit mode says
  how many).
- **New islands for the bar.** Add any of these from the uQ Island Menu or edit mode:
  - **Weather**, now its own island, with today's high and low and the next hours. Only the city
    you choose is sent to Open-Meteo, as before.
  - **Stock ticker**: your symbols scroll by with price and day change (▲/▼ as well as colour);
    click for a list with the day's range. Quotes come from a free, delayed source, and only the
    symbols are sent.
  - **News headlines** from the RSS or Atom feeds you pick (a few are suggested); click for the
    latest headlines and open one in your browser with a click or Enter.
  - Symbols, feeds, time zones, the weather's city and the clock's seconds and date are set in
    edit mode (click the island); the islands' own popups just show their news.
  - **System monitor** (processor, memory and temperature, with every core in its popup),
    **World clock** (up to four time zones), **Now playing** (track with previous, play/pause
    and next) and **Keyboard layout** (shows and switches layouts when you have more than one).
  - **Clock** options: seconds, and no, short or long date.
  Scrolling text stops while the pointer is over it, while the screen is shared, and when
  **Reduce motion** is on (then it changes every few seconds instead). Weather, stocks and news
  are fetched only while their island is on the bar; stocks and news refresh every 5 and 15
  minutes and keep the last results when offline (marked with their age). Every island popup
  works from the keyboard.
- **Screenshots, the Plasma way.** Print freezes the screen and opens it in satty with the crop
  tool: drag an area, mark it up (arrows, boxes, text, blur), then Enter copies and saves it to
  `~/Pictures/Screenshots`. Shift+Print takes the whole screen and Super+Print the focused window,
  both copied and saved at once. All three are on the Keyboard shortcuts page, and **Screenshot**
  is in Spotlight and the app menu. (Spectacle itself only runs on KDE's own compositor.)
- **Open windows, like browser tabs.** The Open windows island has a pill for every window on
  the workspace you're on (windows you minimised from it show dimmed): its icon, its title and a
  close button. As more windows open the pills share the island and shrink, down to the icon and
  close button; past that, arrows scroll the pills and **+N** lists every window. Left-click a
  pill to focus the window (or bring it back), middle-click to close it, right-click for
  Minimise, Maximise, Float, Pin the app, Move to workspace, Close and the uQ Island Menu. Order
  them in the island's settings (edit mode): **Last opened** (the default, oldest first, so new
  windows appear on the right), **Last activity** (the app that last sent a notification),
  **By pin**, **By system usage** (processor and memory) or **By name**, each either way round.
- **The app menu island shows pinned apps that aren't open.** Open an app and it moves to a pill
  on Open windows; close its last window and it comes back.
- **The window beside this one, at the screen's edges.** Push the pointer against the left or
  right edge of a screen, even over a fullscreen app, and the edge lights up with a small tab
  showing the icon of the window on that side. Click, or turn the wheel, to go there: the
  scrolling layout scrolls to it, and past the last window the tab offers the nearest workspace
  on that screen with windows in it (its number is shown). Nothing shows when there is nothing
  on that side, on an edge shared with another screen, or while locked. On the Shell page of
  Settings, **Show the window beside this one at the screen's edges** turns it off, and **Show
  the window's title on the tab** adds the title (hidden while the screen is shared). **Show it
  as: a slice of the window** swaps the tab for a strip of the neighbouring window itself, its
  near edge peeking in with its rounded corners and border, as the scrolling layout shows the
  column beside the one in view. It stays at the edge while a fullscreen or maximized window
  hides its neighbours, so every window can still be reached with a click or the wheel, and
  its border takes the accent colour when you point at it. While the screen is shared the
  slice shows the app icon instead of the window.
- **A right-click menu on the desktop.** Right-click empty desktop space (anywhere no window, bar
  or panel is) for **Create workspace +** (a new empty workspace, switched to), **Open** (your
  terminal, file manager and text editor by their own names and icons, as set on the Default apps
  page, and uQ Settings), **Appearance** (Change Wallpaper, Light Mode, Dark Mode, with the current
  one ticked) and **System** (Log Off, Lock, Restart, Shutdown; Restart and Shutdown go through the
  power menu's 30 s countdown). It opens at the pointer on any monitor and stays on screen near the
  edges; Up/Down, Right/Left, Enter and Esc work, and a click outside closes it. Right-clicks on
  windows, the bar and other panels still go to them.

### Changed

- **No second count beside noti-fi's bell.** With noti-fi, the Notifications island shows only
  noti-fi's icon, which already carries the count, not a number beside it.
- **Screen-edge indicators only point at windows out of view.** A window already wholly on
  screen gets no indicator (click it where it is); one partly or wholly off screen, behind a
  fullscreen window, or on another workspace still does.
- **The screen-edge indicator looks like a window just off screen.** Reaching the edge brings in
  the near edge of a window frame (at that window's own height when it is in this layout) in
  place of the thin line, with the app tab beside it as before.
- **Settings fits small windows.** In a narrow window the page list becomes a column of icons
  (names in tooltips), a page's tabs move under its title and wrap, a setting's controls go under
  its label when they don't fit beside it, and cards that span two columns stack instead of
  overlapping. The login screen preview and the clock on Date and time shrink or wrap to fit.
  Nothing is cut off at the smallest window size.
- **Weather has its own island.** The city is chosen in edit mode (or from the Weather island's
  popup), and the clock's popup keeps the calendar. The old on/off switches for the five islands
  in Settings are replaced by edit mode on the bar, and the Windows island lists the windows it
  doesn't show in a popup instead of growing across the bar.
- **Settings, redesigned.** Every page (except Shell, which follows the bar's own redesign) is
  split into tabs of two-column cards that fill a 1920x1080 window. Rows lead with an icon, labels
  are short, and longer explanations moved into "?" tooltips. Pages show rather than describe:
  theme tiles in each theme's own colours, a live window preview for gaps and corners, layout and
  rotation pictures, a battery gauge, power-mode tiles, a login screen preview, keyboard layouts
  and shortcuts drawn as keycaps, sample dates and money for your formats, and app icons in
  default apps, startup apps and rules. Search still finds every setting and opens its tab.
- **Quick settings has tabs.** The Control Center (Super+A, or the Status island's button) is
  split into **Sound**, **Network** (Wi-Fi and Bluetooth), **Display** (brightness, theme,
  dark/light, layout), **System** (battery, power profile, Do Not Disturb, Stay awake, profiles)
  and **Apps** (shown only when an app adds a tile), instead of one long list. The tab you pick
  stays while the panel is open and next time you open it. Left and Right move between tabs,
  Home and End jump to the first and last, and Ctrl+Tab / Ctrl+Shift+Tab switch tabs from
  anywhere in the panel. **Settings…** stays at the bottom of every tab.
- **Click to focus.** A window takes the keyboard only when you click it; moving the pointer over
  it no longer does (scrolling still reaches the window under the pointer). Put
  `hl.config({ input = { follow_mouse = 1 } })` in `user.lua` to have focus follow the mouse.
- **The login password unlocks the keyring.** The login screen now uses its own PAM service,
  `/etc/pam.d/uq-greetd` (greetd's, plus GNOME Keyring), so saved passwords are unlocked at login
  instead of asking again. `gnome-keyring` is now a dependency. An `/etc/uq/greetd.toml` you
  changed yourself (auto-login) keeps its `.pacnew`; add `[general] service = "uq-greetd"` to it.
- **One Wi-Fi icon.** nm-applet's tray icon is left out, since uQ shows the network beside the
  tray; nm-applet keeps running for VPN and enterprise Wi-Fi password prompts.
- **noti-fi's icon replaces the bell** while noti-fi handles notifications, and leaves the tray:
  left click does what it does in noti-fi, right click opens its menu, middle click toggles Do Not
  Disturb. With uQ's own notifications the bell stays.

### Fixed

- **Choosing a window in Open windows no longer moves the pointer.** The pointer stays where it
  is; a window out of view (a scrolled-away column) is scrolled into view. The screen-edge
  indicators no longer move the pointer for a moment either: Hyprland's pointer warp is now
  switched off for the focus instead of the pointer being put back afterwards.
- **The login screen no longer starts a keyring for itself.** greetd ran the greeter's own
  session (user `greeter`) through `/etc/pam.d/uq-greetd` too, so GNOME Keyring started a daemon
  for `greeter` that failed to create `/.local/share/keyrings` and logged "couldn't unlock the
  login keyring". The greeter now has its own PAM service, `/etc/pam.d/uq-greeter` (greetd's
  stack without the keyring), named by `[default_session] service = "uq-greeter"` in
  `/etc/uq/greetd.toml`; logging in still unlocks your keyring through `uq-greetd`. An
  `/etc/uq/greetd.toml` you changed yourself (auto-login) keeps its `.pacnew`; add
  `service = "uq-greeter"` under its `[default_session]`.
- **Settings fixes:** adding a pointing device under Input → Devices no longer resets its speed
  to 0; keyboard, mouse and touchpad rows show when `user.lua` overrides them; the Login screen
  page's theme box is never blank; deleting a restore point asks first; the Login screen page
  comes and goes with uQ's login screen without restarting Settings (and no longer reappears on
  machines without it); searching for "Metered" or "Addresses and DNS" lands on a row you can see.
- **Packaging metadata matches the PKGBUILD again.** `.SRCINFO` now lists `kcolorscheme` and
  `kconfig` (build and runtime), and the packaging test checks the whole `depends` array for
  `polkit` instead of one exact line.
- **An app's bar or quick-settings widget runs its new code after a package update.** The shell
  kept the widget's old QML until it restarted. The bridge now sends a digest of each widget's
  files, and when it changes the shell loads the widget afresh.
- **Settings looks like the theme.** Outside Plasma, Kirigami took its colours from KDE's
  defaults, so Settings was Breeze Light with dark controls on top, whatever the theme. uqd now
  renders the theme as a KDE colour scheme (`~/.local/state/uq/theme/kde/uq.colors`), and Settings
  uses it, with the theme's icons and interface font. It follows a theme or light/dark change
  while it is open (controls drawn by Kvantum change at the next start). Dropdown lists are at
  least as wide as their box, the selected row in lists and menus uses the theme's text-on-accent
  colour, and Settings falls back to the Fusion style instead of failing when
  qqc2-desktop-style is missing. Plugin pages get the new colours as well.
- **Updating uq no longer leaves Hyprland in emergency mode.** Hyprland reloads its config when
  a file it read changes, and a package update replaces `/usr/share/uq/hypr/base.lua` by
  removing and rewriting it: a reload in between failed its `require` and left only Hyprland's
  emergency binds ("a lua config resulted in no binds"). uqd now follows Hyprland's
  `configreloaded` event, and when a reload failed only because a config file was missing that
  is there again, it reloads once more (at most once every 10 s).
- **`notify takeover --now` works on a uQ session that has been up a while.** uQ keeps the
  notification name with its built-in server until it has connected to noti-fi's socket, and it
  looked for that socket on the bridge backoff, every 30 s after the first half minute; noti-fi's
  takeover waited 10 s and rolled back. While the socket file is missing, uQ now looks every 3 s
  (the backoff still paces failed connects). noti-fi's takeover also waits longer when uQ holds
  the name.
- **Welcome's "Choose a look" buttons** showed `[object V4ReferenceObject]` and applying one said
  the theme wasn't installed; they show each theme's name and apply it (#40).
- **Settings pages no longer draw over each other** when you click through the page list
  quickly: pages switch at once, without the cross-fade (#40).
- **The bar's icons show on a fresh install.** The session runs Qt through qt6ct, which has no
  icon theme until your own `qt6ct.conf` names one, so the volume, battery and network icons,
  Settings' app icon and every app without its own icon were blank or a magenta square. uqd now
  writes the theme's icon theme to `~/.local/state/uq/theme/shell.env`, the shell and lock load it,
  and the shell restarts by itself when the icon theme changes (switching between light and dark
  switches Papirus-Light and Papirus-Dark, so it restarts then too).
- **The login screen no longer starts a desktop session for the `greeter` account.** Hyprland
  started `hyprland-session.target` there, which brought up portals, PipeWire and xdg-user-dirs
  for an account whose home is `/`, and left a failed `xdg-desktop-portal-gtk` at every boot.
- **Settings' drop-down lists no longer log a TypeError each** (`positionToRectangle … is not a
  function`) under the KDE desktop style.
- **The Users page opens again.** It used `Kirigami.Avatar`, which Kirigami 6.31 no longer has, so
  the page didn't load, and every page opened after it was drawn on top of the page before. A
  user's picture is now uQ's own, with their initial when there is none.
- **A Settings page that can't load says so** in its place, with the error, instead of leaving
  the previous page drawn underneath every page after it. `uq-settings --screenshots` exits 1
  over one, and a new test opens every page in CI.
- **Opening Settings on a page no longer toggles its window maximized.** Each `uqctl settings
  <page>` (and each link from the shell into Settings) maximized the open window or restored it,
  and Settings remembered whichever state it ended in.
- **Qt apps get the theme's icons.** With `uqctl setup --apps`, qt6ct loaded uQ's colours but
  named no icon theme, so Qt apps (Dolphin, uQ Settings) found no themed icons. uqd now keeps
  `icon_theme=` in that `qt6ct.conf` in step with the theme, as it does gsettings' for GTK apps,
  and leaves a `qt6ct.conf` of your own alone. Apps pick it up when they next start.
- **Drop-down lists in Settings have a maximum width**, so a long choice no longer squeezes the
  row's label (on Input, "Switch layouts with" wrapped two letters a line).

## [0.3.0-rc.2] - 2026-11-12

### Added

- **Pages from scdr, crumBS, noti-fi, XZram and scale_tail in Settings.** **Scheduling** shows
  whether scdr is on, pauses and resumes it, and edits per-app rules and the scheduler.
  **Storage and cleanup** shows disk use, cleans caches and leftovers, puts a cleanup back and
  uninstalls apps. **Notifications** sets do not disturb, automatic do-not-disturb and how much
  history noti-fi keeps. **Memory and swap** changes the zram size and algorithm and the
  swappiness. **Tailscale** connects, picks an exit node, accepts routes and signs out. The pages
  ship with those apps (update the app to get its page) and appear under **Apps** when the app is
  installed. New optional dependencies `xzram` and `scale_tail`. A weekly check runs each app's
  page against uQ (`.github/workflows/companions.yml`).
- **Display arrangements, the main display, and touchpad gestures.** The Displays page can
  **Remember for these screens**: each arrangement is matched by the make, model and serial of
  every connected screen (not by port), and when screens are plugged in or out uqd switches to
  the one for the new set within about 2 seconds, with no prompt (only when the set of screens
  changes, so a layout you keep stays until then); **Switch arrangements when
  screens change** turns it off, and automatic switches aren't recorded in History. A **main
  display** gets notifications, the volume pop-up and Spotlight, starts the session, and is the X11
  primary when `xrandr` is installed (new optional dependency `xorg-xrandr`). **Span across
  displays** draws one wallpaper over all screens. The **workspace planner** puts workspaces on
  screens one after another, in turn or by hand, and moves them back when a screen returns.
  **Bar per screen** shows the bar on all screens, the main one or chosen ones, and never on none.
  The Input page gains **touchpad gestures** with conflict checks (the editor warns and uqd
  refuses a save that Hyprland would refuse) and the workspace swipe options. New `uqd` call
  `RememberMonitors`; `ListOutputs` gains `roles` and `arrangement`; `SetSection("monitors")` now
  takes every key except the layout. The three-finger swipe moved from `base.lua` into
  `generated.lua`, so a gesture of your own in `user.lua` that overlaps uQ's makes Hyprland
  refuse the config.

### Fixed

- **Recording a shortcut on the Keyboard shortcuts page works on Hyprland.** Capture never
  started, because Hyprland only registers a submap that holds at least one bind; uQ's capture
  submap now has one placeholder bind (`SUPER+SHIFT+CTRL+ALT+XF86Launch9`). Found by the new live
  checks in `tests/live`.

## [0.3.0-rc.1] - 2026-11-11

### Added

- **Settings pages: longer D-Bus deadlines for writes that may ask for a password.** A page's
  `[dbus]` table takes `timeout_ms = { Method = <ms> }`, up to 120 seconds, for listed methods
  only; every other request still ends within 2 seconds. Checked by the manifest loader and
  `uqctl integrations check`. See docs/settings-pages.md.
- **`uqctl integrations check --no-programs`.** Skips only the check that each command's and
  app action's program is installed, so an app's CI can check its `uq/` folder without
  installing the app. Paths are still checked.
- **Settings pages may ship sibling files.** A page folder may hold a `logic.js` imported from
  its QML (`import "logic.js" as Logic`) and further component files; tested and documented in
  docs/settings-pages.md.
- **Settings pages follow changes instead of polling.** A page's read `[[command]]` takes a
  `watch` table (files, absolute or under `~/`, and D-Bus signal matches on the session or system
  bus); `ctx.command.watch(id, callback)` runs it now and again after each debounced burst of
  changes, one run at a time, until `ctx.command.unwatch` or the page closes. See
  docs/settings-pages.md.
- **`ctx.openApp(desktopId)` for Settings pages.** A page can open an app (its own full app,
  say) by its `name.desktop` id, the way the launcher does (`uqctl launch`), detached from
  Settings. Paths and other ids are refused.
- **A stable component list and a test kit for Settings pages.** docs/settings-pages.md lists the
  `org.uq.settings` components pages may use under `uq_api = 1` (`UqLabel`, `UqComboBox`,
  `SettingRow`, `SwitchRow`, `ValueSlider`, `ErrorCard`) with their properties.
  `templates/settings-page-tests/` is a kit an app copies into its repository: a stub
  `org.uq.settings` module, a stand-in `ctx` and an example offscreen `qmltestrunner` test. The
  template page now keeps its logic in `logic.js`.
- **Keyboard shortcuts.** A Keyboard shortcuts page lists every uQ shortcut by what it does:
  change its keys (press them to capture, or pick them), turn it off, reset it, or put all back.
  Add your own shortcuts: open a uQ panel, a window or workspace action, a layout, start an app
  (through `uqctl launch`) or run a command in its own scope. Two shortcuts on the same keys are
  refused, naming both. New default **Open Spotlight for emoji** (Super + period). The lock recovery shortcut stays on. New **Switch to the next profile**
  shortcut, and profiles can turn shortcuts on and off. `uqctl keys list|reset` works from a
  terminal. New `uqd` calls `ListBinds`, `PauseShortcuts` and `ResumeShortcuts`; `keybinds` is a
  `GetSection`/`SetSection` domain. A failed key capture never leaves shortcuts paused, and uqd
  resets the capture state at start.
- **Rules from apps.** Installed apps can offer window rules in
  `/usr/share/uq/integrations/<name>/rules.toml` (app ID patterns, a window title pattern, a
  workspace, full screen, float). The Window rules page lists them under **Rules from apps**,
  each off until you turn it on; turning one on is checked, rendered and verified like your own
  rules, and shows in History, where it can be undone. A rule whose app is removed stops applying
  and comes back with the app. `uqctl integrations check` checks `integrations/<name>/rules.toml`
  and `uqctl integrations list` shows the files. New `uqd` call `ListIntegrationRules` and the
  `integration_rules` section. See docs/integrating.md.
- **Emoji key.** `Super + .` opens Spotlight with `:` already typed, the emoji search an emoji
  provider such as emobie answers. Pressed while Spotlight is open, it starts the search over at
  `:`. The bind is `uq:emoji` in `base.lua`.
- **Your own themes: make, import, export and delete.** The Appearance page has **New theme from
  this one…** (seven colours per version, live contrast check, a version that is hard to read
  can't be saved), **Import…**, **Export…** and **Delete…**, and shows the theme names. Themes
  are `.uqtheme` files (TOML, `format = 1`, size-capped, schema-checked, never run) saved in
  `~/.local/share/uq/themes/user-<slug>/`; imports save a restore point and can bring window
  gaps, corners and effects. `uqctl theme list --long|import|export|delete` do the same, and the
  shell's quick settings show names. New `uqd` calls `ListThemeInfo`, `ExportTheme`,
  `ImportTheme`, `DeleteTheme` and the `ThemesChanged` signal.
- **uQ session.** A "uQ" entry in your display manager's session list. Its first login sets up
  uQ for you (no `uqctl setup` needed); if setup reports a problem, the problem goes to
  `~/.local/state/uq/session.log` and the desktop starts anyway. `uqctl setup` gains `--quiet`.
- **Login screen.** uQ's own greeter for greetd, in uQ's look: users with their pictures, the
  password field, the session to start (uQ first), and Suspend, Restart and Shut down (click
  twice). It follows the theme, variant and wallpaper chosen for it and never reads anyone's home
  folder. Wrong passwords, locked accounts and other login messages show as plain text; an
  expired password asks for a new one twice and checks they match. If it fails 3 times in a
  minute, greetd's text login takes over so nobody is locked out. Turn it on with
  `run0 uqctl greeter enable` (needs `greetd`) and off with `run0 uqctl greeter disable`, which
  brings back the display manager it replaced. See docs/greeter.md.
- **Welcome.** A short tour in Settings the first time you log in: what uQ is and the three keys
  to know, then the theme (with automatic light and dark), the wallpaper, how windows are
  arranged, your screens (only with more than one), the apps made for uQ that are installed and
  where to get the others, and saving a fingerprint for the lock screen (only with a reader and
  no finger saved yet). Every step can be skipped and every choice applies at once. Welcome
  shows once: closing it at any step counts as done. See it again from Settings → About → Show
  Welcome, or with `uqctl welcome --reset`.
- **Installer hand-off.** An installer's first-login window (bindle's app picker) can hold
  Welcome back with `$XDG_RUNTIME_DIR/uq/welcome.defer` and open it afterwards with
  `uqctl welcome`, so the two never show at once. A file older than 30 minutes is ignored, so a
  crashed installer can't hide Welcome for good. See docs/welcome.md.

- **`uq-dev`.** Use uQ and develop it on the same machine: `uq-dev session` opens a nested
  uQ desktop running a checkout's uqd and shell on a private bus with sandboxed config,
  `uq-dev run` runs an app from its checkout with throwaway config, and `uq-dev promote` /
  `rollback` install a package built from a checkout's HEAD and undo it (docs/developing.md).
- **Settings app.** `uq-settings` (Qt, Kirigami; `uqctl settings [page] [setting]` or the new
  "Settings…" button in quick settings) with Appearance and Wallpaper pages, search across
  settings, and a single instance on `org.uq.Settings1`. Third-party pages are read from
  `/usr/share/uq/settings/pages/<id>/page.toml`; a page that fails to load shows an error card.
  `uqd` gains `GetSection` / `SetSection` for the `appearance` and `wallpaper` domains.
- **Appearance.** UI and monospace fonts, font size, cursor theme and size, and icon theme, each
  overriding the theme when set. They reach Hyprland, GTK and the shell.
- **Wallpaper.** A wallpaper per monitor (or one for all): an image with fill, fit, center or
  tile, a folder slideshow with an interval, and a fallback colour. The shell draws it on the
  background layer.
- **Kvantum.** Qt apps follow the uQ theme through a generated Kvantum theme
  (`uqctl setup --apps` links it in; needs the `kvantum` package). An unchanged qt6ct.conf
  from 0.2 is switched to `style=kvantum`; one you edited is left alone with a hint. Turn it
  off with `appearance.kvantum = false`.
- **Look and layouts page.** Gaps, border width, rounding, blur (on, size, passes), shadow, and
  animations (on/off, speed) override the theme's values; workspace rules, the default layout and
  dwindle/master/scrolling options live on the same page. `uqd` gains `look` and `layouts`
  sections (stored as `[look]` and `[layout_options]`), verified with Hyprland before they apply;
  a rejected value keeps the old config and the page shows Hyprland's message. `SetLayout` also
  emits `SectionChanged("layouts")`, so the page follows the `SUPER` keybind.
- **Shell page and `shell` section.** Islands on or off, 24-hour clock, launcher providers on/off
  and order, and the terminal for `Terminal=true` apps. The bridge opens such apps in the chosen
  terminal (`X-TerminalArgExec`, else `-e`; kitty if it is missing or unparseable) and refuses to
  activate or launch from a switched-off provider.
- **Settings history, undo and restore points.** `uqd` records every settings change (who made
  it, and the values before and after) in `~/.local/state/uq/history/` for 30 days or 500
  entries, and keeps restore points of `state.toml` in `~/.local/state/uq/restore/` (automatic
  ones before the first change of each day, before a restore and when uQ is updated, 20 at most;
  your own are never removed). New `uqctl history [--limit N]`, `uqctl undo [<id>] [--force]` and
  `uqctl restore list | save <name> | delete <id> | <id>`. On D-Bus: `ListHistory`, `Undo`,
  `ListRestorePoints`, `SaveRestorePoint`, `DeleteRestorePoint`, `Restore` and a `HistoryChanged`
  signal. **Breaking for D-Bus callers:** `SetSection`, `SetSetting`, `SetTheme`, `SetLayout`
  and `SetSchedule` take a last `origin` string argument (`""` records as unknown).
- **Where a setting's value comes from.** `uqd` can explain a setting's live value (theme,
  default, uQ, `user.lua`, changed while running, or error). Setting rows in uq-settings say
  "Overridden in user.lua, line N" or "Changed while running (not by uQ)", with a Re-apply
  button. uQ reads `user.lua` and never writes it.
- **Undo and History in uq-settings.** Ctrl+Z and Ctrl+Shift+Z undo and redo your changes, a
  "Changed this session" list shows what changed (including changes "from the terminal"), and a
  History page lists restore points and past changes, with Undo, Save and Restore. The window
  remembers its size.
- **Displays page.** Arrange outputs by dragging, and set mode, refresh rate, scale, rotation,
  mirroring, VRR and on/off. A change applies live and a dialog asks to keep it; if you don't
  answer within 15 seconds (or press Escape, or the app or uqd stops), the old layout comes back.
  `uqd` gains `ListOutputs`, `ApplyMonitors`, `ConfirmMonitors`, `RevertMonitors` and a
  `MonitorsChanged` signal; only a confirmed change is saved and recorded in the history.
- **Input page.** Keyboard layouts (from xkeyboard-config's list) with variants, order and a
  switch combo, repeat delay and rate, mouse and touchpad speed, acceleration, natural scroll,
  tap-to-click and per-device overrides. `uqd` gains an `input` section and `ListInputDevices`.
- **Profiles.** A profile is a named set of settings (Look and layouts, Appearance with theme,
  light/dark and fonts, Shell, Wallpaper, and a power mode) that you turn on together and
  turn off with Back to normal, which keeps anything you changed by hand since. New Profiles
  page in uq-settings, a Profile row in quick settings, and `uqctl profile list | apply | off |
  next | export | import | delete`. Each switch saves a "Before the ... profile" restore point and
  shows in History as "from the ... profile". A power mode goes through the system's power
  service; if it can't be set, the rest still applies with a notice. While a profile that sets
  light or dark is on, the light/dark schedule doesn't switch it. Export and import use TOML
  (`format = 1`); keybinds can't be in a profile yet. `uqd` gains `ListProfiles`,
  `GetProfile`, `SetProfile`, `DeleteProfile`, `ApplyProfile`, `ProfileOff` and a
  `ProfileChanged` signal.
- **Window rules.** A Window rules page in uq-settings: rules that match a window by App ID, title,
  state or workspace and make it float, open on a workspace, blur less, and more, with a live
  "Matches now" preview and **Pick a window** (click a window to fill in its App ID). **Why does
  this window…?** lists the rules that apply to a window in order and flags any that `user.lua`
  overrides. Five templates, panel rules (bars, notifications, launchers) and workspace rules that
  join the per-workspace layouts are included. Rules have history, undo and restore points, and a
  profile can turn them on and off. `uqd` gains the `rules` section, `PickWindow`, `PickDone`,
  `ListWindows` and a `PickRequested` signal. uQ never writes `user.lua`; name a rule
  `uq:<id>` there to override it.
- **Startup apps, environment variables and app scaling.** A Startup page (under System) lists
  the apps in the autostart folders, with a status for each (Running, Waiting, Failed with its
  last output, and so on), a start delay, and add-an-app-or-command (run without a shell). uqd now
  starts them once per session, each in its own scope under `app.slice` with its output in the
  journal, and a restarted uqd starts nothing new. Turning off a system entry writes a hidden
  copy marked `X-uQ-Autostart=true`; your own files are never edited. Environment variables set
  here go to Hyprland and `~/.config/environment.d/60-uq.conf`. An Apps and scaling page has five
  switches (Sharp X11 apps, Electron on Wayland, Chromium-based browsers on Wayland, Qt apps prefer
  Wayland, Steam UI scale), a Blurry right now list and per-app fixes (Run on, Size, extra
  variables and options), which also apply to autostart. "Also when started from other
  launchers" writes a desktop-file override marked `X-uQ-Override=true`, and Chromium-based
  browsers get a flags file with a marker line. uQ never writes through a symlink and never edits
  or deletes a file it didn't mark; it replaces its own `60-uq.conf` whatever it holds. All three
  domains have history, undo and restore points, and a profile can hold environment variables,
  the switches, a fix's Run on and Size, and an existing startup app's on/off and delay (never a
  new command, launch options or a launcher file; startup changes apply at next login).
  `uqd` gains `ListAutostart`, `ShellReady` and an `AutostartChanged` signal, and the `env`,
  `compat` and `autostart` sections use `GetSection` / `SetSection`. `uqctl launch <desktop-id>`
  launches an app the way uQ's launcher does.
- **Settings helper.** A small system service, `uq-settings-helper`, lets Settings change a few
  system-wide things after you confirm with an administrator password: what the lid and power
  button do, and the login screen's theme, wallpaper, monitor layout and auto-login. Each change
  writes one fixed file and accepts only a fixed list of values; it never restarts logind (the
  lid and power-button change applies at its next reload). The wallpaper is copied as-is, up to
  20 MiB, and never opened as an image. Turning auto-login on or off asks for the password every
  time. It starts when needed, runs in a tight sandbox with no special privileges beyond root's
  own files, and quits after 30 seconds without use.
- **Settings pages from other apps can do more.** A page's `page.toml` can now list fixed
  commands it may run (`[[command]]`), conditions for it to show (`[requires]`: a program in
  `/usr/bin`, a running service) and the one D-Bus object it talks to (`[dbus]`, on the session
  or system bus). The page gets `ctx.command.run` and `ctx.dbus.call` / `ctx.dbus.get`; a
  command marked `confirm` asks "Are you sure?" with the page's own question first. Commands
  run without a shell, with a clean environment, time limits and output limits. A page's id
  must now match its folder name. Pages installed or removed while Settings is open appear or
  go within a second or two. Writing one: `docs/settings-pages.md` and
  `templates/settings-page/`.
- **`uqctl integrations`.** `uqctl integrations list [--json]` shows every widget, settings
  page, launcher provider and app action uQ found under `/usr/share/uq/`, whether it shows, and
  why not. `uqctl integrations check <dir>` checks an app's `uq/` folder before packaging (the
  layout, every file, the plain-text rule, that each command's program exists).
- **Launcher providers can be started on demand.** A `.provider` file may say
  `Activatable=true`. When Spotlight or the app menu opens, uQ asks the session bus to start each
  such provider that isn't running (at most once every 30 seconds each, never while you type), so
  a provider no longer has to run all the time. Results still come only from running providers,
  so the first keystrokes after a cold start may miss them.
- **`uq-tokens` for web apps.** A small JavaScript module and CSS file (`web/uq-tokens/`) that
  Tauri, Electron and browser apps copy in to follow the uQ theme: colours, rounding, gaps and
  fonts become `--uq-*` CSS properties and update live when the theme changes. Bad values are
  ignored, and without uQ the app's own theme applies. The README has the Tauri and Electron
  recipes and a version check for vendored copies.
- **Sound, Bluetooth and Network in Settings.** Sound and Bluetooth join the Devices pages and
  Network gets its own Connections group. A missing service shows "Not available" with the
  package to install.
  - **Sound:** pick the speakers or headphones to play through and the microphone to record
    from, with volume and mute for each; set each app's volume and which device it plays through
    or records from; choose a sound card's mode; and play a test sound (needs
    `sound-theme-freedesktop`). The page updates by itself when devices or apps come and go.
  - **Bluetooth:** turn Bluetooth on or off, let other devices find this computer, look for new
    devices, pair, connect, disconnect, trust and forget them, and see their battery. When a
    device shows a code, the page shows the same code and waits for you to press Confirm;
    nothing is accepted on its own. The page answers pairing requests only while it is open.
  - **Network:** turn Wi-Fi on or off, see nearby networks, join one (also hidden networks and
    work or school networks that need a user name or certificate), and forget saved ones;
    wired connections; WireGuard VPNs (import a `.conf` file and edit it) and OpenVPN
    connections if NetworkManager's OpenVPN plugin is installed; a hotspot; addresses and DNS
    for IPv4 and IPv6; and marking a connection as metered. Passwords go straight to
    NetworkManager and are saved for you only, unless you tick "Everyone who uses this computer
    can join it too". uQ never writes them down or logs them.
- **System pages in Settings.** Power, Users, Date and time, Region, Default apps and About join
  Startup under System, and a Login screen page appears when uQ is your login screen. They talk
  to the system's own services, so they work even when uQ's settings service isn't running.
  Changes that need an administrator ask for the password; cancelling leaves the setting as it
  was, and a missing service is shown as "Not available" with the package to install.
  - **Power:** power mode, battery charge, time left and health, and what closing the lid (also
    while plugged in) or pressing the power button does. Those three are saved by the settings
    helper and take effect after a restart; without the helper they are hidden with a note.
  - **Users:** change a person's name, picture, password or account type, add people and remove
    them (with or without their files). Removing needs the user name typed; you can't remove
    yourself or the last administrator, or make the last administrator a standard user.
    Password boxes are emptied after every try, and passwords are hashed before they leave the
    app.
  - **Login screen:** the login screen's theme (or "same as mine", copied when saved),
    wallpaper (yours, a picture up to 20 MiB, or none), your display layout, hiding the user
    list, reduce motion, and auto-login, with a warning that anyone at the computer gets your
    session and that it's only for fully encrypted disks. The Users page links here. Without
    the settings helper it is view-only.
  - **Date and time:** time zone, setting the time from the network or by hand, and the bar's
    24-hour clock.
  - **Region:** system language, formats (dates, numbers, money, measurements, paper) and the
    text console's keyboard layout.
  - **Default apps:** web browser, email, files, text editor, pictures, videos, music, PDF
    documents and the terminal. Only the choices you make change your `mimeapps.list`; every
    other line in it stays.
  - **About:** the computer's name (editable), system, kernel, processor, graphics, memory, and
    the uQ, Hyprland and Quickshell versions.
- **Widgets from other apps.** An app can add a small widget to the bar (an icon in the Status
  island; up to four, the rest under a "…" button) or a tile to a new **Apps** group at the bottom
  of quick settings, by installing a folder to `/usr/share/uq/shell/widgets/`. Widgets appear
  and go a second or two after their package is installed or removed, without logging out, and
  only while what they need (a program, a running service) is there. A widget that fails to load
  or breaks is hidden on its own and tried again a minute later; it never takes the bar down. A
  widget can only call the D-Bus methods and run the commands its `widget.toml` lists.
- **App actions.** Right-clicking an app in Spotlight or the app menu lists actions other apps
  added for it, such as "Uninstall…" or "Check for update". The action runs as its file says,
  in your terminal when it asks for one; the clicked app's id is the only thing filled in.
- **Writing integrations.** `docs/integrating.md` covers all four ways an app can plug into uQ
  (theme, settings page, widget, launcher provider and app actions), what uQ checks, and a
  checklist for each. New templates: `templates/widget/` and `templates/provider/` (a small Rust
  launcher provider that quits after a minute without use).

### Changed

- `base.lua`'s start and shutdown hooks do nothing when `UQ_DEV_SESSION` is set, so a nested
  dev session can no longer restart, repoint or stop the installed uqd and shell.
- **Animations moved to `generated.lua`.** The animation lines are no longer in `base.lua`.
  After an upgrade Hyprland shows its own default animations until `uqd` re-renders
  `generated.lua` (restart `uqd` or change any setting). `hl.animation` calls in `user.lua`
  still win.

### Fixed

- **Restore points saved in the same second list newest first.** They used to sort by a
  random suffix, so "the newest point" could be an older one.
- **The lock screen no longer waits for ever on a password check.** If PAM has not answered
  after 60 seconds, the check is stopped and the lock screen says "That took too long. Try
  again." Esc stops a check that is still waiting.
- **A slow session bus or uqd no longer holds up the shell's start.** The bridge gives up on
  connecting, subscribing and asking for uqd after 2 seconds and tries again later, and sends
  `Hello` after at most 2 seconds of waiting for Welcome's status (the shell asks again).
- **`uqctl history | head` no longer panics.** uqctl stops quietly when the program reading its
  output closes the pipe.
- **Reduce motion does something.** It is now your own setting (Settings → Look and layouts →
  Reduce motion, `ui.reduce_motion`): the idle dim and wallpaper changes happen at once, and
  window and panel animations are off. The login screen's own Reduce motion stops its user list
  from coasting when flicked; it already had no other animations.
- **"Use my display layout at login" is used.** The login screen now arranges its screens from
  the copied layout (`/etc/uq/greeter-monitors.toml`, checked like your own; a bad file falls back
  to the automatic layout). Settings → Login screen has **Use automatic layout** to go back
  (new helper call `ClearGreeterMonitors`).
- **Changing your own password asks for your current one, not an administrator's.** Settings →
  Users now changes it through `passwd`, which checks the current password and the password
  rules and says plainly why a password was refused. Other people's passwords still go through
  the accounts service.
- **The Bluetooth page no longer crashes when an adapter goes away while it reads.**
- **The shell says when something you asked for didn't happen.** The app menu and Spotlight
  stay open and say why when an app can't be opened (they close once it has been), Spotlight
  says when search isn't working, and quick settings says why a theme, schedule or layout switch
  failed. Each failure is also logged.
- **The Power page updates as the battery and power mode change.** It follows UPower and
  power-profiles-daemon instead of reading everything again every 30 seconds, so the charge and
  a mode changed elsewhere show at once. Only when the system bus can't be followed does it
  fall back to reading again every minute.
- **Removing the auto-login user turns auto-login off.** The login screen no longer goes on
  trying to log in an account that's gone; if turning it off is refused, the Users page says so.
  `uq-settings-helper` also refuses auto-login for a locked or expired account.
- **Safer file writes.** Every all-or-nothing write in uQ now uses a temp file no other write
  shares (two writes at once can no longer trip over each other) and syncs the folder after the
  rename, so a crash right after a save keeps it. A file that is a symlink is still replaced by
  a regular file, as before; this is now documented.
- **An integration command that starts something in the background no longer times out.** The
  runner used to wait for its output to close, which a background process it started keeps
  open; it now ends the run when the command exits, keeping the output that arrives within
  200 ms.
- **docs/settings-pages.md says what the command path check covers.** The `/usr/bin` and
  `/usr/lib` check is on the path as written; a symlink there that points elsewhere is accepted.

## [0.2.1] - 2026-11-10

### Fixed

- **Displays: the 15 s to keep a change starts when it shows.** uqd counted the window from
  when the request arrived, before the config check (up to 10 s) and the apply, so on a slow or
  busy machine a new layout could show for a second or two before reverting.
- **`uqctl setup` on a fresh install.** An unedited copy of Hyprland's stock `hyprland.lua`
  (written by Hyprland on first start, by hyprland-welcome, or by bindle's installer) is no
  longer treated as the user's own config. It is moved to `hyprland.lua.stock` and replaced
  with uQ's stub, so a fresh install starts uQ on the next login instead of exiting 3.

### Changed

- **scdr alignment.** `uqd`, `uq-shell` and `uq-lock` run in `session.slice` instead of the
  default `app.slice`, so priority daemons such as scdr treat them as the desktop rather than
  apps (scdr would otherwise demote the bar and lock screen under CPU load). When scdr's session
  agent is enabled, Hyprland's start hook (re)starts it with the session environment, so scdr's
  focus roles work on uQ; it stops with the session. scdr is a new optional dependency.

## [0.2.0] - 2026-11-09

Phase 2: the uQ shell, a Quickshell desktop shell that runs as `uq-shell.service`.

### Added

- **Unattended setup.** `uqctl setup` reports its outcome in the exit code (0 uQ config in place,
  1 error, 2 refused as root, 3 your own `hyprland.lua` kept) and with `--json`, so installers
  such as bindle can run it for the user.
- **Bar and islands.** A floating, themed bar on every monitor with five islands:
  - System: workspaces with their layout icon, and a dock of pinned and running apps
    (`uqctl pin add|rm|list`).
  - Work: the focused window's title, with minimise, maximise, close and a window menu.
  - Time and weather: clock, month calendar and the current weather for a city you pick
    (`uqctl weather set`).
  - Status: tray, media, network and VPN (with the exit country, if `uqctl privacy public-ip on`),
    volume and battery.
  - Notifications (see below).
- Window titles, network names and every other outside string are shown as plain text only.
  The bar follows theme changes live and survives uqd restarts and monitor hot-plug.
- **Launchers.**
  - `SUPER+Space` opens Spotlight: apps ranked by match and launch history, a calculator
    (`=2+2`), a command runner (`>cmd`) and search providers that other apps can add over D-Bus.
  - Tapping `SUPER` opens the app menu: categories, favourites and a power row.
  - Apps launched from the shell run in their own systemd scopes, so they survive a shell
    restart. `uqctl launches clear` forgets the launch history.
- **Quick settings and OSD.**
  - `SUPER+A` (or the Status island) opens quick settings: volume and output device, mic,
    brightness, power profile, battery, Do Not Disturb, Stay awake, Wi-Fi, wired, Bluetooth,
    theme, dark/light, the theme schedule and the current workspace's layout.
  - Volume, mic-mute and brightness keys work, including over the lock screen, and show an OSD:
    noti-fi's when it is running, otherwise uQ's own on the focused monitor.
- **Notifications.**
  - The Notifications island shows the latest app, the count and Do Not Disturb. Click it or
    press `SUPER+N` for the notification centre; right-click toggles Do Not Disturb.
  - `uqctl notif backend auto|notifi|builtin|swaync|mako|dunst` picks who shows them. `auto`
    uses noti-fi when it answers, otherwise uQ's built-in server with its own popups and centre.
  - uQ never starts, stops or masks another notification daemon; if one already owns the name,
    the island says so.
- **Lock, sleep, idle, power and polkit.**
  - `SUPER+L`, `loginctl lock-session`, idle and sleep lock the session with `uq-lock`, a
    separate Quickshell instance that unlocks with your password or fingerprint (PAM stacks
    `/etc/pam.d/uq-lock` and `uq-lock-fingerprint`, kept on upgrade). If the lock or the shell is
    killed, the session stays locked. `SUPER+CTRL+L` is the recovery bind.
  - The machine never sleeps before the lock is secure.
  - Idle dims, locks, turns the screens off and, on battery, suspends; each stage is set with
    `uqctl idle set`. Playing media holds off dimming and screens off.
  - `SUPER+Escape` opens the power menu (lock, log out, suspend, restart, shut down); restart and
    shut down wait 30 s and can be cancelled.
  - uQ is a polkit authentication agent: admin prompts from apps open a themed dialog.
- `uqctl mouse` sets pointer speed, acceleration, natural scroll, left-handed mode and scroll
  factor.

### Changed

- The packages build from the tagged GitHub Release tarball; `scripts/build-local-pkg.sh` builds
  one from a checkout.

## [0.1.0] - 2026-11-08

Phase 1: the foundation. Not published as a release.

### Added

- `uqd`, a session daemon that owns the theme, the dark/light schedule and per-workspace
  layouts, writes uQ's generated Hyprland config and rendered theme files, and serves
  `org.uq.Desktop1` on the session bus.
- `uqctl`, its command-line client: `theme list|set`, `layout set`, `schedule fixed|sun|off`
  and `setup` (writes `~/.config/hypr/hyprland.lua`; `--apps` also themes GTK, qt6ct, kitty,
  foot and alacritty, never overwriting your files).
- Seven themes, each in dark and light: Gruvbox, Dracula, Matcha, Forest, Graphite, Rosewood and
  Velvet. Every text and background pair meets WCAG AA contrast.
- A base Hyprland Lua config with per-workspace layouts (`SUPER+ALT+D` dwindle, `SUPER+ALT+M`
  master, `SUPER+ALT+S` scrolling) kept across reloads and reboots, and your own settings in
  `~/.config/hypr/uq/user.lua`.
- Arch packages `uq` and `uq-hyprland-pin`, which holds Hyprland to 0.56.2–0.57.x.
