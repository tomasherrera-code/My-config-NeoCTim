---- Apartado para herramientas de texto
--- y relacionada a herramientas facultativas

return {
	-- 1. TREESITTER (Ahora incluye 'latex' y 'html' para detectar ecuaciones e imágenes)
	-- Nota: compilar el parser 'latex' suele requerir tener 'tree-sitter-cli' instalado en el sistema
	{
		"nvim-treesitter/nvim-treesitter",
		opts = {
			ensure_installed = { "markdown", "markdown_inline", "latex", "html" },
		},
	},
	{ "nvim-tree/nvim-web-devicons", lazy = true },

	-- 2. MARKDOWN CON ICONOS PERSONALIZABLES
	{
		"MeanderingProgrammer/render-markdown.nvim",
		ft = { "markdown" },
		dependencies = { "nvim-treesitter/nvim-treesitter", "nvim-tree/nvim-web-devicons" },
		keys = {
			{ "<leader>mr", "<cmd>RenderMarkdown toggle<cr>", desc = "Alternar vista Markdown" },
		},
		opts = {
			-- ⬇️ MODIFICA AQUÍ TODOS LOS ICONOS A TU GUSTO ⬇️
			-- (Puedes usar Nerd Fonts o emojis/caracteres normales como "★ ", "•", "✅")
			heading = {
				position = "inline", -- "inline" o "overlay"
				icons = { "󰲡 ", "󰲣 ", "󰲥 ", "󰲧 ", "󰲩 ", "󰲫 " }, -- H1 hasta H6
			},
			bullet = {
				icons = { "●", "○", "◆", "◇" }, -- Niveles de viñetas en listas
			},
			checkbox = {
				unchecked = { icon = "󰄱 " }, -- [ ]
				checked = { icon = "󰱒 " }, -- [x]
				custom = {
					todo = { raw = "[-]", rendered = "󰥔 ", highlight = "RenderMarkdownTodo" },
				},
			},
			quote = {
				icon = "▎", -- Icono para citas (>)
			},
			dash = {
				icon = "─", -- Carácter para separadores (---)
			},
			link = {
				image = "󰥶 ", -- Icono antes de imágenes ![](...)
				hyperlink = "󰌹 ", -- Icono antes de links [](...)
				email = "󰀓 ",
			},
		},
	},
	---Render LaTeX
	--------------{
	--------------	"techwizrd/render-latex.nvim",
	--------------	ft = "markdown",
	--------------	opts = {},
	--------------},

	-- 3. IMÁGENES (LOCALES + URLs) Y ECUACIONES LATEX GRÁFICAS DENTRO DE NEOVIM
	{
		"folke/snacks.nvim",
		priority = 1000,
		lazy = false,
		keys = {
			{
				"<leader>mi",
				function()
					Snacks.image.hover()
				end,
				ft = { "markdown", "latex" },
				desc = "Previsualizar imagen/fórmula flotante",
			},
		},
		---@type snacks.Config
		opts = {
			image = {
				enabled = true,
				doc = {
					enabled = true,
					inline = true, -- Muestra imágenes y fórmulas directamente dentro del texto
					float = true, -- Si 'inline = false', las muestra en ventana flotante al pasar el cursor
					max_width = 80,
					max_height = 40,
				},
				math = {
					enabled = true, -- Renderiza $...$ y $$...$$ en Markdown y LaTeX
					latex = {
						font_size = "Large", -- Opciones: "normalsize", "large", "Large", "LARGE"
					},
				},
			},
		},
	},
	---- Deshabilitar las reglas Puntuales de Markdown
	{
		"mfussenegger/nvim-lint",
		optional = true,
		opts = {
			linters = {
				markdownlint = {
					-- MD013 = largo de línea, MD033 = HTML inline, MD041 = empezar con H1
					args = { "--disable", "MD013", "MD033", "MD041", "--" },
				},
			},
		},
	},
	-- 4. TABLAS RÁPIDAS EN MARKDOWN
	{
		"SCJangra/table-nvim",
		ft = { "markdown" },
		dependencies = { "nvim-treesitter/nvim-treesitter" },
		opts = {},
	},

	-- 5. WORD (.docx / .doc)
	{
		"DaanHessen/nvim-docx",
		lazy = false,
		opts = {},
	},

	-- 6. HOJAS DE CÁLCULO (.csv / .tsv) Y VISOR EXCEL (.xlsx)
	{
		"hat0uma/csvview.nvim",
		ft = { "csv", "tsv" },
		cmd = { "CsvViewEnable", "CsvViewDisable", "CsvViewToggle" },
		keys = {
			{ "<leader>cv", "<cmd>CsvViewToggle display_mode=border<cr>", desc = "Vista tabla CSV" },
		},
		opts = {},
	},
	{
		"beargruug/xls-viewer.nvim",
		cmd = { "XlsViewer" },
		config = function()
			require("xls-viewer").setup()
		end,
	},
	--- 7 Editar y ver Diapositivas de Powerpoint
	{ "tjdevries/present.nvim" },

	--Pandoc-Pasar-markdown a PDF

	{
		"aspeddro/pandoc.nvim",
		dependencies = {
			"nvim-lua/plenary.nvim",
		},
		ft = { "markdown", "rmd", "pandoc" },
		config = function()
			require("pandoc").setup({
				commands = {
					enable = true,
				},
				default = {
					output = "%s.pdf",
					args = {
						{ "--standalone" },
						{ "--pdf-engine", "tectonic" },
					},
				},
			})
		end,
	},
}
