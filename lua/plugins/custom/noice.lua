return {
  "folke/noice.nvim",
  event = "VeryLazy",
  dependencies = {
    "MunifTanjim/nui.nvim",
    {
      "rcarriga/nvim-notify",
      opts = {
        background_colour = "#000000",
        timeout = 3000,
        render = "wrapped-compact",
        stages = "fade_in_slide_out",
        top_down = false,
      },
    },
  },
  config = function()
    local state_file = vim.fn.stdpath("state") .. "/noice_cmdline_mode.txt"

    local popup_hl = {
      Normal = "NoiceCmdlinePopup",
      FloatBorder = "NoiceCmdlinePopupBorder",
      FloatTitle = "NoiceCmdlinePopupTitle",
      IncSearch = "",
      CurSearch = "",
      Search = "",
    }
    local popupmenu_hl = {
      Normal = "NormalFloat",
      FloatBorder = "NoiceCmdlinePopupBorder",
    }

    local function make_popup_mode(opts)
      return {
        name = opts.name,
        tag = opts.tag,
        view = "cmdline_popup",
        command_palette = opts.command_palette,
        popup_opts = {
          position = opts.pos,
          size = opts.size,
          border = opts.border,
          win_options = {
            winblend = opts.winblend or 0,
            winhighlight = popup_hl,
          },
        },
        popupmenu_opts = {
          relative = "editor",
          position = opts.menu_pos,
          size = opts.menu_size,
          border = { style = opts.border.style, padding = { 0, opts.border.padding[2] } },
          win_options = {
            winblend = opts.winblend or 0,
            winhighlight = popupmenu_hl,
          },
        },
      }
    end

    local modes = {
      make_popup_mode({
        name = "Popup (cuadradito)",
        tag = "Compacto",
        command_palette = true,
        pos = { row = 4, col = "50%" },
        size = { width = 60, min_width = 60, height = "auto" },
        border = { style = "rounded", padding = { 0, 1 } },
        menu_pos = { row = 7, col = "50%" },
        menu_size = { width = 60, height = "auto", max_height = 14 },
      }),
      {
        name = "Clásico (abajo)",
        tag = "Nativo",
        view = "cmdline",
        command_palette = false,
        popup_opts = {},
        popupmenu_opts = {},
      },
      make_popup_mode({
        name = "Spotlight (sin bordes)",
        tag = "Centrado",
        command_palette = false,
        winblend = 8,
        pos = { row = "42%", col = "50%" },
        size = { width = 70, min_width = 70, height = "auto" },
        border = { style = "none", padding = { 1, 2 } },
        menu_pos = { row = "49%", col = "50%" },
        menu_size = { width = 70, height = "auto", max_height = 12 },
      }),
      make_popup_mode({
        name = "Barra superior (ancha)",
        tag = "Full-width",
        command_palette = false,
        pos = { row = 1, col = "50%" },
        size = { width = "85%", height = "auto" },
        border = { style = "single", padding = { 0, 1 } },
        menu_pos = { row = 4, col = "50%" },
        menu_size = { width = "85%", height = "auto", max_height = 14 },
      }),
      make_popup_mode({
        name = "VS Code Command Palette",
        tag = "Top",
        command_palette = true,
        pos = { row = 2, col = "50%" },
        size = { width = 64, min_width = 64, height = "auto" },
        border = { style = "single", padding = { 0, 1 } },
        menu_pos = { row = 5, col = "50%" },
        menu_size = { width = 64, height = "auto", max_height = 14 },
      }),
      make_popup_mode({
        name = "Zed Command Palette",
        tag = "Glass",
        command_palette = true,
        winblend = 12,
        pos = { row = "18%", col = "50%" },
        size = { width = 68, min_width = 68, height = "auto" },
        border = { style = "rounded", padding = { 1, 2 } },
        menu_pos = { row = "26%", col = "50%" },
        menu_size = { width = 68, height = "auto", max_height = 12 },
      }),
      {
        name = "NvChad nativo (por defecto)",
        tag = "nvchad",
        view = "cmdline",
        is_native = true,
        command_palette = false,
        popup_opts = {},
        popupmenu_opts = {},
      },
    }

    local function read_saved_idx()
      local f = io.open(state_file, "r")
      if f then
        local content = f:read("*a")
        f:close()
        local n = tonumber(content and content:match("%d+"))
        if n and n >= 1 and n <= #modes then
          return n
        end
      end
      if type(vim.g.noice_cmdline_idx) == "number"
        and vim.g.noice_cmdline_idx >= 1
        and vim.g.noice_cmdline_idx <= #modes
      then
        return vim.g.noice_cmdline_idx
      end
      return 1
    end

    local function save_idx(idx)
      vim.g.noice_cmdline_idx = idx
      pcall(vim.fn.mkdir, vim.fn.fnamemodify(state_file, ":h"), "p")
      local f = io.open(state_file, "w")
      if f then
        f:write(tostring(idx))
        f:close()
      end
    end

    vim.g.noice_cmdline_idx = read_saved_idx()

    local function build_noice_opts(idx)
      local m = modes[idx]
      local is_classic = (m.view == "cmdline")
      local is_native = m.is_native == true
      -- view efectivo para noice: nunca "native"
      local effective_view = is_native and "cmdline" or m.view
      -- para classic (cmdline abajo) search usa cmdline, para popup usa su view
      local search_view = is_classic and "cmdline" or effective_view
      return {
        cmdline = {
          enabled = not is_native,
          view = effective_view,
          format = {
            cmdline = { view = effective_view },
            search_down = { view = search_view },
            search_up = { view = search_view },
            filter = { view = effective_view },
            lua = { view = effective_view },
            help = { view = effective_view },
            calculator = { view = effective_view },
          },
        },
        views = {
          cmdline_popup = vim.deepcopy(m.popup_opts),
          cmdline_popupmenu = vim.deepcopy(m.popupmenu_opts),
        },
        lsp = {
          override = {
            ["vim.lsp.util.convert_input_to_markdown_lines"] = true,
            ["vim.lsp.util.stylize_markdown"] = true,
            ["cmp.entry.get_documentation"] = true,
          },
        },
        presets = {
          bottom_search = is_classic,
          command_palette = is_native and false or m.command_palette,
          long_message_to_split = true,
          lsp_doc_border = true,
        },
      }
    end

    local function reset_noice_state()
      local ok_mgr, Manager = pcall(require, "noice.message.manager")
      local ok_cmd, Cmdline = pcall(require, "noice.ui.cmdline")
      if ok_cmd then
        if ok_mgr and Cmdline.message then
          pcall(Manager.remove, Cmdline.message)
        end
        if Cmdline.message and Cmdline.message.clear then
          pcall(function()
            Cmdline.message:clear()
          end)
        end
        Cmdline.cmdlines = {}
        Cmdline.active = nil
        Cmdline.position = nil
        Cmdline.confirm_message = nil
      end

      local ok_pmenu, Popupmenu = pcall(require, "noice.ui.popupmenu")
      if ok_pmenu then
        Popupmenu.state = { visible = false, items = {} }
      end
      local ok_pmenu_nui, PopupmenuNui = pcall(require, "noice.ui.popupmenu.nui")
      if ok_pmenu_nui and PopupmenuNui.on_hide then
        pcall(PopupmenuNui.on_hide)
      end

      local ok_view, View = pcall(require, "noice.view")
      if ok_view and type(View._views) == "table" then
        for _, entry in ipairs(View._views) do
          if entry.view then
            pcall(function()
              entry.view:destroy()
            end)
          end
        end
        View._views = {}
      end

      local ok_router, Router = pcall(require, "noice.message.router")
      if ok_router then
        Router._routes = {}
        Router._tick = 0
      end

      if ok_mgr and Manager.clear then
        pcall(Manager.clear)
      end
    end

    local function sync_transparent()
      pcall(function()
        if vim.g.transparent_enabled then
          require("transparent").clear()
        end
      end)
    end

    local apply_seq = 0

    local function apply_mode(idx, notify)
      if idx < 1 or idx > #modes then
        return
      end
      local m = modes[idx]
      if not m then
        return
      end
      save_idx(idx)

      apply_seq = apply_seq + 1
      local seq = apply_seq

      vim.schedule(function()
        if seq ~= apply_seq then
          return
        end

        local ok_noice, noice = pcall(require, "noice")
        local ok_cfg, Config = pcall(require, "noice.config")
        if not (ok_noice and ok_cfg) then
          return
        end

        local is_native = (m.is_native == true)
        local is_classic = (m.view == "cmdline")

        -- 1. Desactivar noice si está activo (desengancha ext_cmdline via vim.ui_detach)
        if Config.is_running() then
          pcall(noice.disable)
        end

        -- 2. Resetear estado interno de vistas, router, cmdline y popupmenu
        --    sin invalidar package.loaded (evita desincronizar proxies noice.util.lazy)
        reset_noice_state()

        if is_native then
          -- Modo NvChad nativo: dejar noice desactivado y restaurar cmdheight
          vim.o.cmdheight = 1
        else
          -- 3. Reconstruir configuración, comandos, router y habilitar atómicamente
          local fresh_opts = build_noice_opts(idx)
          local ok_util, Util = pcall(require, "noice.util")
          local function reload_noice()
            require("noice.config").setup(fresh_opts)
            require("noice.commands").setup()
            require("noice.message.router").setup()
            noice.enable()
          end
          if ok_util and Util.try then
            Util.try(reload_noice)
          else
            pcall(reload_noice)
          end

          -- 4. Ajustar cmdheight después de habilitar noice (1 para clásico, 0 para popups)
          vim.o.cmdheight = is_classic and 1 or 0

          -- 5. Re-aplicar transparencia sobre los highlights de Noice si está activa
          sync_transparent()
        end

        pcall(vim.cmd, "redrawstatus!")
        pcall(vim.cmd, "redraw!")
        if notify then
          vim.notify("Estilo cmdline: " .. m.name, vim.log.levels.INFO)
        end
      end)
    end

    -- Configuración inicial al arrancar (respetando el modo guardado, incluido NvChad nativo)
    do
      local initial_mode = modes[vim.g.noice_cmdline_idx]
      if initial_mode and initial_mode.is_native then
        vim.o.cmdheight = 1
      else
        local is_classic = initial_mode and initial_mode.view == "cmdline"
        require("noice").setup(build_noice_opts(vim.g.noice_cmdline_idx))
        vim.schedule(function()
          vim.o.cmdheight = is_classic and 1 or 0
          sync_transparent()
        end)
      end
    end

    local function setup_menu_highlights()
      local function set_hl(name, link_to, extra)
        local ok, target = pcall(vim.api.nvim_get_hl, 0, { name = link_to, link = false })
        local spec = (ok and target and next(target) ~= nil) and vim.tbl_extend("force", target, extra or {})
          or vim.tbl_extend("force", { link = link_to }, extra or {})
        pcall(vim.api.nvim_set_hl, 0, name, spec)
      end

      set_hl("NoiceMenuNormal", "NormalFloat")
      set_hl("NoiceMenuBorder", "FloatBorder")
      set_hl("NoiceMenuTitle", "Title", { bold = true })
      set_hl("NoiceMenuActive", "Function", { bold = true })
      set_hl("NoiceMenuHint", "Comment")
      set_hl("NoiceMenuCursor", "Visual", { bold = true })
    end

    -- Menú flotante personalizado (:CmdlineCustom / :cmdline_custom)
    vim.api.nvim_create_user_command("CmdlineCustom", function()
      setup_menu_highlights()

      local buf = vim.api.nvim_create_buf(false, true)
      local ns = vim.api.nvim_create_namespace("noice_cmdline_menu")

      local hint_line = " ↑/↓ j/k mover · 1-" .. #modes .. " elegir · Enter/Clic · q/Esc "
      local inner_width = math.max(52, vim.fn.strdisplaywidth(hint_line))
      for _, m in ipairs(modes) do
        local needed = vim.fn.strdisplaywidth(" ● " .. m.name .. "  [" .. (m.tag or "") .. "] ")
        if needed > inner_width then
          inner_width = needed
        end
      end
      inner_width = math.min(inner_width, math.max(30, vim.o.columns - 4))

      local sep = " " .. string.rep("─", inner_width - 2) .. " "
      local lines = {
        sep,
      }

      local first_item_line = 2
      for i, m in ipairs(modes) do
        local is_active = (i == vim.g.noice_cmdline_idx)
        local prefix = is_active and " ● " or "   "
        local right = "[" .. (m.tag or "") .. "]"
        local left = prefix .. m.name
        local left_w = vim.fn.strdisplaywidth(left)
        local right_w = vim.fn.strdisplaywidth(right)
        local gap = math.max(1, inner_width - left_w - right_w - 1)
        table.insert(lines, left .. string.rep(" ", gap) .. right .. " ")
      end
      local last_item_line = first_item_line + #modes - 1

      table.insert(lines, sep)
      table.insert(lines, hint_line)

      vim.api.nvim_buf_set_lines(buf, 0, -1, false, lines)
      vim.bo[buf].modifiable = false
      vim.bo[buf].bufhidden = "wipe"
      vim.bo[buf].filetype = "noice_cmdline_menu"

      -- Resaltado visual por línea (0-based: línea 0 = sep superior, i = item i, #lines-2 = sep inferior, #lines-1 = hint)
      vim.api.nvim_buf_add_highlight(buf, ns, "NoiceMenuHint", 0, 0, -1)
      for i = 1, #modes do
        local line_0 = i  -- 0-based: sep superior es línea 0, item 1 es línea 1, etc.
        if i == vim.g.noice_cmdline_idx then
          vim.api.nvim_buf_add_highlight(buf, ns, "NoiceMenuActive", line_0, 0, -1)
        end
      end
      local sep_bottom_0 = #lines - 2
      local hint_bottom_0 = #lines - 1
      vim.api.nvim_buf_add_highlight(buf, ns, "NoiceMenuHint", sep_bottom_0, 0, -1)
      vim.api.nvim_buf_add_highlight(buf, ns, "NoiceMenuHint", hint_bottom_0, 0, -1)

      local height = #lines
      local win = vim.api.nvim_open_win(buf, true, {
        relative = "editor",
        width = inner_width,
        height = height,
        col = math.max(0, math.floor((vim.o.columns - inner_width) / 2)),
        row = math.max(0, math.floor((vim.o.lines - height) / 2)),
        style = "minimal",
        border = "rounded",
        title = " Estilo de Cmdline (:) ",
        title_pos = "center",
      })

      vim.wo[win].cursorline = true
      vim.wo[win].winhighlight = "Normal:NoiceMenuNormal,FloatBorder:NoiceMenuBorder,FloatTitle:NoiceMenuTitle,CursorLine:NoiceMenuCursor"

      local initial_row = first_item_line + vim.g.noice_cmdline_idx - 1
      vim.api.nvim_win_set_cursor(win, { initial_row, 0 })

      if vim.o.mouse == "" then
        vim.opt.mouse = "a"
      end

      local function close()
        if vim.api.nvim_win_is_valid(win) then
          vim.api.nvim_win_close(win, true)
        end
      end

      local function update_menu_selection(old_idx, new_idx)
        if not vim.api.nvim_buf_is_valid(buf) then
          return
        end
        if old_idx == new_idx then
          return
        end
        -- 1. Quitar highlight de la línea anterior (0-based)
        local old_line_0 = old_idx
        vim.api.nvim_buf_clear_namespace(buf, ns, old_line_0, old_line_0 + 1)
        -- 2. Actualizar texto: quitar ● de la anterior (con modifiable)
        vim.bo[buf].modifiable = true
        local old_left = "   " .. modes[old_idx].name
        local old_right = "[" .. (modes[old_idx].tag or "") .. "]"
        local old_left_w = vim.fn.strdisplaywidth(old_left)
        local old_right_w = vim.fn.strdisplaywidth(old_right)
        local old_gap = math.max(1, inner_width - old_left_w - old_right_w - 1)
        vim.api.nvim_buf_set_lines(buf, old_line_0, old_line_0 + 1, false, { old_left .. string.rep(" ", old_gap) .. old_right .. " " })
        -- 3. Actualizar texto: poner ● en la nueva (con modifiable)
        local new_line_0 = new_idx
        local new_left = " ● " .. modes[new_idx].name
        local new_right = "[" .. (modes[new_idx].tag or "") .. "]"
        local new_left_w = vim.fn.strdisplaywidth(new_left)
        local new_right_w = vim.fn.strdisplaywidth(new_right)
        local new_gap = math.max(1, inner_width - new_left_w - new_right_w - 1)
        vim.api.nvim_buf_set_lines(buf, new_line_0, new_line_0 + 1, false, { new_left .. string.rep(" ", new_gap) .. new_right .. " " })
        vim.bo[buf].modifiable = false
        -- 4. Poner highlight en la nueva línea (0-based) DESPUÉS de set_lines
        vim.api.nvim_buf_add_highlight(buf, ns, "NoiceMenuActive", new_line_0, 0, -1)
        vim.g.noice_cmdline_idx = new_idx
      end

      local function confirm_row(row)
        local idx = row - first_item_line + 1
        close()
        if idx >= 1 and idx <= #modes then
          apply_mode(idx, true)
        end
      end

      local function move(delta)
        if not vim.api.nvim_win_is_valid(win) then
          return
        end
        local row = vim.api.nvim_win_get_cursor(win)[1]
        local next_row = row + delta
        if next_row < first_item_line then
          next_row = last_item_line
        elseif next_row > last_item_line then
          next_row = first_item_line
        end
        vim.api.nvim_win_set_cursor(win, { next_row, 0 })
        local new_idx = next_row - first_item_line + 1
        local old_idx = vim.g.noice_cmdline_idx
        apply_mode(new_idx, false)
        update_menu_selection(old_idx, new_idx)
      end

      local opts = { buffer = buf, nowait = true, silent = true }
      vim.keymap.set("n", "j", function() move(1) end, opts)
      vim.keymap.set("n", "<Down>", function() move(1) end, opts)
      vim.keymap.set("n", "k", function() move(-1) end, opts)
      vim.keymap.set("n", "<Up>", function() move(-1) end, opts)
      vim.keymap.set("n", "<CR>", function()
        local row = vim.api.nvim_win_get_cursor(win)[1]
        confirm_row(row)
      end, opts)
      vim.keymap.set("n", "<LeftMouse>", function()
        local pos = vim.fn.getmousepos()
        if pos.winid ~= win then
          close()
          return
        end
        if pos.line >= first_item_line and pos.line <= last_item_line then
          confirm_row(pos.line)
        end
      end, opts)
      for i = 1, #modes do
        vim.keymap.set("n", tostring(i), function()
          close()
          apply_mode(i, true)
        end, opts)
      end
      vim.keymap.set("n", "q", close, opts)
      vim.keymap.set("n", "<Esc>", close, opts)
    end, {})

    -- Abreviatura válida en minúsculas (sin guion para evitar E474)
    vim.cmd([[cnoreabbrev <expr> cmdline_custom getcmdtype() == ':' && getcmdline() ==# 'cmdline_custom' ? 'CmdlineCustom' : 'cmdline_custom']])
  end,
}
