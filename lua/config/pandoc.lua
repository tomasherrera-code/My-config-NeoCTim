local M = {}

local function notify(message, level)
	vim.notify("Pandoc: " .. message, level or vim.log.levels.INFO)
end

local function source_path(buf)
	local name = vim.api.nvim_buf_get_name(buf)
	local docx = vim.b[buf].nvim_docx_original_path
	if docx and docx ~= "" then
		name = docx
	end
	if name == "" then
		return nil
	end
	return name
end

local function write_temp_input(buf, src)
	local dir = vim.fn.fnamemodify(src, ":h")
	if dir == "" or dir == "." then
		dir = vim.fn.getcwd()
	end
	local tmp = dir .. "/.pandoc-tmp-" .. vim.fn.getpid() .. "-" .. tostring(vim.uv.hrtime()) .. ".md"
	local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
	local ok = pcall(vim.fn.writefile, lines, tmp)
	if not ok then
		return nil
	end
	return tmp
end

function M.convert(fmt)
	local buf = vim.api.nvim_get_current_buf()
	local src = source_path(buf)

	if not src then
		notify("guarda el archivo antes de convertirlo", vim.log.levels.ERROR)
		return
	end
	if vim.fn.filereadable(src) ~= 1 then
		notify("no existe el archivo de entrada: " .. src, vim.log.levels.ERROR)
		return
	end
	if vim.fn.executable("pandoc") ~= 1 then
		notify("pandoc no está instalado", vim.log.levels.ERROR)
		return
	end
	if fmt == "pdf" and vim.fn.executable("tectonic") ~= 1 then
		notify("tectonic no está instalado (motor necesario para PDF)", vim.log.levels.ERROR)
		return
	end

	local input = src
	local tmp = nil
	if vim.bo[buf].modified or vim.b[buf].nvim_docx_active then
		tmp = write_temp_input(buf, src)
		if not tmp then
			notify("no se pudo preparar el contenido del buffer", vim.log.levels.ERROR)
			return
		end
		input = tmp
	end

	local out = vim.fn.fnamemodify(src, ":r") .. "." .. fmt
	local cmd = { "pandoc", input, "--standalone", "--output", out }
	if fmt == "pdf" then
		vim.list_extend(cmd, { "--pdf-engine", "tectonic" })
	end

	local dir = vim.fn.fnamemodify(src, ":h")
	if dir == "" or dir == "." then
		dir = vim.fn.getcwd()
	end

	notify(("convirtiendo %s a %s..."):format(vim.fn.fnamemodify(src, ":t"), fmt:upper()))

	local ok, err = pcall(vim.system, cmd, { cwd = dir, text = true }, function(res)
		vim.schedule(function()
			if tmp then
				pcall(vim.fn.delete, tmp)
			end
			if res.code == 0 then
				notify(("creado %s"):format(out))
				return
			end
			local detail = vim.trim((res.stderr or "") .. (res.stdout or ""))
			notify(("error al crear %s\n%s"):format(out, detail), vim.log.levels.ERROR)
		end)
	end)
	if not ok then
		if tmp then
			pcall(vim.fn.delete, tmp)
		end
		notify("no se pudo ejecutar pandoc: " .. tostring(err), vim.log.levels.ERROR)
	end
end

function M.setup()
	vim.api.nvim_create_user_command("PandocBuild", function()
		M.convert("pdf")
	end, { desc = "Compilar el archivo actual a PDF con Pandoc y tectonic" })
end

return M
