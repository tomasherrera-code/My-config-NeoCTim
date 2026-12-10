local PINK_PALETTE = {
  bg = "#100A0F",
  title_bg = "#2A1523",
  selection_bg = "#28121E",
  border = "#F095C8",
  active_pink = "#FFB1DD",
  soft_rose = "#D7A0B8",
  text = "#F6EFF3",
}

local PINK_WINHIGHLIGHT = table.concat({
  "Normal:GentleShellFloatNormal",
  "NormalFloat:GentleShellFloatNormal",
  "FloatBorder:GentleShellFloatBorder",
  "FloatTitle:GentleShellFloatTitle",
  "FloatFooter:GentleShellFloatFooter",
  "CursorLine:GentleShellCursorLine",
}, ",")

local function apply_pink_highlights()
  vim.api.nvim_set_hl(0, "GentleShellFloatNormal", { bg = PINK_PALETTE.bg, fg = PINK_PALETTE.text })
  vim.api.nvim_set_hl(0, "GentleShellFloatBorder", { bg = PINK_PALETTE.bg, fg = PINK_PALETTE.border })
  vim.api.nvim_set_hl(0, "GentleShellFloatTitle", { bg = PINK_PALETTE.title_bg, fg = PINK_PALETTE.active_pink, bold = true })
  vim.api.nvim_set_hl(0, "GentleShellFloatFooter", { bg = PINK_PALETTE.bg, fg = PINK_PALETTE.soft_rose, italic = true })
  vim.api.nvim_set_hl(0, "GentleShellCursorLine", { bg = PINK_PALETTE.selection_bg })
  vim.api.nvim_set_hl(0, "GentleShellIcon", { fg = PINK_PALETTE.border })
end

local function setup_pink_theme()
  apply_pink_highlights()
  local group = vim.api.nvim_create_augroup("GentleShellPinkTheme", { clear = true })
  vim.api.nvim_create_autocmd("ColorScheme", {
    group = group,
    callback = apply_pink_highlights,
  })
  vim.api.nvim_create_autocmd("BufWinEnter", {
    group = group,
    pattern = "pi-session://*",
    callback = function(ev)
      local win = vim.fn.bufwinid(ev.buf)
      if win ~= -1 and vim.api.nvim_win_is_valid(win) then
        vim.wo[win].winhighlight = PINK_WINHIGHLIGHT
      end
    end,
  })
end

local function get_binary()
  local ok, pi_config = pcall(require, "pi.config")
  if ok then
    local cfg = pi_config.get()
    if type(cfg.binary) == "string" and cfg.binary ~= "" then
      return vim.fn.expand(cfg.binary)
    end
  end
  return "gentle-shell"
end

local function get_models_json_path()
  local home = vim.env.GENTLE_SHELL_HOME
  if not home or home == "" then
    home = vim.fn.expand("~/.gentle-shell/agent")
  else
    home = vim.fn.expand(home)
  end
  return home .. "/models.json"
end

local function build_cli_cmd(extra_args)
  local cmd = { get_binary() }
  local ok, pi_config = pcall(require, "pi.config")
  if ok then
    local cfg = pi_config.get()
    if cfg.provider and cfg.provider ~= "" then
      table.insert(cmd, "--provider")
      table.insert(cmd, cfg.provider)
    end
    if cfg.model and cfg.model ~= "" then
      table.insert(cmd, "--model")
      table.insert(cmd, cfg.model)
    end
    if cfg.thinking and cfg.thinking ~= "" then
      table.insert(cmd, "--thinking")
      table.insert(cmd, cfg.thinking)
    end
  end
  if extra_args then
    vim.list_extend(cmd, extra_args)
  end
  return cmd
end

local function make_terminal_win_opts(title)
  return {
    position = "float",
    border = "rounded",
    width = 0.86,
    height = 0.84,
    title = title and (" 󰚩 " .. title .. " ") or " 󰚩 Gentle Shell ",
    title_pos = "center",
    footer = " Gentle Shell · Gentleman-Cute ",
    footer_pos = "right",
    wo = {
      winhighlight = PINK_WINHIGHLIGHT,
    },
  }
