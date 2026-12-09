local M = {}

local supported = {
	doc = true,
	docx = true,
	docm = true,
	dot = true,
	dotx = true,
	dotm = true,
	pdf = true,
	ppt = true,
	pptx = true,
	pptm = true,
	pot = true,
	potx = true,
	ppsx = true,
	ppsm = true,
	xls = true,
	xlsx = true,
	xlsm = true,
	csv = true,
	tsv = true,
	html = true,
	htm = true,
	epub = true,
	rtf = true,
	odt = true,
	ods = true,
	odp = true,
}

local function notify(message, level)
	vim.notify("Markitdown: " .. message, level or vim.log.levels.INFO)
end

local function extension(path)
	local ext = path and path:match("%.([%w]+)$")
	return ext and ext:lower() or nil
end

local function source_path(buf)
	local ok, state = pcall(function()
		return require("xls-viewer.state").get(buf)
	end)
	if ok and state and state.filepath and state.filepath ~= "" then
		return state.filepath
	end

	local docx = vim.b[buf].nvim_docx_original_path
	if docx and docx ~= "" then
		return docx
	end

	local name = vim.api.nvim_buf_get_name(buf)
	if name ~= "" and not name:match("^%a[%w+.-]*://") then
		return name
	end

	return nil
end

local function find_bin()
	local exe = vim.fn.exepath("markitdown")
	if exe ~= "" then
		return exe
	end
	local fallback = vim.fn.expand("~/.local/bin/markitdown")
	if vim.fn.executable(fallback) == 1 then
		return fallback
	end
	return nil
end

function M.supports(buf)
	if not vim.api.nvim_buf_is_valid(buf) then
		return false
	end
	local src = source_path(buf)
	return src ~= nil and supported[extension(src) or ""] == true
end

function M.convert(path, bang)
	local buf = vim.api.nvim_get_current_buf()
	local src

	if path and path ~= "" then
		src = vim.fn.fnamemodify(vim.fn.expand(path), ":p")
	else
		src = source_path(buf)
	end

	if not src or src == "" then
		notify("no se encontró el archivo de origen", vim.log.levels.ERROR)
		return
	end
	if vim.fn.filereadable(src) ~= 1 then
		notify("no existe el archivo: " .. src, vim.log.levels.ERROR)
		return
	end

	local ext = extension(src)
	if not ext or not supported[ext] then
		notify("extensión no soportada: " .. tostring(ext), vim.log.levels.WARN)
		return
	end

	local bin = find_bin()
	if not bin then
		notify("markitdown no está instalado", vim.log.levels.ERROR)
		return
	end

	if vim.b[buf].nvim_docx_active and vim.bo[buf].modified then
		local ok = pcall(vim.api.nvim_buf_call, buf, function()
			vim.cmd("write")
		end)
		if not ok then
			notify("no se pudo guardar el DOCX antes de convertirlo", vim.log.levels.ERROR)
			return
		end
	end

	local out = vim.fn.fnamemodify(src, ":r") .. ".md"
	if vim.fn.filereadable(out) == 1 and not bang then
		local choice = vim.fn.confirm("Ya existe " .. out .. ". ¿Sobrescribir?", "&Sí\n&No", 2)
		if choice ~= 1 then
			notify("conversión cancelada")
			return
		end
	end

	notify(("convirtiendo %s..."):format(vim.fn.fnamemodify(src, ":t")))

	local ok, err = pcall(vim.system, { bin, src, "-o", out }, { text = true }, function(res)
		vim.schedule(function()
			if res.code ~= 0 then
				local detail = vim.trim((res.stderr or "") .. (res.stdout or ""))
				notify(("error al convertir %s\n%s"):format(vim.fn.fnamemodify(src, ":t"), detail), vim.log.levels.ERROR)
				return
			end
			if vim.fn.filereadable(out) ~= 1 then
				notify("terminó pero no se creó " .. out, vim.log.levels.WARN)
				return
			end
			notify("conversión completada: " .. out)
			vim.cmd("vsplit " .. vim.fn.fnameescape(out))
		end)
	end)
	if not ok then
		notify("no se pudo ejecutar markitdown: " .. tostring(err), vim.log.levels.ERROR)
	end
end

function M.attach(buf)
	if not M.supports(buf) then
		return
	end
	vim.keymap.set("n", "<leader>mk", function()
		M.convert()
	end, { buffer = buf, desc = "Convertir a Markdown (markitdown)" })
end

function M.setup()
	vim.api.nvim_create_user_command("Markitdown", function(opts)
		M.convert(opts.args, opts.bang)
	end, { nargs = "?", bang = true, complete = "file", desc = "Convertir documento a Markdown con markitdown" })

	local group = vim.api.nvim_create_augroup("TomexMarkitdown", { clear = true })
	vim.api.nvim_create_autocmd({ "BufEnter", "FileType" }, {
		group = group,
		callback = function(ev)
			M.attach(ev.buf)
		end,
	})

	M.attach(vim.api.nvim_get_current_buf())
end

return M
