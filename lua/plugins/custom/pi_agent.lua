-- pi-agent.nvim: minimalist AI coding suite (FIM ghost text, At-the-Cursor, NES, pi-(model) side chat & TUI).
-- Uses local ~/Projects/plugin-nvim when present; clones tomasherrera-code/pi-agent.nvim on other machines.
local local_dir = vim.fn.expand("~/Projects/plugin-nvim")
local has_local = vim.uv.fs_stat(local_dir) ~= nil

return {
  "tomasherrera-code/pi-agent.nvim",
  dir = has_local and local_dir or nil,
  lazy = false,
  opts = {},
}
