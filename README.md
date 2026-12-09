# My-config-NeoCTim

Configs de [Neovim](https://neovim.io/) basadas en [LazyVim](https://github.com/LazyVim/LazyVim), publicadas en dos ramas:

| Rama | Descripción |
| --- | --- |
| `main` | Config original: LazyVim con plugins separados por archivo (nvim-cmp, JSON, Siyuan, math-conceal, render-markdown, opencode, melange, multicursor y dashboard pixel). |
| `ryoku-config` | Variante Ryoku LazyVim con tema Kanagawa sincronizado con el wallpaper, plugins reorganizados por área y utilidades de Markdown/Pandoc. |

## Cambios de `ryoku-config` respecto de `main`

- **Base y tema**: parte de Ryoku LazyVim; el tema Kanagawa se genera desde el palette del wallpaper (`~/.config/kitty/current-theme.conf` o `~/.cache/ryoku/colors.json`).
- **Plugins por área**: `custom-extras.lua` (visual), `tomex-codex.lua` (IDE/programación y multicursor), `tomex-study.lua` (texto, treesitter, LaTeX/HTML), `ryoku-dashboard.lua` (dashboard con picker contextual), `ryoku.lua` (tema) y `99-ryoku-user.lua` (overrides).
- **Markdown**: agrega el extra `lazyvim.plugins.extras.lang.markdown` y los módulos `config/markitdown.lua` y `config/pandoc.lua` para convertir documentos.
- **Se quitaron**: Siyuan, opencode.nvim, melange/CoffeLofi, math-conceal, render-markdown, Markdown-shorts, nvim-cmp (`coddig`), dashboard pixel y `vim-multiple-cursors` (reemplazado por multicursor en `tomex-codex`).
- **Atajos y opciones**: `init.lua` define `mapleader` y `maplocalleader`; `config/keymaps.lua` y `config/options.lua` vienen ampliados.

## Instalación

Requisitos: `git`, `curl` y Neovim. El instalador hace backup de `~/.config/nvim` si ya existe y deja el repo clonado en su lugar.

### Rama `ryoku-config`

```bash
curl -fsSL https://raw.githubusercontent.com/tomasherrera-code/My-config-NeoCTim/ryoku-config/install.sh | bash -s -- ryoku-config
```

### Rama `main`

```bash
curl -fsSL https://raw.githubusercontent.com/tomasherrera-code/My-config-NeoCTim/main/install.sh | bash -s -- main
```

Elegí el comando de la rama que quieras instalar. Al abrir `nvim`, lazy.nvim descargará los plugins en el primer arranque.
