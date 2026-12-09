-- Ryoku + Kanagawa: el editor sigue el palette del wallpaper.
--
-- Fuente principal: ~/.config/kitty/current-theme.conf, que matugen regenera en
-- cada cambio de wallpaper y es exactamente el palette que usa kitty. Si no
-- existe, se intenta ~/.cache/ryoku/colors.json (roles M3 o base16). Kanagawa
-- conserva su estructura/estilos y recibe los colores como overrides.
local uv = vim.uv or vim.loop

local KITTY_THEME = vim.fn.expand("~/.config/kitty/current-theme.conf")
local RYOKU_COLORS = vim.fn.expand("~/.cache/ryoku/colors.json")

local function read_file(path)
  local f = io.open(path, "r")
  if not f then
    return nil
  end
  local raw = f:read("*a")
  f:close()
  return raw
end

local function norm(hex)
  if type(hex) ~= "string" then
    return nil
  end
  hex = hex:gsub("%s", "")
  if hex:match("^#%x%x%x%x%x%x$") then
    return hex:lower()
  end
  if hex:match("^%x%x%x%x%x%x$") then
    return "#" .. hex:lower()
  end
  return nil
end

local function hex_to_rgb(hex)
  hex = norm(hex)
  if not hex then
    return nil
  end
  return tonumber(hex:sub(2, 3), 16), tonumber(hex:sub(4, 5), 16), tonumber(hex:sub(6, 7), 16)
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

local function pick(...)
  for _, value in ipairs({ ... }) do
    local color = norm(value)
    if color then
      return color
    end
  end
  return nil
end

-- kitty: lineas "background #101418", "color0 #101418", ...
local function parse_kitty()
  local raw = read_file(KITTY_THEME)
  if not raw then
    return nil
  end
  local p = {}
  for key, value in raw:gmatch("([%w_]+)%s+([#%x]+)") do
    local color = norm(value)
    if color then
      p[key] = color
    end
  end
  if not p.background or not p.foreground then
    return nil
  end
  p.bg, p.fg = p.background, p.foreground
  return p
end

-- colors.json de Ryoku: soporta base16 (color0..color15) y roles M3.
local function parse_ryoku()
  local raw = read_file(RYOKU_COLORS)
  if not raw then
    return nil
  end
  local ok, p = pcall(vim.json.decode, raw)
  if not ok or type(p) ~= "table" then
    return nil
  end
  local bg = pick(p.background, p.surface, p.color0, p.surfaceContainer)
  local fg = pick(p.foreground, p.onSurface, p.color7)
  if not bg or not fg then
    return nil
  end
  local out = { bg = bg, fg = fg }
  for i = 0, 15 do
    out["color" .. i] = norm(p["color" .. i])
  end
  local accents = {
    [1] = pick(p.color1, p.error),
    [2] = pick(p.color2, p.primary),
    [3] = pick(p.color3, p.tertiary, p.secondary),
    [4] = pick(p.color4, p.primary),
    [5] = pick(p.color5, p.secondary),
    [6] = pick(p.color6, p.tertiary),
  }
  for i = 1, 6 do
    out["color" .. i] = out["color" .. i] or accents[i]
    out["color" .. (i + 8)] = out["color" .. (i + 8)] or accents[i]
  end
  out.color0 = out.color0 or bg
  out.color7 = out.color7 or fg
  out.color8 = out.color8 or pick(p.outline, p.onSurfaceVariant) or mix(bg, fg, 0.45)
  out.color15 = out.color15 or fg
  return out
end

local function palette()
  local p = parse_kitty() or parse_ryoku()
  if not p then
    return nil
  end
  local bg = p.bg or p.color0
  local fg = p.fg or p.color7
  if not bg or not fg then
    return nil
  end
  p.bg, p.fg = bg, fg
  local fallback = {
    color0 = bg,
    color1 = "#c34043",
    color2 = "#76946a",
    color3 = "#c0a36e",
    color4 = "#7e9cd8",
    color5 = "#957fb8",
    color6 = "#6a9589",
    color7 = fg,
    color8 = mix(bg, fg, 0.45),
    color9 = "#e46876",
    color10 = "#98bb6c",
    color11 = "#e6c384",
    color12 = "#7fb4ca",
    color13 = "#938aa9",
    color14 = "#7aa89f",
    color15 = fg,
  }
  for i = 0, 15 do
    p["color" .. i] = p["color" .. i] or fallback["color" .. i]
  end
  return p
end

