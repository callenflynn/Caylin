-- Caylin's compositor integration.
-- This file is loaded by ~/.config/hypr/hyprland.lua.

local caylin_bin = os.getenv("CAYLIN_BIN") or (os.getenv("HOME") .. "/.local/bin/caylin")
local caylin_cmd = "env GDK_BACKEND=wayland GSK_RENDERER=cairo " .. caylin_bin

hl.on("hyprland.start", function()
    hl.exec_cmd(caylin_cmd)
end)
