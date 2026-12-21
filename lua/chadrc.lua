-- This file needs to have same structure as nvconfig.lua
-- https://github.com/NvChad/ui/blob/v3.0/lua/nvconfig.lua
-- Please read that file to know all available options :(

---@type ChadrcConfig
local M = {}

local function open_plugin_installer_float()
  local bin = vim.fn.exepath("nvim-plugin-installer")
  if bin == "" then
    local fallback = vim.fn.expand("~/.local/bin/nvim-plugin-installer")
    if vim.fn.executable(fallback) == 1 then
      bin = fallback
    else
      vim.notify(
        "nvim-plugin-installer no encontrado en PATH ni en ~/.local/bin/nvim-plugin-installer",
        vim.log.levels.ERROR
      )
      return
    end
  end

  local width = math.max(56, math.floor(vim.o.columns * 0.80))
  local height = math.max(18, math.floor(vim.o.lines * 0.80))
  local row = math.max(1, math.floor((vim.o.lines - height) / 2) - 1)
  local col = math.max(1, math.floor((vim.o.columns - width) / 2))

  local buf = vim.api.nvim_create_buf(false, true)
  vim.bo[buf].bufhidden = "wipe"

  local win = vim.api.nvim_open_win(buf, true, {
    relative = "editor",
    width = width,
    height = height,
    row = row,
    col = col,
    style = "minimal",
    border = "rounded",
    title = " 󰏖 NvChad Plugin Installer ",
    title_pos = "center",
  })

  vim.fn.termopen({ bin }, {
    on_exit = function(_, exit_code)
      vim.schedule(function()
        if exit_code == 0 and vim.api.nvim_win_is_valid(win) then
          vim.api.nvim_win_close(win, true)
        end
      end)
    end,
  })

  vim.cmd("startinsert")
end

vim.api.nvim_create_user_command("NvPluginInstaller", open_plugin_installer_float, {
  force = true,
  desc = "Open NvChad TUI Plugin Installer in a floating terminal",
})

M.base46 = {
  theme = "ayu_dark",

  hl_override = {
    Comment = { italic = true },
    ["@comment"] = { italic = true },
  },
}

M.nvdash = {
  load_on_startup = true,
  buttons = {
    { txt = "  Find File", keys = "ff", cmd = "Telescope find_files" },
    { txt = "  Recent Files", keys = "fo", cmd = "Telescope oldfiles" },
    { txt = "󰈭  Find Word", keys = "fw", cmd = "Telescope live_grep" },
    { txt = "󰏖  Install", keys = "pi", cmd = "NvPluginInstaller" },
    { txt = "󱥚  Themes", keys = "th", cmd = ":lua require('nvchad.themes').open()" },
    { txt = "  Mappings", keys = "ch", cmd = "NvCheatsheet" },

    { txt = "─", hl = "NvDashFooter", no_gap = true, rep = true },

    {
      txt = function()
        local stats = require("lazy").stats()
        local ms = math.floor(stats.startuptime) .. " ms"
        return "  Loaded " .. stats.loaded .. "/" .. stats.count .. " plugins in " .. ms
      end,
      hl = "NvDashFooter",
      no_gap = true,
      content = "fit",
    },

    { txt = "─", hl = "NvDashFooter", no_gap = true, rep = true },
  },
}

M.ui = {
  tabufline = {
    lazyload = false,
  },
}

return M
