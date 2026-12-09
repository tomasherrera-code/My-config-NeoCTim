-- Selector con contexto para el dashboard de LazyVim.
-- Al entrar a cualquier opción, la ventana del picker muestra un título con la
-- ruta desde la que se está listando, así siempre sabes dónde estás parado.
local function pick_with_context(cmd, opts)
	opts = vim.tbl_extend("force", {}, opts or {})

	local label = opts.label
	opts.label = nil

	if cmd ~= "oldfiles" then
		local cwd = opts.cwd
		if not cwd or cwd == "" then
			pcall(function()
				cwd = LazyVim.root()
			end)
		end
		if cwd and cwd ~= "" then
			opts.title = (" 󱘞  %s · %s"):format(label or "Files", vim.fn.fnamemodify(cwd, ":~"))
		end
	end

	return LazyVim.pick(cmd, opts)()
end

-- Submenú para agrupar Lazy y Lazy Extras
local function abrir_submenu_lazy()
	local opciones = {
		{ desc = "  Lazy (Gestor de plugins)", cmd = "Lazy" },
		{ desc = "  Lazy Extras (Módulos)", cmd = "LazyExtras" },
		{ desc = "󰆨  Actualizar todo (Lazy Sync)", cmd = "Lazy sync" },
	}

	vim.ui.select(opciones, {
		prompt = "Gestión de LazyVim:",
		format_item = function(item)
			return item.desc
		end,
	}, function(eleccion)
		if eleccion then
			vim.cmd(eleccion.cmd)
		end
	end)
end

return {
	{
		"folke/snacks.nvim",
		keys = {
			{ "<leader>E", false },
		},
		opts = {
			dashboard = {
				preset = {
					pick = pick_with_context,
					header = [[

          ██████╗ ██╗   ██╗ ██████╗ ██╗  ██╗██╗   ██╗
          ██╔══██╗╚██╗ ██╔╝██╔═══██╗██║ ██╔╝██║   ██║
          ██████╔╝ ╚████╔╝ ██║   ██║█████╔╝ ██║   ██║
          ██╔══██╗  ╚██╔╝  ██║   ██║██╔═██╗ ██║   ██║
          ██║  ██║   ██║   ╚██████╔╝██║  ██╗╚██████╔╝
          ╚═╝  ╚═╝   ╚═╝    ╚═════╝ ╚═╝  ╚═╝ ╚═════╝ 

          ]],
					keys = {
						{ icon = " ", key = "n", desc = "New File", action = ":ene | startinsert" },
						{ icon = "󱀸 ", key = "s", desc = "Restore Session", section = "session" },
						{
							icon = "󱈄 ",
							key = "g",
							desc = "Find Text",
							action = ":lua Snacks.dashboard.pick('live_grep', { label = 'Find Text' })",
						},
						{
							icon = " ",
							key = "c",
							desc = "Config",
							action = ":lua Snacks.dashboard.pick('files', { cwd = vim.fn.stdpath('config'), label = 'Nvim Config' })",
						},
						---{ icon = " ", key = "S", desc = "Store", action = ":Store" },

						-- Aquí agrupamos Lazy y Lazy Extras en una sola tecla:
						{ icon = "󰫐 ", key = "l", desc = "Lazys", action = abrir_submenu_lazy },
						{ icon = "󰈆", key = "q", desc = "Quit", action = ":qa" },
					},
				},
				sections = {
					{ section = "header" },
					{ section = "keys", gap = 1, padding = 1 },
					{
						icon = " ",
						title = "Archivos Recientes",
						section = "recent_files",
						indent = 2,
						padding = 1,
						limit = 5, -- Cantidad de archivos a mostrar
					},
					{ section = "startup" },
				},
			},
		},
	},
	{
		"Gentleman-Programming/gentleman-kanagawa-blur",
		name = "gentleman-kanagawa-blur",
		priority = 1000,
	},
	{
		"Alan-TheGentleman/oldworld.nvim",
		lazy = false,
		priority = 1000,
		opts = {},
	},
	{
		"folke/which-key.nvim",
		opts = {
			spec = {
				{ "<leader>E", group = "Extras", icon = " " },
				{ "<leader>Ex", group = "Apps", icon = " " },
			},
		},
	},
	{
		"rebelot/kanagawa.nvim",
		priority = 1000,
		lazy = true,
		config = function()
			require("kanagawa").setup({
				compile = false, -- enable compiling the colorscheme
				undercurl = true, -- enable undercurls
				commentStyle = { italic = true },
				functionStyle = {},
				keywordStyle = { italic = true },
				statementStyle = { bold = true },
				typeStyle = {},
				transparent = true, -- do not set background color
				dimInactive = false, -- dim inactive window `:h hl-NormalNC`
				terminalColors = true, -- define vim.g.terminal_color_{0,17}
				colors = { -- add/modify theme and palette colors
					palette = {},
					theme = {
						wave = {},
						lotus = {},
						dragon = {},
						all = {
							ui = {
								bg_gutter = "none", -- set bg color for normal background
								bg_sidebar = "none", -- set bg color for sidebar like nvim-tree
								bg_float = "none", -- set bg color for floating windows
							},
						},
					},
				},
				overrides = function(colors) -- add/modify highlights
					return {
						LineNr = { bg = "none" },
						NormalFloat = { bg = "none" },
						FloatBorder = { bg = "none" },
						FloatTitle = { bg = "none" },
						TelescopeNormal = { bg = "none" },
						TelescopeBorder = { bg = "none" },
						LspInfoBorder = { bg = "none" },
					}
				end,
				theme = "wave", -- Load "wave" theme
				background = { -- map the value of 'background' option to a theme
					dark = "wave", -- try "dragon" !
					light = "lotus",
				},
			})
		end,
	},
}
