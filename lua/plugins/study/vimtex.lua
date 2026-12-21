return {
  "lervag/vimtex",
  lazy = false, -- Recomendado por el autor para que funcione la búsqueda inversa
  init = function()
    -- Visor de PDF (en Arch/i3 lo más ligero y nativo es zathura)
    vim.g.vimtex_view_method = "zathura"

    -- Compilador automático en segundo plano con latexmk
    vim.g.vimtex_compiler_method = "latexmk"
    vim.g.vimtex_compiler_latexmk = {
      out_dir = "build", -- Opcional: guarda .aux, .log y .pdf en una subcarpeta
      continuous = 1,
      options = {
        "-pdf",
        "-shell-escape",
        "-verbose",
        "-file-line-error",
        "-synctex=1",
        "-interaction=nonstopmode",
      },
    }

    -- Evita que la ventana de errores (quickfix) te robe el foco si solo hay warnings
    vim.g.vimtex_quickfix_mode = 0
  end,
}
