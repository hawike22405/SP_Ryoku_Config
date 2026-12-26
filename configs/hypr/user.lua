-- --- hypr/user.lua --------------------------------------------------------
-- Your Hyprland overrides, in Ryoku's `hl` Lua API. Loaded LAST, so anything
-- here wins over Ryoku's defaults and over Ryoku Settings. Updates never touch
-- it. Reach for it only for raw config the GUI does not expose.
--
-- --- who owns what --------------------------------------------------------
--   Ryoku defaults   the base modules           replaced by updates   don't edit
--   Ryoku Settings   settings*.lua, rebinds.lua the GUI writes these edit in-app
--   you              this file (edit it here); whole-file forks in user_edits  yours
--
-- --- take over a whole module ---------------------------------------------
-- Copy it into the overlay at the same path and edit there, e.g.
--   ~/.config/ryoku/user_edits/hypr/modules/binds.lua
-- You then own that file: `ryoku doctor` warns when an update changes the
-- original, and `ryoku reset hypr/modules/binds.lua` hands it back.
--
-- --- examples -------------------------------------------------------------
-- hl.bind("SUPER + SHIFT + T", hl.dsp.exec_cmd("kitty"))
-- hl.window_rule({ name = "float-mpv", match = { class = "mpv" }, float = true })
-- hl.config({ general = { border_size = 3 } })

-- ── User customisations ───────────────────────────────────────────────────
-- Remove all window gaps, borders, and rounding so windows fill the screen.
hl.config({
  general = {
    gaps_in     = 0,  -- no gap between tiled windows
    gaps_out    = 0,  -- no gap between windows and screen edge
    border_size = 0,  -- no border/bezel around windows
  },
  decoration = {
    rounding       = 0,     -- sharp corners, no rounded bezels
    active_opacity = 0.94,  -- match inactive opacity (0.94) so hyprglass liquid glass renders on focused windows
  },
  input = {
    numlock_by_default = true, -- Always engage NumLock on startup
    touchpad = {
      natural_scroll = true, -- Natural scroll for touchpad
    },
  },
  cursor = {
    -- Prevent NVIDIA DRM cursor-plane atomic commits from colliding with
    -- page-flips on wake, VT switch, and lockscreen unlock.
    no_hardware_cursors = true,
  },
})

-- Workspace switch gestures (3-finger & 4-finger horizontal swipe)
hl.gesture({
  fingers   = 3,
  direction = "horizontal",
  action    = "workspace",
})

hl.gesture({
  fingers   = 4,
  direction = "horizontal",
  action    = "workspace",
})

-- Copilot key -> Terminal (mirrors Super + Enter / ryoku-app terminal)
-- Hardware Copilot key sends a firmware macro: Super + Shift + Keycode 201 (KEY_F23).
-- In XKB, keycode 201 with Super+Shift maps to keysym XF86Assistant (not F23).
-- Using ignore_mods = true with raw keycode 201 and XF86Assistant guarantees it catches the key:
hl.bind("code:201",            hl.dsp.exec_cmd("ryoku-app terminal"), { ignore_mods = true })
hl.bind("XF86Assistant",       hl.dsp.exec_cmd("ryoku-app terminal"), { ignore_mods = true })
hl.bind("SUPER + SHIFT + F23", hl.dsp.exec_cmd("ryoku-app terminal"))
hl.bind("SUPER + F23",         hl.dsp.exec_cmd("ryoku-app terminal"))
hl.bind("F23",                 hl.dsp.exec_cmd("ryoku-app terminal"))

-- Window rule: Keep terminal active and inactive opacity at 0.94 so hyprglass liquid glass renders when focused
hl.window_rule({
  name    = "kitty-liquid-glass",
  match   = { class = "^(kitty)$" },
  opacity = "0.94 0.94",
})

-- Window rule: Ensure Files (Nautilus) behaves like a normal tiled window instead of floating
hl.window_rule({
  name  = "tile-nautilus",
  match = { class = "org.gnome.Nautilus" },
  float = false,
})

