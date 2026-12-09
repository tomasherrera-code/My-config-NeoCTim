-- custom keymaps live here. LazyVim auto-loads this; leader keys are set in
-- init.lua before lazy.nvim bootstraps. add with `vim.keymap.set`.
--
--
--

local function open_cli(name, cmd)
	return function()
		if vim.fn.executable("kitten") ~= 1 then
			vim.notify("kitten no encontrado", vim.log.levels.ERROR)
			return
		end

		local argv = {
			"kitten",
			"@",
			"launch",
			"--self",
			"--type=window",
			"--location=vsplit",
			"--bias=35",
			"--cwd=current",
		}

		if vim.fn.executable("tmux") == 1 then
			vim.list_extend(argv, { "tmux", "new-session", "-A", "-s", name, cmd })
		else
			vim.list_extend(argv, { cmd })
		end

		vim.system(argv, { text = true }, function(res)
			if res.code ~= 0 then
				vim.schedule(function()
					vim.notify(("No se pudo abrir %s:\n%s"):format(name, res.stderr or ""), vim.log.levels.ERROR)
				end)
			end
		end)
	end
end

vim.keymap.set("n", "<leader>Exy", open_cli("tuitube", "tuitube"), { desc = "Youtube-TUI" })
vim.keymap.set("n", "<leader>Exd", open_cli("concord", "concord"), { desc = "Discord-CLI" })

vim.keymap.set("n", "<leader>mp", function()
	require("config.pandoc").convert("pdf")
end, { desc = "Pandoc: Convertir a PDF" })

vim.keymap.set("n", "<leader>mb", function()
	require("config.pandoc").convert("pdf")
end, { desc = "Pandoc: Compilar PDF" })

vim.keymap.set("n", "<leader>mw", function()
	require("config.pandoc").convert("docx")
end, { desc = "Pandoc: Convertir a DOCX" })

vim.keymap.set("n", "<leader>mh", function()
	require("config.pandoc").convert("html")
end, { desc = "Pandoc: Convertir a HTML" })

require("config.pandoc").setup()
require("config.markitdown").setup()
