return {
  "xiyaowong/transparent.nvim",
  lazy = false,
  opts = {
    extra_groups = {
      "Normal",
      "NormalNC",
      "NormalFloat",
      "FloatBorder",
      "SignColumn",
      "FoldColumn",
      "Folded",
      "EndOfBuffer",
      "LineNr",
      "CursorLineNr",
      "TelescopeNormal",
      "TelescopeBorder",
      "TelescopePromptNormal",
      "TelescopePromptBorder",
      "TelescopePromptPrefix",
      "TelescopeResultsNormal",
      "TelescopePreviewNormal",
      "NvimTreeNormal",
      "NvimTreeNormalNC",
      "NvimTreeWinSeparator",
      "NoiceCmdlinePopup",
      "NoiceCmdlinePopupBorder",
      "NoicePopup",
      "NoicePopupBorder",
      "NoiceMini",
      "NvDashAscii",
      "NvDashButtons",
      "WinBar",
      "WinBarNC",
      "Pmenu",
      "CmpPmenu",
      "CmpDoc",
      "BlinkCmpMenu",
      "BlinkCmpDoc",
    },
  },
  config = function(_, opts)
    local transparent = require("transparent")
    local cache = require("transparent.cache")

    transparent.setup(opts)

    -- Default to transparent on first launch if no persisted toggle state exists yet.
    local cache_path = vim.fn.stdpath("data") .. package.config:sub(1, 1) .. "transparent_cache"
    if not vim.uv.fs_stat(cache_path) then
      vim.g.transparent_enabled = true
      pcall(cache.write)
    end

    -- NvChad uses base46 instead of :colorscheme (vim.g.colors_name is nil), so
    -- disabling transparency needs a base46 highlight reload to restore solid backgrounds.
    local orig_toggle = transparent.toggle
    transparent.toggle = function(opt)
      orig_toggle(opt)
      if not vim.g.transparent_enabled and not vim.g.colors_name then
        pcall(function()
          require("base46").load_all_highlights()
        end)
      end
    end

    local function apply_if_enabled()
      if vim.g.transparent_enabled then
        transparent.clear()
      end
    end

    local group = vim.api.nvim_create_augroup("NvChadTransparentSync", { clear = true })
    vim.api.nvim_create_autocmd("User", {
      group = group,
      pattern = "NvThemeReload",
      callback = function()
        vim.schedule(apply_if_enabled)
      end,
    })
    vim.api.nvim_create_autocmd("VimEnter", {
      group = group,
      callback = function()
        vim.schedule(apply_if_enabled)
      end,
    })

    -- Apply immediately after base46 defaults are loaded in init.lua
    vim.schedule(apply_if_enabled)
  end,
}
