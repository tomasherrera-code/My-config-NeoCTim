-- Dynamic NvChad theme that adapts to the active desktop palette.
-- Primary source: ~/.cache/ryoku/colors.json (Ryoku desktop theme daemon).
-- Secondary source: ~/.config/kitty/current-theme.conf (kitty desktop palette).

local M = {}

local function hex_to_rgb(hex)
  if type(hex) ~= "string" then
    return nil
  end
  hex = hex:gsub("^#", "")
  if #hex == 3 then
    hex = hex:gsub("(.)", "%1%1")
  end
  if #hex ~= 6 or hex:match("[^%x]") then
    return nil
  end
  return tonumber(hex:sub(1, 2), 16), tonumber(hex:sub(3, 4), 16), tonumber(hex:sub(5, 6), 16)
end

local function rgb_to_hex(r, g, b)
  local function clamp(v)
    return math.max(0, math.min(255, math.floor(v + 0.5)))
  end
  return string.format("#%02x%02x%02x", clamp(r), clamp(g), clamp(b))
end

local function mix(a, b, t)
  local ar, ag, ab = hex_to_rgb(a)
  local br, bg, bb = hex_to_rgb(b)
  if not ar or not br then
    return a
  end
  return rgb_to_hex(ar + (br - ar) * t, ag + (bg - ag) * t, ab + (bb - ab) * t)
end

local function shade(hex, amount)
  if amount >= 0 then
    return mix(hex, "#ffffff", amount)
  end
  return mix(hex, "#000000", -amount)
end

local function luminance(hex)
  local r, g, b = hex_to_rgb(hex)
  if not r then
    return 0
  end
  local function channel(v)
    v = v / 255
    return v <= 0.03928 and v / 12.92 or ((v + 0.055) / 1.055) ^ 2.4
  end
  return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
end

local function valid_hex(val)
  return hex_to_rgb(val) ~= nil and val or nil
end

local fallback = {
  background = "#0c0b0c",
  foreground = "#fafcfb",
  primary = "#b59790",
  secondary = "#c4d8e2",
  tertiary = "#a5a0b6",
  error = "#c38b7b",
  outline = "#584e51",
  outlineVariant = "#322d2f",
  surfaceContainerHigh = "#272224",
  surfaceContainerHighest = "#3a3335",
  color1 = "#c38b7b",
  color2 = "#b59790",
  color3 = "#a5a0b6",
  color4 = "#c4d8e2",
  color5 = "#b59790",
  color6 = "#a5a0b6",
}

local function read_ryoku_json(path)
  if not vim.uv.fs_stat(path) then
    return nil
  end
  local file = io.open(path, "r")
  if not file then
    return nil
  end
  local content = file:read("*a")
  file:close()
  local ok, decoded = pcall(vim.json.decode, content)
  if ok and type(decoded) == "table" then
    return decoded
  end
  return nil
end

local function read_kitty_conf(path)
  if not vim.uv.fs_stat(path) then
    return nil
  end
  local file = io.open(path, "r")
  if not file then
    return nil
  end
  local parsed = {}
  for line in file:lines() do
    local key, val = line:match("^%s*([%w_]+)%s+(#%x+)%s*$")
    if key and valid_hex(val) then
      parsed[key] = val
    end
  end
  file:close()
  if not parsed.background or not parsed.foreground then
    return nil
  end
  return {
    background = parsed.background,
    foreground = parsed.foreground,
    primary = parsed.color2 or parsed.color5,
    secondary = parsed.color4 or parsed.color6,
    tertiary = parsed.color3 or parsed.color5,
    error = parsed.color1 or parsed.color9,
    outline = parsed.color8 or parsed.selection_background,
    outlineVariant = parsed.selection_background or parsed.color8,
    color1 = parsed.color1,
    color2 = parsed.color2,
    color3 = parsed.color3,
    color4 = parsed.color4,
    color5 = parsed.color5,
    color6 = parsed.color6,
  }
end

local function read_palette()
  local custom_path = vim.g.system_theme_palette_path
  local ryoku_path = custom_path or vim.fn.expand("~/.cache/ryoku/colors.json")
  local data = read_ryoku_json(ryoku_path)
  if not data and not custom_path then
    data = read_kitty_conf(vim.fn.expand("~/.config/kitty/current-theme.conf"))
  end

  local merged = vim.deepcopy(fallback)
  if type(data) == "table" then
    for k, v in pairs(data) do
      if valid_hex(v) then
        merged[k] = v
      end
    end
  end
  return merged
