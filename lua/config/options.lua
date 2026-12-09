local opt = vim.opt

opt.termguicolors = true
opt.cursorline = true
opt.number = true
opt.relativenumber = true
opt.signcolumn = "yes"
opt.splitbelow = true
opt.splitright = true
opt.wrap = false
opt.smoothscroll = true
opt.laststatus = 3
opt.showmode = false
opt.winblend = 10
opt.pumblend = 10

--Para que quede la configuracion de idioma en nvim
vim.opt.spelllang = { "es", "en" }
