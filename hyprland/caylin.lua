-- Caylin's compositor integration.
-- Keep this file in the Caylin checkout. Load it from your main Hyprland Lua config.
--
-- Add this one line to ~/.config/hypr/hyprland.lua:
-- loadfile(os.getenv("HOME") .. "/Caylin/hyprland/caylin.lua")()

local caylin_dir = os.getenv("HOME") .. "/Caylin"

exec-once = "env GDK_BACKEND=wayland GSK_RENDERER=cairo " .. caylin_dir .. "/target/release/caylin"