end

local function open_terminal(cmd, title, toggle)
  apply_pink_highlights()
  local ok_snacks, snacks = pcall(require, "snacks")
  if ok_snacks and snacks.terminal then
    local win_opts = make_terminal_win_opts(title)
    if toggle then
      snacks.terminal.toggle(cmd, { win = win_opts })
    else
      snacks.terminal(cmd, { win = win_opts })
    end
    return
  end

  vim.cmd("botright split")
  local win = vim.api.nvim_get_current_win()
  vim.wo[win].winhighlight = PINK_WINHIGHLIGHT
  vim.fn.termopen(cmd)
  vim.cmd("startinsert")
end

local function pink_input(opts, on_submit)
  apply_pink_highlights()
  local width = math.min(76, math.max(46, math.floor(vim.o.columns * 0.55)))
  local height = 4
  local row = math.max(1, math.floor((vim.o.lines - height) / 2) - 2)
  local col = math.floor((vim.o.columns - width) / 2)

  local buf = vim.api.nvim_create_buf(false, true)
  vim.bo[buf].buftype = "nofile"
  vim.bo[buf].bufhidden = "wipe"
  vim.bo[buf].swapfile = false
  vim.bo[buf].filetype = "markdown"

  local title = opts.title or "Gentle Shell"
  local win = vim.api.nvim_open_win(buf, true, {
    relative = "editor",
    width = width,
    height = height,
    row = row,
    col = col,
    style = "minimal",
    border = "rounded",
    title = " 󰚩 " .. title .. " ",
    title_pos = "center",
    footer = " <Enter> enviar · <C-j> nueva línea · <Esc> cancelar ",
    footer_pos = "center",
  })

  vim.wo[win].wrap = true
  vim.wo[win].linebreak = true
  vim.wo[win].cursorline = true
  vim.wo[win].winhighlight = PINK_WINHIGHLIGHT

  local closed = false
  local function close_win()
    if closed then
      return
    end
    closed = true
    vim.cmd("stopinsert")
    if vim.api.nvim_win_is_valid(win) then
      pcall(vim.api.nvim_win_close, win, true)
    end
  end

  local function submit()
    if closed then
      return
    end
    local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
    local text = vim.trim(table.concat(lines, "\n"))
    close_win()
    if text ~= "" then
      on_submit(text)
    end
  end

  vim.keymap.set({ "i", "n" }, "<CR>", submit, { buffer = buf, nowait = true })
  vim.keymap.set("i", "<C-j>", "<CR>", { buffer = buf, nowait = true })
  vim.keymap.set({ "i", "n" }, "<C-c>", close_win, { buffer = buf, nowait = true })
  vim.keymap.set("n", "<Esc>", close_win, { buffer = buf, nowait = true })
  vim.keymap.set("n", "q", close_win, { buffer = buf, nowait = true })

  vim.cmd("startinsert")
end

local function toggle_gentle_shell_tui()
  open_terminal(build_cli_cmd(), "Gentle Shell", true)
end

local function resume_session()
  open_terminal(build_cli_cmd({ "--resume" }), "Reanudar sesión", false)
end

local function continue_last_session()
  open_terminal(build_cli_cmd({ "--continue" }), "Continuar última sesión", false)
end

local function ask_buffer_pink()
  local pi = require("pi")
  local context = require("pi.context")
  local cfg = require("pi.config").get()
  local bufnr = vim.api.nvim_get_current_buf()
  if not context.buffer_is_file_backed(bufnr) then
    vim.notify("Gentle Shell requiere un buffer asociado a un archivo", vim.log.levels.ERROR)
    return
  end

  local filename = vim.fn.fnamemodify(vim.api.nvim_buf_get_name(bufnr), ":t")
  pink_input({ title = "Preguntar (" .. filename .. ")" }, function(prompt)
    pi.run({
      message = prompt,
      bufnr = bufnr,
      build_context = function()
        return context.get_buffer_context(bufnr, cfg)
      end,
    })
  end)
