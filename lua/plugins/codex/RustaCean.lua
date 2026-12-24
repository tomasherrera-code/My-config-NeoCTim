return {
  "mrcjkb/rustaceanvim",
  version = "^5", -- Recommended
  lazy = false, -- This plugin is already lazy
  ft = "rust",
  config = function()
    local ok_registry, mason_registry = pcall(require, "mason-registry")
    if not ok_registry then
      return
    end

    local ok_package, codelldb = pcall(mason_registry.get_package, "codelldb")
    if not ok_package or not codelldb or not codelldb:is_installed() then
      return
    end

    local ok_path, install_path = pcall(function()
      if type(codelldb.get_install_path) == "function" then
        return codelldb:get_install_path()
      end
      return vim.fn.stdpath("data") .. "/mason/packages/codelldb"
    end)
    if not ok_path or not install_path then
      return
    end

    local extension_path = install_path .. "/extension/"
    local codelldb_path = extension_path .. "adapter/codelldb"
    local liblldb_name = vim.fn.has("mac") == 1 and "liblldb.dylib" or "liblldb.so"
    local liblldb_path = extension_path .. "lldb/lib/" .. liblldb_name
    if vim.fn.executable(codelldb_path) ~= 1 or vim.fn.filereadable(liblldb_path) ~= 1 then
      return
    end

    local cfg = require("rustaceanvim.config")
    vim.g.rustaceanvim = {
      dap = {
        adapter = cfg.get_codelldb_adapter(codelldb_path, liblldb_path),
      },
    }
  end,
}
