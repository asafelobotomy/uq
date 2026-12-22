-- uQ base Hyprland configuration (installed to /usr/share/uq/hypr/base.lua; read-only).
--
-- Load order, from ~/.config/hypr/hyprland.lua:
--   1. this file            uQ defaults
--   2. uq/generated.lua     written by uqd: theme colours, gaps, per-workspace layouts
--   3. uq/user.lua          yours; read last, never rewritten by uQ
--
-- Adapted from Hyprland's example config (BSD-3-Clause, Copyright (c) 2022-2026, vaxerski).

-- The terminal chosen in Settings › Default apps, started as the launcher starts apps
-- (keybinds/defaults.rs TERMINAL); should uqctl fail, the first installed of uQ's fallback
-- terminals (terminals.rs FALLBACKS), in a scope of its own in app.slice.
local terminal = "uqctl launch --terminal 2>/dev/null || systemd-run --user --scope --quiet --collect --slice=app.slice --unit=app-uq-terminal-$$ -- sh -c 'for t in kyko kitty foot alacritty ghostty konsole xterm; do command -v $t >/dev/null && exec $t; done'"
local mainMod  = "SUPER"

------------------
---- MONITORS ----
------------------

-- Per-output hl.monitor lines come from generated.lua (Displays). This catch-all is the
-- fallback for any output with no stored entry, and what a reload falls back to on revert.
hl.monitor({
    output   = "",
    mode     = "preferred",
    position = "auto",
    scale    = "auto",
})

-------------------
---- AUTOSTART ----
-------------------

-- uqd and the shell run as systemd user units, which do not inherit this session's environment:
-- export what they need to reach Hyprland and the display, then (re)start them so they always
-- talk to this session. Both are stopped again when Hyprland exits, so neither outlives the
-- session and re-themes another desktop. The steps are separated by `;`, not `&&`: uqd failing
-- to start degrades the widgets but must never keep the bar from starting.
-- scdr's session agent (optional) follows Hyprland focus for scdr's scheduling roles. It is tied
-- to graphical-session.target, which a plain Hyprland session never reaches, so it is (re)started
-- here as well, once the environment is in place, if the user enabled it; and stopped with uQ.
-- `uq-dev session` (a nested dev desktop, docs/developing.md) sets UQ_DEV_SESSION and runs a
-- checkout's own uqd and shell: there both hooks do nothing, or they would repoint the installed
-- uqd and shell at the nested session and stop them, bar and all, when it closes.
local function have_file(path)
    local f = io.open(path, "r")
    if f then f:close() end
    return f ~= nil