end

local function send_selection_prompt(target)
  local pi = require("pi")
  local context = require("pi.context")
  local cfg = require("pi.config").get()
  local bufnr = vim.api.nvim_get_current_buf()
  if not context.buffer_is_file_backed(bufnr) then
    vim.notify("Gentle Shell requiere un buffer asociado a un archivo", vim.log.levels.ERROR)
    return
  end

  local range = context.get_visual_selection_range()
  vim.api.nvim_feedkeys(vim.api.nvim_replace_termcodes("<Esc>", true, false, true), "n", false)

  local filename = vim.fn.fnamemodify(vim.api.nvim_buf_get_name(bufnr), ":t")
  local range_label = range and string.format("%s L%d:%d", filename, range.start, range["end"]) or filename
  local suffix = target == "tui" and " · TUI" or " · inline"

  pink_input({ title = "Selección (" .. range_label .. ")" .. suffix }, function(prompt)
    if target == "tui" then
      local visual_ctx = context.get_visual_context(bufnr, cfg, range)
      local full_message = prompt .. "\n\nContexto:\n" .. visual_ctx
      open_terminal(build_cli_cmd({ "--", full_message }), "Gentle Shell · " .. range_label, false)
    else
      pi.run({
        message = prompt,
        bufnr = bufnr,
        build_context = function()
          return context.get_visual_context(bufnr, cfg, range)
        end,
      })
    end
  end)
end

local function parse_list_models(stdout)
  local entries = {}
  for line in (stdout or ""):gmatch("[^\r\n]+") do
    local trimmed = vim.trim(line)
    if trimmed ~= "" then
      local provider, model, ctx, max_out, thinking, images =
        trimmed:match("^(%S+)%s+(%S+)%s+(%S+)%s+(%S+)%s+(%S+)%s+(%S+)")
      if not provider then
        provider, model = trimmed:match("^(%S+)%s+(%S+)")
      end
      if provider and model and not (provider == "provider" and model == "model") then
        table.insert(entries, {
          provider = provider,
          model = model,
          context = ctx,
          max_out = max_out,
          thinking = thinking,
          images = images,
        })
      end
    end
  end
  return entries
end

local function select_model()
  local bin = get_binary()
  vim.notify("Gentle Shell: cargando modelos disponibles...", vim.log.levels.INFO)

  vim.system({ bin, "--list-models" }, { text = true }, vim.schedule_wrap(function(res)
    if res.code ~= 0 then
      local err = vim.trim((res.stderr or "") .. "\n" .. (res.stdout or ""))
      vim.notify("Gentle Shell: error al listar modelos: " .. err, vim.log.levels.ERROR)
      return
    end

    local models = parse_list_models(res.stdout)
    if #models == 0 then
      vim.notify("Gentle Shell: no se encontraron modelos disponibles", vim.log.levels.WARN)
      return
    end

    local cfg = require("pi.config").get()
    local items = {
      {
        label = "(Default de gentle-shell)",
        provider = nil,
        model = nil,
      },
    }

    for _, entry in ipairs(models) do
      local active = (cfg.provider == entry.provider and cfg.model == entry.model) and " [activo]" or ""
      local meta = {}
      if entry.context then
        table.insert(meta, "ctx:" .. entry.context)
      end
      if entry.thinking then
        table.insert(meta, "think:" .. entry.thinking)
      end
      if entry.images then
        table.insert(meta, "img:" .. entry.images)
      end
      local suffix = #meta > 0 and (" (" .. table.concat(meta, ", ") .. ")") or ""
      table.insert(items, {
        label = string.format("[%s] %s%s%s", entry.provider, entry.model, suffix, active),
        provider = entry.provider,
        model = entry.model,
      })
    end

    vim.ui.select(items, {
      prompt = "Modelo de IA (Gentle Shell):",
      format_item = function(item)
        return item.label
      end,
    }, function(choice)
      if not choice then
        return
      end
      cfg.provider = choice.provider
      cfg.model = choice.model
      if choice.provider and choice.model then
        vim.notify(
          string.format("Gentle Shell: modelo activo -> %s/%s", choice.provider, choice.model),
          vim.log.levels.INFO
        )
      else
        vim.notify("Gentle Shell: usando modelo por defecto de gentle-shell", vim.log.levels.INFO)
      end
    end)
  end))