-- Keep cursor theme & size synced dynamically from ~/.config/ryoku/desktop.json.
-- Runs after shipped autostart.lua's hardcoded Bibata-Modern-Ice 24 call so
-- whatever cursor you choose in Ryoku Manager always wins on boot and reload.
local sync_cmd = os.getenv("HOME") .. "/.local/bin/ryoku-cursor-sync"
hl.exec_cmd(sync_cmd)
hl.on("hyprland.start", function()
  hl.exec_cmd("sh -c 'sleep 1; \"$HOME/.local/bin/ryoku-cursor-sync\"'")
end)






-- ryoku-hyprdrive:begin
-- Hyprdrive, from Ryoku Settings > Windows > Hyprdrive. Ryoku rewrites everything
-- between these two lines; your own lines go above or below them.
pcall(hl.plugin.load, "/usr/lib/hyprland/plugins/hyprdrive.so")
local function ryoku_hyprdrive_loaded()
  for _, p in ipairs(hl.get_loaded_plugins()) do
    if p.name == "hyprdrive" then return true end
  end
  return false
end
if ryoku_hyprdrive_loaded() then
  hl.config({ plugin = { hyprdrive = { animation = { canvas_pan_ms = 420, curve = "serpantinum", desktop_jump_through = true, desktop_row_bounce = true }, backdrop = "live", binds = { scroll_desktops_smooth = false }, drag = { hold_to_swap = true, spring_edges = true }, general = { fullscreen_desktop = "free", open_tiled = false, scratchpad_bar_exit = true }, gesture_detent = 0.35, gestures = { keep_swipe = true, swipe_while_dragging = true }, hot_corner = { corner = "top-left", delay_ms = 150, enabled = false, ripple = true }, layout_motion_blur = 16, mission_control = true, mosaic = { canvas_directions = "all", edge_push = true, edge_push_resistance = 400, enabled = true, infinite_canvas = true, quiet_new_windows = true, spawn_at_cursor = true, super_zoom = true, zoom_key = "SUPER + ALT", zoom_labels = "hover" }, motion_blur = { desktop_slide = { fade = "early", strength = 0.5 }, desktop_switch = { fade = "constant", strength = 0.25 }, drag = { fade = "constant", strength = 1 }, enabled = true, flick = { fade = "early", strength = 0.5 }, layout = { fade = "early", strength = 1 }, overview = { fade = "early", strength = 0.25 }, samples = 16, scratchpad = { fade = "early", strength = 0.5 }, search_pane = { fade = "early", strength = 0.5 }, search_tiles = { fade = "constant", strength = 0.25 }, swipe = { fade = "constant", strength = 0.5 }, wheel_pan = { fade = "constant", strength = 0.25 } }, overview_tile_order = "position", scale = 0.82, search = { browse_on_click = false, dictionary = false, translate = false }, smooth_frames = true, strip = true, strip_cleanup_button = true, tap_super = true } } })
  hl.define_submap("hyprdrive", function()
    hl.bind("mouse:272", hl.plugin.hyprdrive.window("click"), { mouse = true, description = "Overview: select" })
    hl.bind("SUPER + mouse:272", hl.plugin.hyprdrive.window("click"), { mouse = true, description = "Overview: select" })
  end)
  hl.unbind("SUPER + SHIFT + L")
  hl.bind("SUPER + SHIFT + L", function() hl.exec_cmd("ryoku-wm-hyprland hyprdrive cycle-layout") end, { description = "Cycle the desktop's layout" })
  hl.plugin.hyprdrive.gesture({ fingers = 3, direction = "up" })
  hl.plugin.hyprdrive.gesture({ fingers = 3, direction = "down", action = "canvas_zoom" })
  local state = os.getenv("XDG_STATE_HOME") or ((os.getenv("HOME") or "") .. "/.local/state")
  local layouts = io.open(state .. "/ryoku/hyprdrive-layouts", "r")
  if layouts then
    for line in layouts:lines() do
      local ws, layout = line:match("^(-?%d+)%s+(%a+)$")
      if ws then hl.workspace_rule({ workspace = ws, layout = layout }) end
    end
    layouts:close()
  end
else
  hl.exec_cmd("sh -c 'sleep 1; hyprctl plugin list | grep -q \"^Plugin hyprdrive \" || hyprctl plugin load \"/usr/lib/hyprland/plugins/hyprdrive.so\" >/dev/null 2>&1; hyprctl plugin list | grep -q \"^Plugin hyprdrive \" && hyprctl reload >/dev/null'")
end
-- ryoku-hyprdrive:end
