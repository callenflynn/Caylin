-- Caylin's compositor integration.
-- This file is loaded by ~/.config/hypr/hyprland.lua.

local caylin_dir = os.getenv("HOME") .. "/Caylin"
local caylin_cmd = "env GDK_BACKEND=wayland GSK_RENDERER=cairo " .. caylin_dir .. "/target/release/caylin"

hl.on("hyprland.start", function()
    hl.exec_cmd(caylin_cmd)
end)
