-- The same desktop from the keyboard alone and from a controller (shell/input/).
--
-- The window switcher (Alt+Tab, the shell's `uq:switcher`) picks the highlighted window when Alt
-- comes up (either Alt). The bind leaves the key to the app as well, so Alt still works everywhere.
-- Any modifier may still be down (Shift after Alt+Shift+Tab), hence ignore_mods; and without
-- transparent Hyprland drops the release of a key once another shortcut (the Tab) has run.
hl.bind("Alt_L", hl.dsp.event("uq-switch:pick"), { release = true, non_consuming = true, transparent = true, ignore_mods = true, description = "uq:switch-pick" })
hl.bind("Alt_R", hl.dsp.event("uq-switch:pick"), { release = true, non_consuming = true, transparent = true, ignore_mods = true, description = "uq:switch-pick" })

-- Arrange: move or resize the focused window with the arrow keys (SUPER+R, the window's menu,
-- or the controller, whose d-pad is the arrow keys). Tab switches between moving and resizing,
-- Shift+arrows always resize, Enter or Esc ends it. The shell shows what the keys do while it
-- lasts (shell/input/ArrangeHud.qml), told by the events uq-arrange:begin|move|size|end.
uq = uq or {}
uq.arrange_mode = "move"
function uq.arrange_tell(what)
    hl.dispatch(hl.dsp.event("uq-arrange:" .. what))
end
function uq.arrange_size(dir)
    if dir == "left" then uq.resize(-0.05)
    elseif dir == "right" then uq.resize(0.05)
    else
        hl.dispatch(hl.dsp.window.resize({ x = 0, y = dir == "up" and -40 or 40, relative = true }))
    end
end
function uq.arrange_step(dir)
    if uq.arrange_mode == "size" then uq.arrange_size(dir) else uq.move(dir) end
end
function uq.arrange_flip()
    uq.arrange_mode = uq.arrange_mode == "size" and "move" or "size"
    uq.arrange_tell(uq.arrange_mode)
end
function uq.arrange_end()
    hl.dispatch(hl.dsp.submap("reset"))
    uq.arrange_tell("end")
end
function uq.arrange()
    local ok, w = pcall(hl.get_active_window)
    if not (ok and w and w.address) then return end
    uq.arrange_mode = "move"
    hl.dispatch(hl.dsp.submap("uq_arrange"))
    uq.arrange_tell("begin")
end
hl.define_submap("uq_arrange", function()
    for _, d in ipairs({ "left", "right", "up", "down" }) do
        hl.bind(d, function() uq.arrange_step(d) end, { repeating = true })
        hl.bind("SHIFT + " .. d, function() uq.arrange_size(d) end, { repeating = true })
    end
    hl.bind("Tab", function() uq.arrange_flip() end)
    hl.bind("Return", function() uq.arrange_end() end)
    hl.bind("KP_Enter", function() uq.arrange_end() end)
    hl.bind("Escape", function() uq.arrange_end() end)
    hl.bind("SUPER + R", function() uq.arrange_end() end)
end)

-- Show the desktop: go to a workspace with nothing on it, and back again the second time. The
-- windows stay exactly where they are, and an app opened meanwhile has that workspace to itself.
local desktop_from = {}
local function empty_workspace(ws)
    for _, o in ipairs(hl.get_windows()) do
        local v = o.workspace
        if (type(v) == "number" and v or v and v.id) == ws then return false end
    end
    return true
end
function uq.show_desktop()
    pcall(function()
        local ws = hl.get_active_workspace()
        if not (ws and ws.id) then return end
        if empty_workspace(ws.id) then
            hl.dispatch(hl.dsp.focus({ workspace = desktop_from[ws.id] or "previous" }))
            desktop_from[ws.id] = nil
            return
        end
        local used = {}
        for _, o in ipairs(hl.get_workspaces()) do used[o.id] = true end
        local to = 1
        while used[to] do to = to + 1 end
        desktop_from[to] = ws.id
        hl.dispatch(hl.dsp.focus({ workspace = to }))
    end)
end