end
-- KDE apps (Dolphin's "Open with › Other application…", the "Choose application" window) list
-- programs from the XDG menu file `${XDG_MENU_PREFIX}applications.menu`. Only Plasma's own
-- session sets that prefix, so on any other desktop the file isn't found and the list is empty
-- (KDE bugs 486184 and 486209). Name the menu that is installed: Plasma's comes with
-- plasma-integration, Arch's with archlinux-xdg-menu. A prefix or menu the user set up is kept.
local menu_prefix = os.getenv("XDG_MENU_PREFIX") or ""
if menu_prefix == "" and not have_file("/etc/xdg/menus/applications.menu")
    and not have_file((os.getenv("XDG_CONFIG_HOME") or ((os.getenv("HOME") or "") .. "/.config")) .. "/menus/applications.menu") then
    for _, prefix in ipairs({ "plasma-", "arch-" }) do
        if have_file("/etc/xdg/menus/" .. prefix .. "applications.menu") then
            menu_prefix = prefix
            hl.env("XDG_MENU_PREFIX", prefix)
            break
        end
    end
end
local session_env = "WAYLAND_DISPLAY XDG_CURRENT_DESKTOP HYPRLAND_INSTANCE_SIGNATURE QT_QPA_PLATFORMTHEME DISPLAY XCURSOR_SIZE HYPRCURSOR_SIZE XCURSOR_THEME XDG_SESSION_TYPE XDG_SESSION_ID GTK_USE_PORTAL"
if menu_prefix ~= "" then
    session_env = session_env .. " XDG_MENU_PREFIX"
end
hl.on("hyprland.start", function()
    -- KDE's app cache (ksycoca) is rebuilt once the menu is named, so a cache from a session
    -- without it doesn't keep the list empty.
    hl.exec_cmd("command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 --noincremental >/dev/null 2>&1")
    hl.exec_cmd("test -n \"$UQ_DEV_SESSION\" || { dbus-update-activation-environment --systemd " .. session_env .. "; systemctl --user restart uqd.service; systemctl --user restart uq-shell.service; systemctl --user start uq-lock-guard.service; systemctl --user -q is-enabled scdr-session.service && systemctl --user restart scdr-session.service; }")
end)
-- The shell and uqlip are stopped here and waited for (os.execute blocks; exec_cmd doesn't):
-- Hyprland closes its Wayland socket right after this hook, and a shell that loses its compositor
-- first exits with an error (a failed unit in the journal at every logout and shutdown). The
-- timeout keeps a hung stop from holding up the logout.
hl.on("hyprland.shutdown", function()
    if (os.getenv("UQ_DEV_SESSION") or "") == "" then
        -- Tells uqd the session is ending: it notes the open apps (restore last session) while
        -- the windows are still there, and runs the logout commands when it is stopped below.
        os.execute("timeout 2 systemctl --user kill -s USR1 uqd.service")
        os.execute("timeout 5 systemctl --user stop uq-shell.service uqlip.service")
    end
    hl.exec_cmd("test -n \"$UQ_DEV_SESSION\" || { systemctl --user stop uqd.service; systemctl --user stop scdr-session.service; }")
end)

-----------------------------
---- ENVIRONMENT VARIABLES ----
-----------------------------

hl.env("XCURSOR_SIZE", "24")
hl.env("HYPRCURSOR_SIZE", "24")
-- Qt apps get uQ's colours, icons, fonts and widget style from ~/.config/kdeglobals through
-- plasma-integration's `kde` platform theme (Dolphin and every other KDE app need it), which
-- also themes plain Qt apps. Without it, plain Qt apps fall back to qt6ct (`uqctl setup`).
local kde_theme = have_file("/usr/lib/qt6/plugins/platformthemes/KDEPlasmaPlatformTheme6.so")
hl.env("QT_QPA_PLATFORMTHEME", kde_theme and "kde" or "qt6ct")
-- With uqportal (uQ's file picker and Open with dialog) installed, GTK apps outside Flatpak
-- (Firefox, Thunderbird, GIMP) ask the portal for their file dialogs too, so they get uQ's.
if have_file("/usr/bin/uqportal") then hl.env("GTK_USE_PORTAL", "1") end

-----------------------
---- LOOK AND FEEL ----
-----------------------

-- Colours, gaps, border size and rounding come from the theme, in generated.lua.
hl.config({
    general = {
        resize_on_border = false,
        allow_tearing    = false,
        layout           = "dwindle",
    },
    decoration = {
        rounding_power   = 2,
        active_opacity   = 1.0,
        inactive_opacity = 1.0,
        -- Dimming windows without focus is off; this is how dark it is when turned on
        -- (Settings › Look and layouts › Effects). Hyprland's own 0.5 is very dark.
        dim_inactive     = false,
        dim_strength     = 0.2,
        shadow = {
            enabled      = true,
            range        = 4,
            render_power = 3,
            color        = 0xee1a1a1a,
        },
        blur = {
            enabled  = true,
            size     = 3,
            passes   = 1,
            vibrancy = 0.1696,
        },
    },
    animations = {
        enabled = true,
    },
    -- A Super+click on a window only becomes a move once the pointer has travelled this far (px).
    -- At 0 (Hyprland's default) the click lifts a tiled window out of its layout at once, and the
    -- others reflow for what is only a click.
    binds = {
        drag_threshold = 8,
    },
    dwindle = {
        preserve_split = true,
    },
    scrolling = {
        fullscreen_on_one_column = true,
    },
    misc = {
        force_default_wallpaper = 0,
        disable_hyprland_logo   = true,
        -- An app that asks to be activated (a notification's View/Activate action, a tray
        -- click, xdg-activation) gets focus and its workspace instead of only an urgent mark.
        focus_on_activate = true,
        -- Session lock (slice 5): survive a lock client crash, keep the lock opaque, and wake
        -- the screen on input.
        allow_session_lock_restore = true,
        session_lock_xray          = false,
        key_press_enables_dpms     = true,
        mouse_move_enables_dpms    = true,
        -- uq-session sets XDG_CURRENT_DESKTOP=uQ:Hyprland, which Hyprland would warn about.
        disable_xdg_env_checks     = true,
    },
})

-----------------
---- LAYOUTS ----
-----------------

-- Hyprland's own layouts are dwindle, master, scrolling and monocle. uQ adds two, written here
-- with Hyprland's layout API and offered beside the others (Settings › Look and layouts) as
-- "lua:grid" and "lua:columns".
local opposite = { left = "right", right = "left", top = "bottom", bottom = "top" }
-- `area` cut into `n` equal parts, from `side` on.
local function equal_parts(ctx, area, n, side)
    local parts = {}
    for i = 1, n do
        local left = n - i + 1
        if left == 1 then
            parts[i] = area
        else
            parts[i] = ctx:split(area, side, 1 / left)
            area = ctx:split(area, opposite[side], 1 - 1 / left)
        end
    end
    return parts
end
-- Grid: windows in equal rows and columns, as near square as their number allows. The last row
-- is shared by the windows it has, so no cell is left empty.
hl.layout.register("grid", {
    recalculate = function(ctx)
        local n = #ctx.targets
        if n == 0 then
            return
        end
        local cols = math.ceil(math.sqrt(n))
        local rows = math.ceil(n / cols)
        local row_areas = equal_parts(ctx, ctx.area, rows, "top")
        local i = 1
        for r = 1, rows do
            local in_row = r < rows and cols or n - cols * (rows - 1)
            local cells = equal_parts(ctx, row_areas[r], in_row, "left")
            for c = 1, in_row do
                ctx.targets[i]:place(cells[c])
                i = i + 1
            end
        end
    end,
})
-- Columns: every window a column of the screen's height, all the same width.
hl.layout.register("columns", {
    recalculate = function(ctx)
        local n = #ctx.targets
        for i, target in ipairs(ctx.targets) do
            target:place(ctx:column(i, n))
        end
    end,
})

-- The window shortcuts that depend on the layout (Super+arrows to focus, with Shift to move, with
-- Ctrl to resize). Each layout has its own words for these, and one layout's mean nothing to
-- another, so the shortcuts call these and they ask the focused workspace's layout.
uq = uq or {}
-- No window has the keyboard although the workspace has windows: hand it to the one used last.
-- Hyprland leaves it with nobody when a window that fills the screen alone (a single column in
-- the scrolling layout counts as fullscreen) is floated, or is closed from its own "are you
-- sure?" dialog; with click to focus nothing else would pick a window until the next click.
function uq.refocus()
    pcall(function()
        if hl.get_active_window() then return end
        local ws = hl.get_active_workspace()
        local best
        for _, o in ipairs(hl.get_windows()) do
            local v = o.workspace
            if (type(v) == "number" and v or v.id) == ws.id then
                local n = tonumber(o.focus_history_id) or 1e9
                if not best or n < best.n then best = { n = n, address = o.address } end
            end
        end
        if best then hl.dispatch(hl.dsp.focus({ window = "address:" .. best.address })) end
    end)
end
-- A moment later, not at once: moving through monocle's windows passes through "nobody" too.
hl.on("window.active", function(win)
    if not (win and win.address) then
        pcall(hl.timer, uq.refocus, { timeout = 80, type = "oneshot" })
    end
end)
-- A dialog that an app you are not using opens by itself does not take the keyboard: what you
-- are typing stays where it is, and the dialog waits for a click. That is a floating window
-- from a program that already has a window, opened while another program's window has the
-- keyboard. A newly started app, and a dialog of the app in use, get the keyboard as before.
local before_open
hl.on("window.open_early", function()
    local ok, w = pcall(hl.get_active_window)
    before_open = ok and w and w.address and { address = w.address, pid = w.pid } or nil
end)
hl.on("window.open", function(win)
    pcall(function()
        local prev = before_open
        before_open = nil
        if not (win and win.address and win.floating and prev) then return end
        if prev.address == win.address or prev.pid == win.pid then return end
        local sibling = false
        for _, o in ipairs(hl.get_windows()) do
            if o.address ~= win.address and o.pid == win.pid then sibling = true end
        end
        if not sibling then return end
        local theirs, mine = win.address, prev.address
        hl.timer(function()
            pcall(function()
                local a = hl.get_active_window()
                if a and a.address == theirs then
                    hl.dispatch(hl.dsp.focus({ window = "address:" .. mine }))
                end
            end)
        end, { timeout = 40, type = "oneshot" })
    end)
end)

local function tiled_layout()
    local ok, ws = pcall(hl.get_active_workspace)
    return ok and ws and ws.tiled_layout or ""
end
-- A tiled window has the keyboard (a floating one is moved and resized as itself).
local function tiled_window()
    local ok, w = pcall(hl.get_active_window)
    return ok and w ~= nil and not w.floating
end
local short = { left = "l", right = "r", up = "u", down = "d" }
-- Focus the window on that side. Monocle shows one window, so left and up go to the one before
-- and right and down to the next.
function uq.focus(dir)
    if tiled_layout() == "monocle" and tiled_window() then
        hl.dispatch(hl.dsp.layout((dir == "left" or dir == "up") and "cycleprev" or "cyclenext"))
    elseif tiled_layout() == "scrolling" and (dir == "left" or dir == "right") and tiled_window()
            and (tonumber(hl.get_active_window().fullscreen) or 0) == 1 then
        -- A Full (maximized) column: Hyprland finds nothing beside it in a direction (the other
        -- columns are off the screen it covers), so the layout steps to the next column itself.
        hl.dispatch(hl.dsp.layout("focus " .. short[dir]))
    else
        hl.dispatch(hl.dsp.focus({ direction = dir }))
    end
end
-- Move the window that way: its column in the scrolling layout, else a swap with its neighbour.
function uq.move(dir)
    if not tiled_window() then
        local step = 40
        local dx = dir == "left" and -step or dir == "right" and step or 0
        local dy = dir == "up" and -step or dir == "down" and step or 0
        hl.dispatch(hl.dsp.window.move({ x = dx, y = dy, relative = true }))
    elseif tiled_layout() == "scrolling" and (dir == "left" or dir == "right") then
        hl.dispatch(hl.dsp.layout("swapcol " .. short[dir]))
    else
        hl.dispatch(hl.dsp.window.swap({ direction = dir }))
    end
end
-- Whether the focused tiled window sits against the right-hand side with a window to its left:
-- then its left edge is the one that moves, and "wider" has to push it the other way.
local function grows_leftwards()
    local ok, res = pcall(function()
        local w = hl.get_active_window()
        local function ws_of(x) local v = x.workspace; return type(v) == "number" and v or v.id end
        local mine, left, right = ws_of(w), w.at.x, w.at.x + w.size.x
        local before, after = false, false
        for _, o in ipairs(hl.get_windows()) do
            if o.address ~= w.address and not o.floating and ws_of(o) == mine then
                if o.at.x >= right - 1 then after = true end
                if o.at.x + o.size.x <= left + 1 then before = true end
            end
        end
        return before and not after
    end)
    return ok and res == true
end
-- Make the window wider (step > 0) or narrower: its column in the scrolling layout, the master
-- area in master, the window's split in dwindle. Grid, columns and monocle size windows
-- themselves, so there is nothing to change there.
function uq.resize(step)
    local layout = tiled_layout()
    if not tiled_window() then
        hl.dispatch(hl.dsp.window.resize({ x = step * 400, y = 0, relative = true }))
    elseif layout == "scrolling" then
        hl.dispatch(hl.dsp.layout(string.format("colresize %+.2f", step)))
    elseif layout == "master" or layout == "dwindle" then
        if grows_leftwards() then step = -step end
        if layout == "master" then
            hl.dispatch(hl.dsp.layout(string.format("mfact %+.2f", step / 2)))
        else
            hl.dispatch(hl.dsp.window.resize({ x = step * 600, y = 0, relative = true }))
        end
    end
end
-- Float the window, or tile it again. A window that floats at nearly the size of the screen
-- looks as if nothing happened, so it is brought down to a size that shows it floats, and it
-- always ends up in the middle of the screen (never partly off it).
function uq.float()
    hl.dispatch(hl.dsp.window.float({ action = "toggle" }))
    uq.refocus()
    pcall(function()
        local w = hl.get_active_window()
        if not (w and w.floating) then return end
        local m = hl.get_active_monitor()
        local mw, mh = m.width / (m.scale or 1), m.height / (m.scale or 1)
        if w.size.x > mw * 0.8 or w.size.y > mh * 0.8 then
            hl.dispatch(hl.dsp.window.resize({ x = math.floor(mw * 0.6), y = math.floor(mh * 0.6) }))
        end
    end)
    local ok, w = pcall(hl.get_active_window)
    if ok and w and w.floating then hl.dispatch(hl.dsp.window.center()) end
end

-- Zoom the screen in (step > 0) or out around the pointer, between 1 (no zoom) and 8 times; a
-- step of 0 puts it back to no zoom.
function uq.zoom(step)
    local now = 1
    pcall(function() now = tonumber(hl.get_config("cursor.zoom_factor")) or 1 end)
    local to = step == 0 and 1 or math.max(1, math.min(8, now + step))
    hl.config({ cursor = { zoom_factor = to } })
end

-- Animation curves and leaves are rendered into generated.lua (look.animation_speed scales them).

-- The shell's popups, menus, OSD and notifications come and go in QML (shell/core/UqCard.qml,
-- the same speeds as the app menu and quick settings, which stay mapped), and so does kyko's
-- drop-down (it slides and dims at uQ's motion speeds itself). Hyprland's own layer
-- fade would run on top of that at another speed, so it is off for them. The bar, wallpaper and
-- the rest keep Hyprland's animation.
hl.layer_rule({
    name    = "uq-base:shell-popups",
    enabled = true,
    match   = { namespace = "^(uq-bar-popup|uq-desktop-menu|uq-clip|uq-osd|uq-notif|uq-notif-centre|uq-polkit|uq-areapick|kyko)$" },
    no_anim = true,
})
-- uqportal's file picker and Open with dialog float in the middle of the screen, like the app
-- dialogs they stand in for (an app's Wayland window handle doesn't always reach the portal).
hl.window_rule({
    name    = "uq-base:uqportal-dialogs",
    enabled = true,
    match   = { class = "^(io\\.github\\.asafelobotomy\\.uqportal)$" },
    float   = true,
    center  = true,
})

-- Password prompts and the clipboard history stay out of screen sharing, recordings and
-- screenshots: a call or a stream shows a black box where they are. uQ's own prompt (polkit) and
-- clipboard popup are layers; the keyring's unlock prompt and GnuPG's pinentry are windows.
hl.layer_rule({
    name            = "uq-base:private-layers",
    enabled         = true,
    match           = { namespace = "^(uq-polkit|uq-clip)$" },
    no_screen_share = true,
})
hl.window_rule({
    name            = "uq-base:private-prompts",
    enabled         = true,
    match           = { class = "^(gcr-prompter|org\\.gnome\\.Gcr\\.Prompter|pinentry.*|org\\.gnupg\\.pinentry.*|org\\.kde\\.polkit-kde-authentication-agent-1|hyprpolkitagent|org\\.kde\\.kwalletd6?|org\\.kde\\.ksecretd)$" },
    no_screen_share = true,
})

---------------
---- INPUT ----
---------------

-- Keyboard layouts, repeat, touchpad options, mouse settings and hl.device overrides come
-- from generated.lua, which loads after this and wins; these are the fallbacks.
hl.config({
    input = {
        kb_layout    = "us",
        -- Num Lock is on when the session starts; to turn that off, set it false in user.lua.
        numlock_by_default = true,
        -- Click to focus: a window takes the keyboard only when clicked (hover still scrolls the
        -- window under the cursor). 1 is focus-follows-mouse; set it in user.lua to have that.
        follow_mouse = 2,
        -- The same for a dialog or any floating window: the pointer leaving it for the window
        -- behind (or coming back) must not move the keyboard. Hyprland's default does.
        float_switch_override_focus = 0,
        -- A closed window hands the keyboard to the window used before it, not to whichever
        -- one the layout or the pointer picks.
        focus_on_close = 2,
        sensitivity  = 0,
        touchpad = {
            natural_scroll = false,
        },
    },
})

-- numlock-devices:begin (scripts/numlock-live.sh runs this block on a real Hyprland)
-- Hyprland keeps a Num Lock state per keyboard and tells apps the OR of all of them whenever focus
-- moves. numlock_by_default turns Num Lock on for *every* keyboard, including button-only "keyboards"
-- nobody can press Num Lock on (the power and sleep buttons, the display's brightness keys, laptop
-- hotkey devices) and emobie's typing device. Those would then hold Num Lock on for good: after you
-- turn it off, the next window you focus (or the lock screen) gets it back on. So they start with it
-- off; your real keyboards still start with it on. Duplicates get a -1, -2 suffix in Hyprland.
-- A second real keyboard you never type on (a laptop's own while you use an external one) does the
-- same; set numlock_by_default = false for it in user.lua (its name is in `hyprctl devices`).
for _, base in ipairs({
    "power-button", "sleep-button", "video-bus", "intel-hid-events", "intel-hid-5-button-array",
    "asus-wmi-hotkeys", "thinkpad-extra-buttons", "dell-wmi-hotkeys", "hp-wmi-hotkeys",
    "ideapad-extra-buttons", "huawei-wmi-hotkeys", "acer-wmi-hotkeys", "msi-wmi-hotkeys",
    "framework-laptop-hotkeys", "emobie-inject",
}) do
    for _, suffix in ipairs({ "", "-1", "-2", "-3" }) do
        hl.device({ name = base .. suffix, numlock_by_default = false })
    end
end
-- numlock-devices:end

-- Touchpad gestures come from generated.lua (Input page), so a second copy here can't
-- shadow them.

---------------------
---- KEYBINDINGS ----
---------------------

-- Fallback shortcuts. uqd renders the real set into generated.lua, which starts with
-- hl.unbind("all") and replaces all of these. They are here so a missing or old
-- generated.lua still leaves a working desktop. Keep them equal to
-- crates/uq-core/src/keybinds/defaults.rs (test base_lua_binds_equal_the_default_table).
hl.bind(mainMod .. " + Return", hl.dsp.exec_cmd(terminal))
-- kyko's drop-down terminal (Settings › kyko picks where it comes from). The description is how kyko
-- sees uQ already binds F12 and skips its own (both would fire: open, then close at once).
hl.bind("F12",                  hl.dsp.exec_cmd("kyko toggle"), { description = "uq:uq.terminal.dropdown" })
hl.bind(mainMod .. " + Q",      hl.dsp.window.close())
hl.bind(mainMod .. " + V",      function() uq.float() end)
hl.bind(mainMod .. " + SHIFT + M", hl.dsp.exec_cmd("command -v hyprshutdown >/dev/null 2>&1 && hyprshutdown || hyprctl dispatch 'hl.dsp.exit()'"))

-- Launchers, quick settings, the notification centre, the lock and the power menu: Quickshell GlobalShortcuts (appid "uq"). Never locked, so they
-- don't work over the lock screen. The app menu bind fires when a tap of left SUPER is released; Hyprland shadows it
-- once another key or button has been pressed and released while SUPER is held.
hl.bind(mainMod .. " + Space",   hl.dsp.global("uq:lookseedo"))
-- SUPER+.: look=see>do_ opened at ":", the emoji search (an emoji provider such as emobie answers it).
hl.bind(mainMod .. " + period",  hl.dsp.global("uq:emoji"))
-- The Calculator key: look=see>do_ opened at "=", its calculator.
hl.bind("XF86Calculator",        hl.dsp.global("uq:calc"))
-- SUPER+SHIFT+V: the clipboard history (uqlip).
hl.bind(mainMod .. " + SHIFT + V", hl.dsp.global("uq:clip"))
hl.bind(mainMod .. " + SUPER_L", hl.dsp.global("uq:appmenu"), { release = true })
hl.bind(mainMod .. " + A",       hl.dsp.global("uq:quick-settings"))
hl.bind(mainMod .. " + N",       hl.dsp.global("uq:notif-centre"))
-- SUPER+L: Session.lock() in the shell, which starts uq-lock.service (ignored when already locked).
hl.bind(mainMod .. " + L",       hl.dsp.global("uq:lock"))
-- SUPER+Escape: the power menu (restart and shut down count down 30 s before they run).
hl.bind(mainMod .. " + Escape",  hl.dsp.global("uq:power-menu"))
-- SUPER+ALT+B: edit the bar (move, resize, add and remove islands; Esc finishes).
hl.bind(mainMod .. " + ALT + B", hl.dsp.global("uq:edit-bar"))
-- SUPER+CTRL+O: the on-screen keyboard. SUPER+B: walk the bar with the arrow keys (Esc leaves).
hl.bind(mainMod .. " + CTRL + O", hl.dsp.global("uq:osk"))
hl.bind(mainMod .. " + B",       hl.dsp.global("uq:bar-focus"))
-- SUPER+`: uqRadial, the ring of shortcuts (a controller's left-stick click opens it too).
hl.bind(mainMod .. " + grave",   hl.dsp.global("uq:radial"))
-- Screenshots (uq-screenshot): Print does what Settings > Input > Print key says (an area by
-- default, picked in the shell); Ctrl+Print the screen; Super+Print the focused window. Each is
-- saved to ~/Pictures/Screenshots, copied, and shown in the shell's floating preview.
-- Shift+Print records the screen (uq-record): pick an area, a window or the screen; Shift+Print
-- again, or the stop button in the bar, ends it.
hl.bind("Print",                  hl.dsp.exec_cmd("uq-screenshot print"))
hl.bind("CTRL + Print",           hl.dsp.exec_cmd("uq-screenshot screen"))
hl.bind(mainMod .. " + Print",    hl.dsp.exec_cmd("uq-screenshot window"))
hl.bind(mainMod .. " + SHIFT + T", hl.dsp.exec_cmd("uqctl read pick"))
hl.bind("SHIFT + Print",          hl.dsp.exec_cmd("uq-record"))

-- Per-workspace layout (persisted by uqd)
hl.bind(mainMod .. " + ALT + D", hl.dsp.exec_cmd("uqctl layout set current dwindle"))
hl.bind(mainMod .. " + ALT + M", hl.dsp.exec_cmd("uqctl layout set current master"))
hl.bind(mainMod .. " + ALT + S", hl.dsp.exec_cmd("uqctl layout set current scrolling"))
hl.bind(mainMod .. " + ALT + O", hl.dsp.exec_cmd("uqctl layout set current monocle"))
hl.bind(mainMod .. " + ALT + G", hl.dsp.exec_cmd("uqctl layout set current grid"))
hl.bind(mainMod .. " + ALT + C", hl.dsp.exec_cmd("uqctl layout set current columns"))

-- Focus (uq.focus, above: in monocle the arrows go through the windows)
hl.bind(mainMod .. " + left",  function() uq.focus("left") end)
hl.bind(mainMod .. " + right", function() uq.focus("right") end)
hl.bind(mainMod .. " + up",    function() uq.focus("up") end)
hl.bind(mainMod .. " + down",  function() uq.focus("down") end)

-- Workspaces 1-10 (key 0 is workspace 10)
for i = 1, 10 do
    local key = i % 10
    hl.bind(mainMod .. " + " .. key,         hl.dsp.focus({ workspace = i }))
    hl.bind(mainMod .. " + SHIFT + " .. key, hl.dsp.window.move({ workspace = i }))
end

hl.bind(mainMod .. " + S",         hl.dsp.workspace.toggle_special("magic"))
hl.bind(mainMod .. " + SHIFT + S", hl.dsp.window.move({ workspace = "special:magic" }))
hl.bind(mainMod .. " + mouse_down", hl.dsp.focus({ workspace = "e+1" }))
hl.bind(mainMod .. " + mouse_up",   hl.dsp.focus({ workspace = "e-1" }))

-- Full or back (Half in the scrolling layout), move the window, make it narrower or wider. What
-- move and resize mean is the layout's (uq.move and uq.resize, above).
hl.bind(mainMod .. " + F",              hl.dsp.window.fullscreen({ mode = "maximized" }))
-- SUPER+/ lists every shortcut. SUPER+D shows the desktop and brings the windows back. Alt+Tab switches windows (letting go of
-- Alt picks), Alt+` only between the windows of the app in use, Alt+Space opens the window's menu, and
-- SUPER+R moves or resizes the window with the arrow keys (uq.arrange, in generated.lua).
hl.bind(mainMod .. " + slash",          hl.dsp.global("uq:shortcuts"))
hl.bind(mainMod .. " + D",              function() uq.show_desktop() end)
hl.bind(mainMod .. " + Tab",            hl.dsp.global("uq:overview"))
hl.bind("ALT + Tab",                    hl.dsp.global("uq:switcher"))
hl.bind("SHIFT + ALT + Tab",            hl.dsp.global("uq:switcher-back"))
hl.bind("ALT + grave",                  hl.dsp.global("uq:switcher-app"))
hl.bind("ALT + Space",                  hl.dsp.global("uq:window-menu"))
hl.bind(mainMod .. " + R",              function() uq.arrange() end)
hl.bind(mainMod .. " + SHIFT + left",   function() uq.move("left") end)
hl.bind(mainMod .. " + SHIFT + right",  function() uq.move("right") end)
hl.bind(mainMod .. " + SHIFT + up",     function() uq.move("up") end)
hl.bind(mainMod .. " + SHIFT + down",   function() uq.move("down") end)
hl.bind(mainMod .. " + CTRL + left",    function() uq.resize(-0.1) end)
hl.bind(mainMod .. " + CTRL + right",   function() uq.resize(0.1) end)

-- Move with the mouse. Resizing is not bound: a mouse resize would take tiled windows from any
-- edge, the screen's outer ones too. Tiled windows resize by the grips in the gaps between them
-- (shell/windows/ResizeGrips.qml); bind hl.dsp.window.resize() in user.lua for floating ones.
-- The two hooks tell the shell when the button goes down and comes up (custom events), so it
-- holds its own window rearranging still meanwhile.
hl.bind(mainMod .. " + mouse:272", hl.dsp.event("uq-mouse:begin"), { non_consuming = true })
hl.bind(mainMod .. " + mouse:272", hl.dsp.event("uq-mouse:end"),   { release = true, ignore_mods = true, non_consuming = true })
hl.bind(mainMod .. " + mouse:272", hl.dsp.window.drag(),   { mouse = true })

-- Lock recovery: if the lock surface dies, this restarts it (locked = true, so it works over the
-- lock screen). uq-lock.service arrives in a later slice; until then hyprlock takes over.
hl.bind(mainMod .. " + CTRL + L", hl.dsp.exec_cmd("systemctl --user restart uq-lock.service || hyprlock"), { locked = true })

-- Volume, mic and brightness keys go through the shell (OSD included); see shell/osd/OsdRoutes.qml.
hl.bind("XF86AudioRaiseVolume",  hl.dsp.global("uq:vol-up"),      { locked = true, repeating = true })
hl.bind("XF86AudioLowerVolume",  hl.dsp.global("uq:vol-down"),    { locked = true, repeating = true })
hl.bind("XF86AudioMute",         hl.dsp.global("uq:mute"),        { locked = true })
hl.bind("XF86AudioMicMute",      hl.dsp.global("uq:mic-mute"),    { locked = true })
hl.bind("XF86MonBrightnessUp",   hl.dsp.global("uq:bright-up"),   { locked = true, repeating = true })
hl.bind("XF86MonBrightnessDown", hl.dsp.global("uq:bright-down"), { locked = true, repeating = true })
-- Media keys go through the shell too (Mpris, the playing player); see shell/osd/MediaRoutes.qml.
hl.bind("XF86AudioNext",  hl.dsp.global("uq:media-next"),       { locked = true })
hl.bind("XF86AudioPause", hl.dsp.global("uq:media-play-pause"), { locked = true })
hl.bind("XF86AudioPlay",  hl.dsp.global("uq:media-play-pause"), { locked = true })
hl.bind("XF86AudioPrev",  hl.dsp.global("uq:media-previous"),   { locked = true })

-- Screen zoom (Settings › Accessibility sets the zoom the session starts with).
hl.bind(mainMod .. " + CTRL + equal", function() uq.zoom(0.5) end,  { repeating = true })
hl.bind(mainMod .. " + CTRL + minus", function() uq.zoom(-0.5) end, { repeating = true })
hl.bind(mainMod .. " + CTRL + 0",     function() uq.zoom(0) end)