local function build(p)
  local bg, fg = p.bg, p.fg
  local dark = luminance(bg) < 0.5
  local bg0 = mix(bg, "#000000", 0.10)
  local bg1 = mix(bg, "#ffffff", 0.06)
  local bg2 = mix(bg, "#ffffff", 0.10)
  local fg_dim = mix(fg, bg, 0.18)
  local comment = mix(fg, bg, 0.38)
  local border = mix(bg, fg, 0.30)
  local pmenu_bg = mix(bg, "#ffffff", dark and 0.05 or 0.02)
  local float_bg = mix(bg, "#ffffff", dark and 0.05 or 0.02)

  local overrides = {
    ui = {
      fg = fg,
      fg_dim = fg_dim,
      fg_reverse = bg,
      bg_dim = bg0,
      bg_gutter = bg1,
      bg_m3 = bg0,
      bg_m2 = bg0,
      bg_m1 = bg,
      bg = bg,
      bg_p1 = bg1,
      bg_p2 = bg2,
      special = p.color5,
      nontext = p.color8,
      whitespace = p.color8,
      bg_search = mix(bg, p.color3, 0.28),
      bg_visual = mix(bg, p.color4, 0.18),
      pmenu = {
        fg = fg,
        fg_sel = "none",
        bg = pmenu_bg,
        bg_sel = mix(bg, p.color4, 0.28),
        bg_sbar = pmenu_bg,
        bg_thumb = mix(pmenu_bg, fg, 0.25),
      },
      float = {
        fg = fg,
        bg = float_bg,
        fg_border = border,
        bg_border = float_bg,
      },
    },
    syn = {
      string = p.color2,
      variable = "none",
      number = p.color5,
      constant = p.color3,
      identifier = p.color3,
      parameter = p.color13,
      fun = p.color4,
      statement = p.color5,
      keyword = p.color5,
      operator = p.color3,
      preproc = p.color1,
      type = p.color6,
      regex = p.color3,
      deprecated = p.color8,
      comment = comment,
      punct = fg_dim,
      special1 = p.color6,
      special2 = p.color1,
      special3 = p.color9,
    },
    diag = {
      error = p.color1,
      ok = p.color2,
      warning = p.color3,
      info = p.color4,
      hint = p.color6,
    },
    vcs = {
      added = p.color2,
      removed = p.color1,
      changed = p.color3,
    },
    diff = {
      add = mix(bg, p.color2, 0.20),
      delete = mix(bg, p.color1, 0.20),
      change = mix(bg, p.color4, 0.20),
      text = mix(bg, p.color3, 0.30),
    },
    term = {},
  }
  for i = 0, 15 do
    overrides.term[i + 1] = p["color" .. i]
  end
  return overrides, dark
end

local function apply()
  local ok, kanagawa = pcall(require, "kanagawa")
  if not ok then
    return
  end

  local config = { transparent = true }
  local p = palette()
  if p then
    local overrides, dark = build(p)
    vim.o.background = dark and "dark" or "light"
    config.theme = dark and "wave" or "lotus"
    config.colors = {
      theme = {
        all = overrides,
        wave = overrides,
        lotus = overrides,
      },
    }
  end

  kanagawa.setup(config)
  vim.cmd.colorscheme("kanagawa")
end

local function mtime(path)
  local stat = uv.fs_stat(path)
  return stat and stat.mtime or nil
end

local function same(a, b)
  if not a or not b then
    return false
  end
  return a.sec == b.sec and a.nsec == b.nsec
end

local seen = {
  kitty = mtime(KITTY_THEME),
  ryoku = mtime(RYOKU_COLORS),
}

local group = vim.api.nvim_create_augroup("ryoku-kanagawa-palette", { clear = true })
vim.api.nvim_create_autocmd({ "FocusGained", "VimResume" }, {
  group = group,
  callback = function()
    local kitty = mtime(KITTY_THEME)
    local ryoku = mtime(RYOKU_COLORS)
    if same(kitty, seen.kitty) and same(ryoku, seen.ryoku) then
      return
    end
    seen.kitty, seen.ryoku = kitty, ryoku
    apply()
  end,
})

return {
  {
    "rebelot/kanagawa.nvim",
    lazy = false,
    priority = 1000,
    config = apply,
  },
  {
    "LazyVim/LazyVim",
    opts = {
      colorscheme = function()
        if not pcall(vim.cmd.colorscheme, "kanagawa") then
          vim.cmd.colorscheme("habamax")
        end
      end,
    },
  },
}
