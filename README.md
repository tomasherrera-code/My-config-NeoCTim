# My-config-NeoCTim

Configs de [Neovim](https://neovim.io/) publicadas en tres ramas según entorno:

| Rama | Base | Descripción |
| --- | --- | --- |
| `main` | LazyVim | Config original con plugins separados por archivo (nvim-cmp, JSON, Siyuan, math-conceal, render-markdown, opencode, melange, multicursor y dashboard pixel). |
| `ryoku-config` | Ryoku LazyVim | Variante con tema Kanagawa sincronizado con el wallpaper, plugins reorganizados por área y utilidades de Markdown/Pandoc. |
| `PC-home-config` | NvChad v2.5 | Config completa de PC principal: NvChad + `noice.nvim` con selector visual `:CmdlineCustom` (`<leader>uc`, incluye VS Code y Zed Command Palette), Rust (`rustaceanvim` + `crates.nvim`), `nvim-dap` + `dap-ui`, `vimtex`, `conform.nvim` y `NvPluginInstaller`. |

## Qué incluye `PC-home-config`

- **UI y `noice.nvim` (`lua/plugins/custom/noice.lua`)**:
  - Cambio en caliente del estilo de `cmdline` con `:CmdlineCustom`, `:cmdline_custom` o `<leader>uc` (atajos `1-7`, `j/k`, clic y persistencia automática).
  - 7 estilos incluidos: `Popup (cuadradito)`, `Clásico (abajo)`, `Spotlight (sin bordes)`, `Barra superior (ancha)`, `VS Code Command Palette`, `Zed Command Palette` y `NvChad nativo (por defecto)`.
- **Transparencia (`lua/plugins/custom/transparent.lua`)**:
  - `xiyaowong/transparent.nvim` activado por defecto y sincronizado con los recargues de tema de NvChad (`:TransparentToggle`, `:TransparentEnable`, `:TransparentDisable`).
- **Tema dinámico `system` (`lua/themes/system.lua`, `lua/configs/system_theme.lua`)**:
  - Disponible en el selector de temas de NvChad (`th` en `NvDash` o `:lua require('nvchad.themes').open()`), adapta automáticamente sus colores (modo oscuro o claro) a la paleta del escritorio (`~/.cache/ryoku/colors.json`, con fallback a `~/.config/kitty/current-theme.conf`) y se recarga en vivo (o manualmente con `:SystemThemeReload`).
- **Dashboard e instalador TUI (`lua/chadrc.lua`, `tools/nvim-plugin-installer`)**:
  - Acceso rápido desde `NvDash` (`pi`) o `:NvPluginInstaller`.
- **Lenguajes y debugging**:
  - `rustaceanvim`, `crates.nvim`, `nvim-lspconfig`, `conform.nvim`, `nvim-dap` + `nvim-dap-ui` y `vimtex`.

## Instalación rápida

Requisitos: `git`, `curl` y Neovim (`>= 0.10`). Opcional: `cargo` para compilar `nvim-plugin-installer`, `ripgrep` y una Nerd Font.

El instalador hace backup automático de `~/.config/nvim` si ya existe, clona la rama elegida y compila `nvim-plugin-installer` si tenés Rust/Cargo instalado.

### Rama `PC-home-config`

```bash
curl -fsSL https://raw.githubusercontent.com/tomasherrera-code/My-config-NeoCTim/PC-home-config/install.sh | bash -s -- PC-home-config
```

### Rama `ryoku-config`

```bash
curl -fsSL https://raw.githubusercontent.com/tomasherrera-code/My-config-NeoCTim/ryoku-config/install.sh | bash -s -- ryoku-config
```

### Rama `main`

```bash
curl -fsSL https://raw.githubusercontent.com/tomasherrera-code/My-config-NeoCTim/main/install.sh | bash -s -- main
```

Al abrir `nvim` por primera vez, `lazy.nvim` instalará los plugins y NvChad compilará el caché de `base46`.
