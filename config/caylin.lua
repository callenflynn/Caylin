-- Caylin's first real widget: active Hyprland workspace + local time.
-- This is the shipped default template. Edit ~/.config/caylin/caylin.lua instead.
return {
  width = 240,
  height = 34,
  top_margin = 4,
  reserve_space = true,
  safe_gap = 2,
  renderer = "cairo",

  background = "#090909",
  border = "#292929",
  foreground = "#f2f2f2",

  font_size = 13,
  font_weight = 600,
  poll_ms = 750,
}
