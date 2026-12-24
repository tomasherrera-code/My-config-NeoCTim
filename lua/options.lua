require "nvchad.options"

-- add yours here!

local o = vim.o
o.expandtab = true      -- Convierte Tab en espacios
o.tabstop = 2         -- Ancho visual de un Tab
o.shiftwidth = 2      -- Espacios por nivel de indentación
o.softtabstop = 2     -- Espacios al pulsar Tab/BS en modo inserción
o.smartindent = true
-- o.cursorlineopt ='both' -- to enable cursorline!
-- fileencoding is buffer-local and can fail at startup on non-modifiable buffers (E21).
o.scrolloff = 10
o.inccommand = "split"
o.ignorecase = true
o.smartcase = true
o.splitright = true
o.splitbelow = true
o.backspace = "indent,eol,start"
