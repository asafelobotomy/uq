-- uQ's recovery desktop (installed to /usr/share/uq/hypr/recovery.lua; fixed).
--
-- /usr/lib/uq/uq-hyprland starts Hyprland with this file in place of Hyprland's safe mode when
-- Hyprland has stopped unexpectedly twice within 5 minutes. It loads nothing of the person's
-- own config, so whatever made Hyprland stop can't do it again, and it shows nothing of
-- Hyprland's own art: a plain background in uQ's Graphite colours and a terminal.
--
--   Super+Return        another terminal
--   Super+Shift+E       log out (the next login starts the usual uQ desktop)
--   Super+Q             close the focused window

local terminal = "uqctl launch --terminal 2>/dev/null || sh -c 'for t in kyko kitty foot alacritty ghostty konsole xterm; do command -v $t >/dev/null && exec $t; done'"

hl.monitor({
    output   = "",
    mode     = "preferred",
    position = "auto",
    scale    = "auto",
})

hl.config({
    general = {
        gaps_in  = 6,
        gaps_out = 12,
        col = {
            active_border   = "rgba(8ab4f8ff)",
            inactive_border = "rgba(5a5a5daa)",
        },
    },
    animations = {
        enabled = false,
    },
    misc = {
        disable_hyprland_logo    = true,
        disable_splash_rendering = true,
        force_default_wallpaper  = 0,
        background_color         = "rgba(1f1f22ff)",
        disable_xdg_env_checks   = true,
        allow_session_lock_restore = true,
        key_press_enables_dpms   = true,
        mouse_move_enables_dpms  = true,
    },
    ecosystem = {
        no_update_news  = true,
        no_donation_nag = true,
    },
})

hl.bind("SUPER + Return", hl.dsp.exec_cmd(terminal))
hl.bind("SUPER + Q", hl.dsp.window.close())
hl.bind("SUPER + SHIFT + E", hl.dsp.exit())

hl.on("hyprland.start", function()
    hl.exec_cmd(terminal)
end)