end

local function select_thinking()
  local cfg = require("pi.config").get()
  local levels = { "off", "minimal", "low", "medium", "high", "xhigh" }
  vim.ui.select(levels, {
    prompt = "Nivel de thinking (actual: " .. tostring(cfg.thinking or "off") .. "):",
  }, function(choice)
    if not choice then
      return
    end
    cfg.thinking = choice
    vim.notify("Gentle Shell: thinking -> " .. choice, vim.log.levels.INFO)
  end)
end

local function is_array(tbl)
  local count = 0
  for k, _ in pairs(tbl) do
    if type(k) ~= "number" or k < 1 or math.floor(k) ~= k then
      return false
    end
    count = count + 1
  end
  return count == #tbl
end

local function encode_json_pretty(val, indent)
  indent = indent or 0
  local t = type(val)
  if t ~= "table" then
    return vim.json.encode(val)
  end

  if is_array(val) then
    if #val == 0 then
      return "[]"
    end
    local pad = string.rep("  ", indent + 1)
    local close_pad = string.rep("  ", indent)
    local parts = {}
    for _, item in ipairs(val) do
      table.insert(parts, pad .. encode_json_pretty(item, indent + 1))
    end
    return "[\n" .. table.concat(parts, ",\n") .. "\n" .. close_pad .. "]"
  end

  local keys = vim.tbl_keys(val)
  table.sort(keys, function(a, b)
    if a == "$schema" then
      return true
    end
    if b == "$schema" then
      return false
    end
    return tostring(a) < tostring(b)
  end)

  if #keys == 0 then
    return "{}"
  end

  local pad = string.rep("  ", indent + 1)
  local close_pad = string.rep("  ", indent)
  local parts = {}
  for _, k in ipairs(keys) do
    table.insert(
      parts,
      string.format("%s%s: %s", pad, vim.json.encode(tostring(k)), encode_json_pretty(val[k], indent + 1))
    )
  end
  return "{\n" .. table.concat(parts, ",\n") .. "\n" .. close_pad .. "}"
end

local function read_models_json(path)
  if vim.fn.filereadable(path) == 0 then
    return {
      ["$schema"] = "https://pi.dev/schemas/models.schema.json",
      providers = {},
    }, nil
  end

  local lines = vim.fn.readfile(path)
  local raw = table.concat(lines, "\n")
  if vim.trim(raw) == "" then
    return {
      ["$schema"] = "https://pi.dev/schemas/models.schema.json",
      providers = {},
    }, nil
  end

  local ok, decoded = pcall(vim.json.decode, raw)
  if not ok or type(decoded) ~= "table" then
    return nil, "El archivo models.json existente no contiene JSON válido: " .. path
  end

  decoded["$schema"] = decoded["$schema"] or "https://pi.dev/schemas/models.schema.json"
  decoded.providers = type(decoded.providers) == "table" and decoded.providers or {}
  return decoded, nil
end

local function write_models_json(path, data)
  vim.fn.mkdir(vim.fn.fnamemodify(path, ":h"), "p")
  local encoded = encode_json_pretty(data, 0)
  vim.fn.writefile(vim.split(encoded, "\n", { plain = true }), path)
end

