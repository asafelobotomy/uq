-- Esc closes popup windows (Settings › Desktop › Windows, shell.esc_close). Esc always reaches
-- the app first (the bind doesn't consume it). When the window with the keyboard is a popup, the
-- shell is told (event uq-esc:<address>) and, if the app leaves the popup open, asks for a second
-- Esc and closes it then (shell/windows/WindowButtons.qml, shell/logic/escclose.js).
-- A popup is a floating window, not fullscreen, that is a modal dialog or another window of a
-- program that already has one. Terminals, games and video never count, nor does anything while a
-- layer (a launcher, kyko's drop-down, the shell's own popups) may have the keyboard.
hl.window_rule({ name = "uq-base:modal-tag", enabled = true, match = { modal = true }, tag = "+uq-modal" })
uq = uq or {}
uq.esc_terminals = {
    ["kyko"] = true, ["kitty"] = true, ["foot"] = true, ["footclient"] = true,
    ["alacritty"] = true, ["org.wezfurlong.wezterm"] = true, ["com.mitchellh.ghostty"] = true,
    ["org.kde.konsole"] = true, ["konsole"] = true, ["xterm"] = true, ["urxvt"] = true,
    ["org.gnome.console"] = true, ["org.gnome.terminal"] = true, ["org.gnome.ptyxis"] = true,
    ["tilix"] = true, ["terminator"] = true, ["st"] = true, ["contour"] = true, ["rio"] = true,
}
function uq.esc_popup(w)
    if not (w and w.address and w.floating) then return false end
    if (tonumber(w.fullscreen) or 0) ~= 0 or (tonumber(w.fullscreen_client) or 0) ~= 0 then return false end
    if uq.esc_terminals[string.lower(w.class or "")] then return false end
    if w.content_type == "game" or w.content_type == "video" then return false end
    for _, t in ipairs(w.tags or {}) do
        if t == "uq-modal" or t == "uq-modal*" then return true end
    end
    for _, o in ipairs(hl.get_windows()) do
        if o.address ~= w.address and o.pid == w.pid and o.mapped then return true end
    end
    return false
end
function uq.esc()
    pcall(function()
        for _, l in ipairs(hl.get_layers()) do
            if l.mapped and (tonumber(l.keyboard_interactivity) or 0) ~= 0 then return end
        end
        local w = hl.get_active_window()
        if uq.esc_popup(w) then hl.dispatch(hl.dsp.event("uq-esc:" .. w.address)) end
    end)
end
hl.bind("Escape", function() uq.esc() end, { non_consuming = true, description = "uq:esc-close" })
