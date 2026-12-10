--- Este Apartado se tomara todo lo que es viusal
--- Todo lo que modifique al menu principal excepto las opciones

return {

  "ricardo-rod/colorscheme-transparency.nvim",
  lazy = false,
  priority = 1000,
  opts = {
    use_persistence = false,
    default_main = true,
    default_floats = true,
  },
  --- Writing chinese: IME nativo de Neovim (no usa fcitx/ibus ni el teclado del sistema,
  --- asi que escribir en español/ingles sigue funcionando normal cuando esta apagado).
  {
    "ZSaberLv0/ZFVimIM",
    -- Se carga al inicio: asi los atajos de modo normal (<leader>Nch) existen
    -- desde el arranque y se evita la carrera del primer InsertEnter.
    lazy = false,
    dependencies = {
      -- Diccionario pinyin base (caracteres sueltos) y motor de tareas async.
      "ZSaberLv0/ZFVimIM_pinyin_base",
      "ZSaberLv0/ZFVimJob",
    },
    init = function()
      -- 0 = no crear los atajos internos `;;` / `;:` del plugin.
      -- Los definimos nosotros abajo con las funciones reales, porque los
      -- <Plug>ZFVimIM_toggle / <Plug>ZFVimIM_next NO existen en este plugin.
      vim.g.ZFVimIM_keymap = 0

      -- Ajustes de rendimiento (menos trabajo por pulsacion).
      vim.g.ZFVimIM_showKeyHint = 0
      vim.g.ZFVimIM_matchLimit = 200
      vim.g.ZFVimIM_predictLimit = 50
      vim.g.ZFVimIM_crossDbLimit = 0
      -- Necesario para que `nihao` -> `你好` (palabras de varias silabas).
      vim.g.ZFVimIM_sentence = 1

      -- Modo rapido: 0 = apagado; N = usar siempre el candidato de la fila N.
      vim.g.zfvim_fast_pick = 0
    end,
    config = function()
      -- ========================================================
      -- Modo rapido: chino SIN menu flotante
      -- Se elige un rango fijo N y al tipear pinyin + <Espacio> se
      -- inserta directo ese candidato, sin abrir el popup.
      -- ========================================================
      local fast_bufs = {}

      local function db_ready()
        if #(vim.g.ZFVimIM_db or {}) == 0 then
          local saved = vim.g.ZFVimIM_cloudInitMode
          vim.g.ZFVimIM_cloudInitMode = "forceSync"
          vim.fn.ZFVimIME_init()
          vim.g.ZFVimIM_cloudInitMode = saved
        end
      end

      -- Toma el pinyin antes del cursor, pide los candidatos una sola vez
      -- y reemplaza el pinyin por el candidato de la fila N.
      local function fast_commit(sep)
        local pick = tonumber(vim.g.zfvim_fast_pick) or 0
        if pick <= 0 then
          return sep
        end
        local line = vim.api.nvim_get_current_line()
        local before = line:sub(1, vim.fn.col(".") - 1)
        local pinyin = before:match("([a-z]+)$")
        if not pinyin then
          return sep
        end
        local ok, items = pcall(vim.fn.ZFVimIM_complete, pinyin)
        if not ok or type(items) ~= "table" or #items == 0 then
          return sep
        end
        local word = items[math.min(pick, #items)].word
        if not word or word == "" then
          return sep
        end
        -- 0x08 = <BS> en modo insertar (borra el pinyin tipeado).
        local bs = string.char(8)
        -- Borra el pinyin y escribe el candidato; el separador se consume.
        return string.rep(bs, #pinyin) .. word
      end

      -- El commit con <Espacio> se instala por buffer SOLO mientras el modo
      -- rapido esta activo, para no pisar el espacio del IME normal (lmap).
      local function ensure_fast_map(buf)
        if fast_bufs[buf] then
          return
        end
        fast_bufs[buf] = true
        vim.keymap.set("i", "<Space>", function()
          return fast_commit(" ")
        end, { buffer = buf, expr = true, silent = true, desc = "Chino rapido: confirmar fila N" })
      end

      local function remove_fast_maps()
        for buf in pairs(fast_bufs) do
          pcall(vim.keymap.del, "i", "<Space>", { buffer = buf })
        end
        fast_bufs = {}
      end

      local function fast_off()
        vim.g.zfvim_fast_pick = 0
        remove_fast_maps()
      end

      local function set_fast(n)
        db_ready()
        -- Modo rapido y el IME normal son excluyentes.
        if vim.fn.ZFVimIME_started() == 1 then
          vim.fn.ZFVimIME_keymap_toggle_n()
        end
        vim.o.iminsert = 0
        vim.g.zfvim_fast_pick = n
        ensure_fast_map(vim.api.nvim_get_current_buf())
        vim.notify(("Chino rapido: opcion %d (pinyin + espacio)"):format(n))
      end

      -- Si el modo rapido esta activo y cambias de buffer, habilita el
      -- commit con espacio tambien ahi.
      vim.api.nvim_create_autocmd("BufEnter", {
        callback = function()
          if (tonumber(vim.g.zfvim_fast_pick) or 0) > 0 then
            ensure_fast_map(vim.api.nvim_get_current_buf())
          end
        end,
      })

      -- ========================================================
      -- Modo normal: <leader>Nch activa el modo rapido con rango N
      -- ========================================================
      for _, d in ipairs({ "1", "2", "3", "4", "5", "6", "7", "8", "9", "0" }) do
        local n = (d == "0") and 10 or tonumber(d)
        vim.keymap.set("n", "<leader>" .. d .. "ch", function()
          set_fast(n)
        end, { silent = true, desc = "Chino rapido: opcion " .. n .. " sin menu" })
      end

      -- <leader>ch en normal: si el modo rapido esta activo lo apaga;
      -- si no, alterna el IME normal (con menu de 5 candidatos).
      vim.keymap.set("n", "<leader>ch", function()
        if (tonumber(vim.g.zfvim_fast_pick) or 0) > 0 then
          fast_off()
        else
          vim.fn.ZFVimIME_keymap_toggle_n()
        end
      end, { silent = true, desc = "Alternar escritura china (IME)" })

      -- ========================================================
      -- IME normal (con menu flotante)
      -- ========================================================
      -- Toggle DENTRO de insertar usando `;;`; si el modo rapido esta
      -- activo, `;;` lo apaga en vez de encender el IME normal.
      vim.keymap.set("i", ";;", function()
        if (tonumber(vim.g.zfvim_fast_pick) or 0) > 0 then
          fast_off()
          return ""
        end
        return vim.fn.ZFVimIME_keymap_toggle_i()
      end, { expr = true, silent = true, desc = "Alternar chino / modo rapido" })

      -- `;:` rota entre los diccionarios disponibles (aqui solo pinyin base).
      vim.keymap.set("i", ";:", function()
        return vim.fn.ZFVimIME_keymap_next_i()
      end, { expr = true, silent = true, desc = "Siguiente diccionario" })

      -- PANEL FLOTANTE: mostrar 5 candidatos por pagina (etiquetas 1-5).
      -- El plugin trae `pumheight=10` hardcodeado en ZFVimIM_IME.vim; lo
      -- parcheamos a 5 en s:vimrcSetup y s:popupMenuList. No tocamos el
      -- pumheight global para no afectar blink.cmp ni otros completadores.
      --
      -- Estado de la pagina actual: 0 = candidatos 1-5, 1 = candidatos 6-10.
      local zfvim_page = 0
      local aug = vim.api.nvim_create_augroup("zfvimim_page_toggle", { clear = true })
      local function reset_zfvim_page()
        zfvim_page = 0
      end
      -- Al escribir otra letra el plugin resetea su pagina a 0: sincronizamos.
      vim.api.nvim_create_autocmd("User", {
        group = aug,
        pattern = "ZFVimIM_event_OnUpdate",
        callback = reset_zfvim_page,
      })
      -- Al salir de insertar o apagar el IME, volvemos a la primera pagina.
      vim.api.nvim_create_autocmd("InsertLeave", { group = aug, callback = reset_zfvim_page })
      vim.api.nvim_create_autocmd("User", {
        group = aug,
        pattern = "ZFVimIM_event_OnStop",
        callback = reset_zfvim_page,
      })

      -- 5 candidatos por pagina SIN parchear el plugin: el plugin fija
      -- pumheight=10 en s:vimrcSetup y s:popupMenuList; lo forzamos a 5
      -- al iniciar el IME y tras cada actualizacion del menu. El plugin
      -- guarda/restaura pumheight en s:vimrcSave/s:vimrcRestore, asi que
      -- al apagar el IME vuelve tu valor original.
      vim.api.nvim_create_autocmd("User", {
        group = aug,
        pattern = "ZFVimIM_event_OnEnable",
        callback = function()
          vim.o.pumheight = 5
        end,
      })
      vim.api.nvim_create_autocmd("User", {
        group = aug,
        pattern = "ZFVimIM_event_OnUpdateOmni",
        callback = function()
          vim.o.pumheight = 5
        end,
      })

      -- Ctrl+Alt+Espacio: alterna pagina 1 (1-5) <-> pagina 2 (6-10).
      -- Solo actua si el panel de candidatos (popup) esta abierto.
      vim.keymap.set("i", "<C-A-Space>", function()
        if vim.fn.pumvisible() == 0 then
          return
        end
        if zfvim_page == 0 then
          vim.fn.ZFVimIME_pageDown("") -- avanza a la pagina 2
          zfvim_page = 1
        else
          vim.fn.ZFVimIME_pageUp("") -- vuelve a la pagina 1
          zfvim_page = 0
        end
      end, { silent = true, desc = "Ver otros candidatos chinos (pag. 2)" })

      -- FILTRO UNICO estilo `1z=`: `1ch`, `2ch`, ... insertan directamente
      -- el candidato de esa fila del panel actual (1..9 y 0 = decimo).
      -- Solo actua en modo insertar con el panel abierto (pumvisible),
      -- igual que `1z=` toma la opcion N sin abrir nada mas.
      -- Con 5 candidatos por pagina las filas visibles son 1-5; para la
      -- otra tanda usa <C-A-Space> y volve a usar 1ch-5ch.
      for _, d in ipairs({ 1, 2, 3, 4, 5, 6, 7, 8, 9, 0 }) do
        local idx = (d == 0) and 10 or d
        vim.keymap.set("i", tostring(d) .. "ch", function()
          if vim.fn.pumvisible() == 1 then
            return vim.fn.ZFVimIME_label(idx)
          end
        end, { silent = true, desc = "Elegir candidato " .. idx .. " (estilo 1z=)" })
      end
    end,
  },
  -- Selector de colorschemes (<leader>uC): oculta los colores nativos de
  -- Neovim ($VIMRUNTIME/colors) y deja solo los que vienen de plugins.
  {
    "folke/snacks.nvim",
    opts = function(_, opts)
      opts.picker = opts.picker or {}
      opts.picker.sources = opts.picker.sources or {}
      local native = (vim.env.VIMRUNTIME or "") .. "/colors/"
      opts.picker.sources.colorschemes = vim.tbl_deep_extend("force", opts.picker.sources.colorschemes or {}, {
        transform = function(item)
          if item.file and vim.startswith(item.file, native) then
            return false
          end
          return item
        end,
      })
    end,
  },
  {
    "stevearc/oil.nvim",
    ---@module 'oil'
    ---@type oil.SetupOpts
    opts = {},
    -- Optional dependencies
    dependencies = { { "nvim-mini/mini.icons", opts = {} } },
    -- dependencies = { "nvim-tree/nvim-web-devicons" }, -- use if you prefer nvim-web-devicons
    -- Lazy loading is not recommended because it is very tricky to make it work correctly in all situations.
    lazy = false,
  },
}
