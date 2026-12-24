-- Keeps NvChad's `system` theme synchronized with the desktop palette
-- (~/.cache/ryoku/colors.json, falling back to ~/.config/kitty/current-theme.conf).

local M = {}

local sig_file = vim.fn.stdpath("state") .. "/system_theme_sig"
local fs_handle = nil
local debounce_timer = nil

local function palette_path()
  if type(vim.g.system_theme_palette_path) == "string" and vim.g.system_theme_palette_path ~= "" then
    return vim.g.system_theme_palette_path
  end
  local ryoku = vim.fn.expand("~/.cache/ryoku/colors.json")
  if vim.uv.fs_stat(ryoku) then
    return ryoku
  end
  local kitty = vim.fn.expand("~/.config/kitty/current-theme.conf")
  if vim.uv.fs_stat(kitty) then
    return kitty
  end
  return nil
end

local function current_signature()
  local path = palette_path()
  if not path then
    return nil
  end
  local st = vim.uv.fs_stat(path)
  if not st then
    return nil
  end
  local sec = st.mtime and st.mtime.sec or 0
  local nsec = st.mtime and st.mtime.nsec or 0
  return string.format("%s:%d:%d:%d", path, sec, nsec, st.size or 0)
end

local function read_saved_signature()
  local f = io.open(sig_file, "r")
  if not f then
    return nil
  end
  local content = f:read("*a")
  f:close()
  return content and vim.trim(content) or nil
end

local function write_saved_signature(sig)
  if not sig then
    return
  end
  pcall(vim.fn.mkdir, vim.fn.fnamemodify(sig_file, ":h"), "p")
  local f = io.open(sig_file, "w")
  if f then
    f:write(sig)
    f:close()
  end
end

local function is_system_theme_active()
  local ok, nvconfig = pcall(require, "nvconfig")
  return ok and nvconfig and nvconfig.base46 and nvconfig.base46.theme == "system"
end

function M.reload(force)
  if not is_system_theme_active() then
    return false
  end

  local sig = current_signature()
  if not force then
    local saved = read_saved_signature()
    if sig and saved == sig then
      return false
    end
  end

  local ok_base46, base46 = pcall(require, "base46")
  if not ok_base46 then
    return false
  end

  package.loaded["themes.system"] = nil
  local ok_load = pcall(base46.load_all_highlights)
  if ok_load then
    write_saved_signature(sig)
    return true
  end
  return false
end

local function stop_watcher()
  if debounce_timer then
    pcall(function()
      debounce_timer:stop()
      debounce_timer:close()
    end)
    debounce_timer = nil
  end
  if fs_handle then
    pcall(function()
      fs_handle:stop()
      fs_handle:close()
    end)
    fs_handle = nil
  end
end

local function start_watcher()
  stop_watcher()

  local path = palette_path()
  if not path then
    return
  end

  local watch_dir = vim.fn.fnamemodify(path, ":h")
  local target_name = vim.fn.fnamemodify(path, ":t")
  if not vim.uv.fs_stat(watch_dir) then
    return
  end

  local handle = vim.uv.new_fs_event()
  if not handle then
    return
  end

  debounce_timer = vim.uv.new_timer()
  local ok = pcall(function()
    handle:start(watch_dir, {}, function(err, filename)
      if err then
        return
      end
      if filename and filename ~= target_name then
        return
      end
      if debounce_timer then
        debounce_timer:stop()
        debounce_timer:start(
          150,
          0,
          vim.schedule_wrap(function()
            M.reload(false)
          end)
        )
      end
    end)
  end)

  if ok then
    fs_handle = handle
  else
    pcall(function()
      handle:close()
    end)
  end
end

function M.setup()
  local group = vim.api.nvim_create_augroup("SystemThemeSync", { clear = true })

  vim.api.nvim_create_autocmd("VimEnter", {
    group = group,
    callback = function()
      vim.schedule(function()
        M.reload(false)
        start_watcher()
      end)
    end,
  })

  vim.api.nvim_create_autocmd("FocusGained", {
    group = group,
    callback = function()
      M.reload(false)
    end,
  })

  vim.api.nvim_create_autocmd("VimLeavePre", {
    group = group,
    callback = stop_watcher,
  })

  vim.api.nvim_create_user_command("SystemThemeReload", function()
    if not is_system_theme_active() then
      vim.notify("El tema activo no es 'system'. Seleccionalo primero en :Themes", vim.log.levels.WARN)
      return
    end
    if M.reload(true) then
      vim.notify("Tema 'system' actualizado con los colores del escritorio", vim.log.levels.INFO)
    end
  end, { desc = "Reload dynamic system theme from desktop palette" })
end

return M