end

local c = read_palette()
local bg = c.background
local fg = c.foreground
local primary = c.primary
local secondary = c.secondary
local tertiary = c.tertiary
local error_color = c.error
local outline = c.outline
local outline_variant = c.outlineVariant

local dark = luminance(bg) < 0.5
local lift = function(amount)
  return mix(bg, fg, amount)
end

local surface_high = valid_hex(c.surfaceContainerHigh) or lift(0.08)
local surface_highest = valid_hex(c.surfaceContainerHighest) or lift(0.14)
-- Avoid stale dark fallback surfaces when a light palette only supplies base keys
if not dark and luminance(surface_high) < 0.5 then
  surface_high = mix(bg, fg, 0.08)
end
if not dark and luminance(surface_highest) < 0.5 then
  surface_highest = mix(bg, fg, 0.14)
end
if not dark and luminance(outline_variant) < 0.35 then
  outline_variant = mix(bg, fg, 0.16)
end

-- Harmonized syntax accents derived strictly from the desktop palette while
-- keeping strings, functions, types, keywords, and diagnostics visually distinct.
local red_accent = error_color
local yellow_accent = primary
local blue_accent = secondary
local purple_accent = tertiary
local green_accent = mix(secondary, primary, 0.38)
local teal_accent = mix(secondary, tertiary, 0.45)
local orange_accent = mix(error_color, primary, 0.48)
local pink_accent = mix(error_color, tertiary, 0.42)

local base_30 = {
  white = fg,
  darker_black = dark and shade(bg, -0.18) or shade(bg, -0.04),
  black = bg,
  black2 = dark and lift(0.04) or shade(bg, -0.06),
  one_bg = dark and lift(0.08) or shade(bg, -0.09),
  one_bg2 = dark and lift(0.12) or shade(bg, -0.14),
  one_bg3 = dark and lift(0.17) or shade(bg, -0.19),
  grey = surface_highest,
  grey_fg = mix(bg, fg, 0.34),
  grey_fg2 = mix(bg, fg, 0.44),
  light_grey = mix(bg, fg, 0.56),
  red = red_accent,
  baby_pink = mix(red_accent, fg, 0.22),
  pink = pink_accent,
  line = outline_variant,
  green = green_accent,
  vibrant_green = mix(green_accent, fg, 0.16),
  blue = blue_accent,
  nord_blue = mix(blue_accent, tertiary, 0.25),
  yellow = yellow_accent,
  sun = mix(yellow_accent, fg, 0.20),
  purple = purple_accent,
  dark_purple = mix(purple_accent, bg, 0.24),
  teal = teal_accent,
  orange = orange_accent,
  cyan = mix(blue_accent, fg, 0.18),
  statusline_bg = dark and lift(0.06) or shade(bg, -0.06),
  lightbg = surface_high,
  pmenu_bg = primary,
  folder_bg = secondary,
}

local base_16 = {
  base00 = bg,
  base01 = base_30.one_bg,
  base02 = base_30.one_bg2,
  base03 = outline,
  base04 = base_30.grey_fg,
  base05 = fg,
  base06 = base_30.white,
  base07 = dark and mix(fg, "#ffffff", 0.18) or mix(fg, "#000000", 0.18),
  base08 = base_30.red,
  base09 = base_30.orange,
  base0A = base_30.yellow,
  base0B = base_30.green,
  base0C = base_30.teal,
  base0D = base_30.blue,
  base0E = base_30.purple,
  base0F = base_30.pink,
}

M.base_30 = base_30
M.base_16 = base_16
M.type = dark and "dark" or "light"
M.polish_hl = {
  treesitter = {
    ["@variable"] = { fg = base_30.white },
    ["@function"] = { fg = base_30.blue },
    ["@keyword"] = { fg = base_30.purple },
    ["@string"] = { fg = base_30.green },
    ["@constant"] = { fg = base_30.orange },
    ["@type"] = { fg = base_30.yellow },
  },
}

return M
