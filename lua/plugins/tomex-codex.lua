--- Este apartado sera meramente de lo que este
--- relacionado a lo que es una IDE y la programacion

return {
  -- 1. MULTICURSOR (Estilo VS Code / Sublime Text)
  {
    "mg979/vim-visual-multi",
    branch = "master",
  },

  -- 2. SMEAR CURSOR (Efecto estela/animación suave del cursor estilo Neovide)
  {
    "sphamba/smear-cursor.nvim",
    event = "VeryLazy",
    opts = {
      smear_between_buffers = true,
      smear_between_neighbor_lines = true,
      scroll_buffer_space = true,
      legacy_computing_symbols_support = false, -- Pon true si tu fuente soporta símbolos legacy
    },
  },

  -- 3. HTML / WEB: Auto-cierra y renombra etiquetas (<div> -> <span> cambia ambas)
  {
    "windwp/nvim-ts-autotag",
    event = { "BufReadPre", "BufNewFile" },
    opts = {},
  },

  -- 4. HTML / EMMET: Envuelve o expande abreviaciones (ej: div.card>ul>li*3)
  {
    "olrtg/nvim-emmet",
    ft = { "html", "css", "javascriptreact", "typescriptreact", "vue", "svelte" },
    config = function()
      vim.keymap.set({ "n", "v" }, "<leader>xe", require("nvim-emmet").wrap_with_abbreviation, {
        desc = "Envolver con Emmet",
      })
    end,
  },

  -- 5. COLORES INLINE EN HTML/CSS/TAILWIND (#ff5500, rgb(), etc.)
  {
    "brenoprata10/nvim-highlight-colors",
    event = "BufReadPre",
    opts = {
      render = "background", -- Opciones: "background", "foreground", "virtual"
      enable_tailwind = true,
    },
  },

  -- 6. CIERRE AUTOMÁTICO DE PARÉNTESIS, LLAVES Y COMILLAS (), {}, "", ''
  {
    "windwp/nvim-autopairs",
    event = "InsertEnter",
    opts = {},
  },

  -- 7. SERVIDORES LSP (El "cerebro" que entiende HTML, CSS, JS, Lua, etc.)
  {
    "mason-org/mason-lspconfig.nvim",
    dependencies = {
      { "mason-org/mason.nvim", opts = {} },
      "neovim/nvim-lspconfig",
    },
    opts = {
      -- Se instalan y activan automáticamente (Neovim 0.11+)
      ensure_installed = {
        "html", -- HTML
        "cssls", -- CSS
        "emmet_language_server", -- Emmet (expande abreviaciones al autocompletar)
        "ts_ls", -- JavaScript / TypeScript
        "lua_ls", -- Lua (para tu config de Neovim)
      },
    },
  },

  -- 8. AUTOCOMPLETADO Y SUGERENCIAS DE CÓDIGO (blink.cmp + snippets)
  {
    "saghen/blink.cmp",
    version = "1.*", -- Descarga binario precompilado (rápido, sin compilar Rust)
    dependencies = {
      "rafamadriz/friendly-snippets", -- Cientos de snippets para HTML, CSS, JS, Python, etc.
    },
    ---@module 'blink.cmp'
    ---@type blink.cmp.Config
    opts = {
      -- "super-tab": Tab acepta/navega, Enter hace salto normal (puedes usar "enter" si prefieres Enter)
      keymap = { preset = "super-tab" },
      appearance = {
        nerd_font_variant = "mono",
      },
      completion = {
        -- Muestra la documentación de la función/etiqueta automáticamente
        documentation = { auto_show = true, auto_show_delay_ms = 200 },
        -- Muestra sugerencia "fantasma" inline mientras escribes
        ghost_text = { enabled = true },
      },
      -- Muestra los parámetros de la función mientras escribes dentro de ()
      signature = { enabled = true },
      sources = {
        default = { "lsp", "path", "snippets", "buffer" },
      },
    },
  },

  -- 9. MENSAJES DE ERROR Y SUGERENCIAS BONITAS EN LÍNEA
  {
    "rachartier/tiny-inline-diagnostic.nvim",
    event = "VeryLazy",
    priority = 1000,
    config = function()
      require("tiny-inline-diagnostic").setup()
      vim.diagnostic.config({ virtual_text = false }) -- Evita duplicar mensajes
    end,
  },

  -- 10. SUGERENCIA DE ATAJOS (Ventana de ayuda al presionar Espacio / <leader>)
  {
    "folke/which-key.nvim",
    event = "VeryLazy",
    opts = {
      spec = {
        -- group IA
        { "<leader>a", group = "AI/Asistente", icon = "", mode = { "n", "x" } },
        { "<leader>ao", group = "OpenCode", icon = "󱜚 ", mode = { "n", "x" } },
        { "<leader>ag", group = "Antigravity (ACP)", icon = "✨", mode = { "n", "x" } },
        -- group Markdown / Documentos
        { "<leader>m", group = "Markdown/Documentos", icon = "", mode = { "n", "x" } },
      },
    },
    optional = true,
  },
  -- Herramineta de IA OpenCode
  {
    "nickjvandyke/opencode.nvim",
    dependencies = {
      -- LazyVim ya incluye snacks.nvim, esto asegura que esté disponible
      { "folke/snacks.nvim" },
    },
    config = function()
      ---@type opencode.Opts
      vim.g.opencode_opts = {
        -- Podés dejarlo vacío para usar los valores por defecto con snacks.nvim
      }

      -- Necesario para que Neovim recargue automáticamente los archivos editados por OpenCode
      vim.opt.autoread = true

      local opencode = require("opencode")

      -- Atajos principales (se integran con which-key bajo <leader>a)
      vim.keymap.set({ "n", "t" }, "<leader>aoo", function()
        opencode.toggle()
      end, { desc = "Alternar terminal OpenCode" })

      vim.keymap.set({ "n", "x" }, "<leader>aoa", function()
        opencode.ask("@this: ")
      end, { desc = "Preguntar a OpenCode (con contexto)" })

      vim.keymap.set({ "n", "x" }, "<leader>aos", function()
        opencode.select()
      end, { desc = "Menú de acciones / prompts OpenCode" })

      vim.keymap.set("n", "<leader>aob", function()
        opencode.ask("@buffer: ")
      end, { desc = "Preguntar sobre el archivo actual" })
    end,
  },
  -- Antigravity CLI mediante ACP (oficial)
  {
    "carlos-algms/agentic.nvim",
    keys = {
      {
        "<leader>ag",
        function()
          require("agentic").toggle()
        end,
        desc = "Alternar chat Antigravity",
        mode = { "n", "v", "i" },
      },
      {
        "<leader>aga",
        function()
          require("agentic").add_selection_or_file_to_context()
        end,
        desc = "Añadir archivo/selección a Antigravity",
        mode = { "n", "v" },
      },
      {
        "<leader>ags",
        function()
          require("agentic").add_selection()
        end,
        desc = "Enviar selección a Antigravity",
        mode = "v",
      },
      {
        "<leader>agn",
        function()
          require("agentic").new_session()
        end,
        desc = "Nueva sesión de Antigravity",
        mode = { "n", "v", "i" },
      },
      {
        "<leader>agr",
        function()
          require("agentic").restore_session()
        end,
        desc = "Restaurar sesión de Antigravity",
        mode = { "n", "v", "i" },
      },
      {
        "<leader>agp",
        function()
          require("agentic").switch_provider()
        end,
        desc = "Cambiar proveedor ACP",
        mode = "n",
      },
    },
    opts = {
      provider = "antigravity-acp",
      acp_providers = {
        ["antigravity-acp"] = {
          name = "Antigravity ACP",
          command = "agy",
          args = { "acp" },
        },
      },
    },
  },
  {
    "mrcjkb/rustaceanvim",
    -- To avoid being surprised by breaking changes,
    -- I recommend you set a version range
    version = "^9",
    -- This plugin implements proper lazy-loading (see :h lua-plugin-lazy).
    -- No need for lazy.nvim to lazy-load it.
    lazy = false,
  },
}