local function run_auth_login()
  local builtin_providers = {
    "anthropic",
    "openai",
    "google",
    "openrouter",
    "github-copilot",
    "groq",
    "mistral",
    "xai",
    "deepseek",
    "Otro (escribir ID)",
  }

  vim.ui.select(builtin_providers, {
    prompt = "Proveedor integrado a autenticar:",
  }, function(provider_choice)
    if not provider_choice then
      return
    end

    local function pick_auth_mode(provider_id)
      provider_id = vim.trim(provider_id or "")
      if provider_id == "" then
        return
      end

      vim.ui.select({
        { label = "Login con cuenta / navegador (OAuth)", api_key = false },
        { label = "Guardar API key (--api-key)", api_key = true },
      }, {
        prompt = "Método de autenticación para " .. provider_id .. ":",
        format_item = function(item)
          return item.label
        end,
      }, function(mode_choice)
        if not mode_choice then
          return
        end
        local cmd = { get_binary(), "auth", "login", provider_id }
        if mode_choice.api_key then
          table.insert(cmd, "--api-key")
        end
        open_terminal(cmd, "Auth: " .. provider_id, false)
      end)
    end

    if provider_choice == "Otro (escribir ID)" then
      vim.ui.input({ prompt = "ID del proveedor (ej: amazon-bedrock): " }, pick_auth_mode)
    else
      pick_auth_mode(provider_choice)
    end
  end)
end

local function add_custom_provider_model()
  local models_path = get_models_json_path()
  local data, read_err = read_models_json(models_path)
  if not data then
    vim.notify("Gentle Shell: " .. read_err, vim.log.levels.ERROR)
    return
  end

  vim.ui.input({ prompt = "ID del proveedor (ej: ollama, lmstudio, openrouter-proxy): " }, function(provider_id)
    provider_id = vim.trim(provider_id or "")
    if provider_id == "" then
      return
    end

    local existing_provider = type(data.providers[provider_id]) == "table" and data.providers[provider_id] or {}
    local default_url = existing_provider.baseUrl or "http://localhost:11434/v1"

    vim.ui.input({ prompt = "Base URL del endpoint: ", default = default_url }, function(base_url)
      base_url = vim.trim(base_url or "")
      if base_url == "" then
        return
      end

      local apis = {
        "openai-completions",
        "openai-responses",
        "anthropic-messages",
        "google-generative-ai",
      }
      vim.ui.select(apis, {
        prompt = "Protocolo / API del proveedor:",
      }, function(api_type)
        if not api_type then
          return
        end

        vim.ui.input({
          prompt = "API key (literal, $ENV_VAR, !comando, o ej. 'ollama'): ",
          default = existing_provider.apiKey or "",
        }, function(api_key)
          if api_key == nil then
            return
          end
          api_key = vim.trim(api_key)

          vim.ui.input({ prompt = "ID del modelo a agregar (ej: qwen2.5-coder:7b): " }, function(model_id)
            model_id = vim.trim(model_id or "")
            if model_id == "" then
              return
            end

            vim.ui.select({
              { label = "Sin reasoning / thinking", value = false },
              { label = "Con reasoning / thinking", value = true },
            }, {
              prompt = "¿El modelo soporta reasoning?",
              format_item = function(item)
                return item.label
              end,
            }, function(reasoning_choice)
              if not reasoning_choice then
                return
              end

              existing_provider.baseUrl = base_url
              existing_provider.api = api_type
              if api_key ~= "" then
                existing_provider.apiKey = api_key
              end

              existing_provider.models = type(existing_provider.models) == "table" and existing_provider.models or {}
              local updated = false
              for _, m in ipairs(existing_provider.models) do
                if type(m) == "table" and m.id == model_id then
                  m.reasoning = reasoning_choice.value
                  updated = true
                  break
                end
              end
              if not updated then
                table.insert(existing_provider.models, {
                  id = model_id,
                  reasoning = reasoning_choice.value,
                })
              end

              data.providers[provider_id] = existing_provider
              write_models_json(models_path, data)

              local cfg = require("pi.config").get()
              cfg.provider = provider_id
              cfg.model = model_id

              vim.notify(
                string.format("Gentle Shell: agregado %s/%s en %s (activado en pi.nvim)", provider_id, model_id, models_path),
                vim.log.levels.INFO
              )
            end)
          end)
        end)
      end)
    end)
  end)
end

local function open_models_json()
  local models_path = get_models_json_path()
  if vim.fn.filereadable(models_path) == 0 then
    local data = {
      ["$schema"] = "https://pi.dev/schemas/models.schema.json",
      providers = {
        ollama = {
          baseUrl = "http://localhost:11434/v1",
          api = "openai-completions",
          apiKey = "ollama",
          models = {
            { id = "qwen2.5-coder:7b", reasoning = false },
          },
        },
      },
    }
    write_models_json(models_path, data)
  end
  vim.cmd.edit(vim.fn.fnameescape(models_path))
end

local function manage_external_providers()
  vim.ui.select({
    {
      id = "auth",
      label = "Autenticar proveedor integrado (gentle-shell auth login)",
    },
    {
      id = "custom",
      label = "Agregar proveedor/modelo compatible (Ollama, LM Studio, proxy...)",
    },
    {
      id = "edit",
      label = "Abrir models.json para editar manualmente",
    },
  }, {
    prompt = "Proveedores y modelos externos (Gentle Shell):",
    format_item = function(item)
      return item.label
    end,
  }, function(choice)
    if not choice then
      return
    end
    if choice.id == "auth" then
      run_auth_login()
    elseif choice.id == "custom" then
      add_custom_provider_model()
    elseif choice.id == "edit" then
      open_models_json()
    end
  end)
end

return {
  {
    "folke/which-key.nvim",
    optional = true,
    opts = function(_, opts)
      opts.spec = opts.spec or {}
      table.insert(opts.spec, {
        "<leader>as",
        group = "Gentle Shell (Pi)",
        icon = { icon = "󰚩 ", hl = "GentleShellIcon" },
        mode = { "n", "x" },
      })
    end,
  },
  {
    "pablopunk/pi.nvim",
    cmd = { "PiAsk", "PiAskSelection", "PiCancel", "PiToggleSession", "PiLog" },
    opts = {
      binary = "gentle-shell",
      thinking = "off",
      skills = true,
      extensions = true,
      session = true,
      context = {
        diagnostics = {
          enabled = true,
        },
      },
    },
    config = function(_, opts)
      setup_pink_theme()
      require("pi").setup(opts)
    end,
    keys = {
      {
        "<leader>asa",
        ask_buffer_pink,
        desc = "Preguntar a Gentle Shell (buffer)",
        mode = "n",
      },
      {
        "<leader>asa",
        function()
          send_selection_prompt("inline")
        end,
        desc = "Enviar selección + prompt (inline)",
        mode = "x",
      },
      {
        "<leader>ass",
        function()
          send_selection_prompt("inline")
        end,
        desc = "Enviar selección + prompt (inline)",
        mode = "x",
      },
      {
        "<leader>asv",
        function()
          send_selection_prompt("tui")
        end,
        desc = "Enviar selección + prompt (TUI)",
        mode = "x",
      },
      {
        "<leader>ast",
        toggle_gentle_shell_tui,
        desc = "Alternar terminal Gentle Shell",
        mode = { "n", "t" },
      },
      {
        "<leader>asr",
        resume_session,
        desc = "Reanudar sesión (selector)",
        mode = "n",
      },
      {
        "<leader>asR",
        continue_last_session,
        desc = "Continuar última sesión",
        mode = "n",
      },
      {
        "<leader>asm",
        select_model,
        desc = "Cambiar modelo de IA (Gentle Shell)",
        mode = "n",
      },
      {
        "<leader>asp",
        manage_external_providers,
        desc = "Agregar proveedor / modelos externos",
        mode = "n",
      },
      {
        "<leader>ash",
        select_thinking,
        desc = "Cambiar nivel de thinking",
        mode = "n",
      },
      {
        "<leader>asc",
        function()
          require("pi").cancel()
        end,
        desc = "Cancelar petición Gentle Shell",
        mode = "n",
      },
      {
        "<leader>asS",
        function()
          require("pi").toggle_session()
        end,
        desc = "Alternar guardado de sesión",
        mode = "n",
      },
      {
        "<leader>asl",
        function()
          require("pi").show_log()
        end,
        desc = "Ver log de Gentle Shell",
        mode = "n",
      },
    },
  },
}
