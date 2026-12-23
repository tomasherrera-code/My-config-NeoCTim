use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

use crate::app::{App, FocusPane, InstallField, ModalState, StatusKind, ThemeKind};
use crate::catalog::{Category, LazyTrigger};
use crate::image_preview::IMAGES_UNSUPPORTED_MESSAGE;
use crate::installer::{generate_lazy_spec, resolve_install_path};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub fg: Color,
    pub muted: Color,
    pub border: Color,
    pub accent: Color,
    pub accent_alt: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub selection_bg: Color,
}

impl Palette {
    pub fn for_theme(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::NvChadAyu => Self {
                bg: Color::Rgb(11, 14, 20),
                surface: Color::Rgb(15, 19, 26),
                surface_alt: Color::Rgb(21, 26, 36),
                fg: Color::Rgb(191, 189, 182),
                muted: Color::Rgb(108, 118, 137),
                border: Color::Rgb(38, 46, 62),
                accent: Color::Rgb(57, 186, 230),
                accent_alt: Color::Rgb(230, 180, 80),
                success: Color::Rgb(170, 217, 76),
                warning: Color::Rgb(255, 180, 84),
                error: Color::Rgb(240, 113, 120),
                selection_bg: Color::Rgb(27, 39, 56),
            },
            ThemeKind::CatppuccinMocha => Self {
                bg: Color::Rgb(24, 24, 37),
                surface: Color::Rgb(30, 30, 46),
                surface_alt: Color::Rgb(49, 50, 68),
                fg: Color::Rgb(205, 214, 244),
                muted: Color::Rgb(127, 132, 156),
                border: Color::Rgb(69, 71, 90),
                accent: Color::Rgb(137, 180, 250),
                accent_alt: Color::Rgb(203, 166, 247),
                success: Color::Rgb(166, 227, 161),
                warning: Color::Rgb(249, 226, 175),
                error: Color::Rgb(243, 139, 168),
                selection_bg: Color::Rgb(49, 50, 68),
            },
            ThemeKind::TokyoNight => Self {
                bg: Color::Rgb(22, 22, 30),
                surface: Color::Rgb(26, 27, 38),
                surface_alt: Color::Rgb(36, 40, 59),
                fg: Color::Rgb(192, 202, 245),
                muted: Color::Rgb(115, 122, 162),
                border: Color::Rgb(59, 66, 97),
                accent: Color::Rgb(122, 162, 247),
                accent_alt: Color::Rgb(187, 154, 247),
                success: Color::Rgb(158, 206, 106),
                warning: Color::Rgb(224, 175, 104),
                error: Color::Rgb(247, 118, 142),
                selection_bg: Color::Rgb(41, 46, 66),
            },
        }
    }
}

pub fn draw(frame: &mut Frame, app: &mut App) {
    app.last_preview_rect = None;
    let area = frame.area();
    if area.width < 8 || area.height < 3 {
        return;
    }

    let pal = Palette::for_theme(app.theme);
    frame.render_widget(Block::default().style(Style::default().bg(pal.bg)), area);

    let tall_header = area.height >= 23 && area.width >= 68;
    let header_h = if tall_header { 5 } else { 2 };
    let footer_h = if area.height >= 10 { 2 } else { 1 };

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(header_h),
            Constraint::Min(1),
            Constraint::Length(footer_h),
        ])
        .split(area);

    render_header(frame, app, &pal, root[0], tall_header);
    render_body(frame, app, &pal, root[1]);
    render_footer(frame, app, &pal, root[2]);

    if app.modal.is_some() {
        render_modal(frame, app, &pal, area);
    }
}

fn gradient_spans(text: &str, c1: (u8, u8, u8), c2: (u8, u8, u8)) -> Vec<Span<'static>> {
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len().max(1);
    chars
        .into_iter()
        .enumerate()
        .map(|(idx, ch)| {
            let r = (u32::from(c1.0) * (total - idx) as u32 + u32::from(c2.0) * idx as u32)
                / total as u32;
            let g = (u32::from(c1.1) * (total - idx) as u32 + u32::from(c2.1) * idx as u32)
                / total as u32;
            let b = (u32::from(c1.2) * (total - idx) as u32 + u32::from(c2.2) * idx as u32)
                / total as u32;
            Span::styled(
                ch.to_string(),
                Style::default()
                    .fg(Color::Rgb(r as u8, g as u8, b as u8))
                    .add_modifier(Modifier::BOLD),
            )
        })
        .collect()
}

fn theme_gradient_stops(theme: ThemeKind) -> ((u8, u8, u8), (u8, u8, u8)) {
    match theme {
        ThemeKind::NvChadAyu => ((57, 186, 230), (230, 180, 80)),
        ThemeKind::CatppuccinMocha => ((137, 180, 250), (203, 166, 247)),
        ThemeKind::TokyoNight => ((122, 162, 247), (158, 206, 106)),
    }
}

fn render_header(frame: &mut Frame, app: &App, pal: &Palette, area: Rect, tall: bool) {
    let (c1, c2) = theme_gradient_stops(app.theme);
    let badge = app.capabilities.active_badge(app.preview_mode);
    let installed_count = app.installed_repos.len();
    let total_count = app.plugins.len();

    if tall {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(38), Constraint::Length(34)])
            .split(area);

        let logo_lines = vec![
            Line::from(gradient_spans(" ▄▀█▄ ▄█ █ █ ▄▀▀ █▄█ ▄▀▄ █▀▄", c1, c2)),
            Line::from(gradient_spans(" █ ▀█ ▀▄▀ ▀▄▀ ▀▄▄ █ █ █▀█ █▄▀", c1, c2)),
            Line::from(vec![
                Span::styled(
                    "  NvChad Plugin Studio ",
                    Style::default()
                        .fg(pal.accent_alt)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("• lazy.nvim spec installer", Style::default().fg(pal.muted)),
            ]),
        ];
        frame.render_widget(
            Paragraph::new(logo_lines).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(pal.border))
                    .style(Style::default().bg(pal.surface)),
            ),
            cols[0],
        );

        let meta_lines = vec![
            Line::from(vec![
                Span::styled("Tema: ", Style::default().fg(pal.muted)),
                Span::styled(
                    app.theme.name(),
                    Style::default().fg(pal.accent).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("Gráficos: ", Style::default().fg(pal.muted)),
                Span::styled(badge, Style::default().fg(pal.success)),
            ]),
            Line::from(vec![
                Span::styled("Catálogo: ", Style::default().fg(pal.muted)),
                Span::styled(
                    format!("{total_count} plugins ({installed_count} instalados)"),
                    Style::default().fg(pal.fg),
                ),
            ]),
        ];
        frame.render_widget(
            Paragraph::new(meta_lines).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(pal.border))
                    .style(Style::default().bg(pal.surface)),
            ),
            cols[1],
        );
    } else {
        let mut line_spans = gradient_spans(" ◢ NVCHAD INSTALLER ◣ ", c1, c2);
        line_spans.push(Span::styled(
            format!(
                " {} • {} • {}/{} ",
                app.theme.name(),
                badge,
                installed_count,
                total_count
            ),
            Style::default().fg(pal.muted),
        ));
        frame.render_widget(
            Paragraph::new(Line::from(line_spans))
                .style(Style::default().bg(pal.surface).fg(pal.fg)),
            area,
        );
    }
}

fn render_body(frame: &mut Frame, app: &mut App, pal: &Palette, area: Rect) {
    if area.width >= 86 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(22),
                Constraint::Percentage(34),
                Constraint::Min(30),
            ])
            .split(area);

        render_categories(frame, app, pal, cols[0]);
        render_plugins_column(frame, app, pal, cols[1]);
        render_details_column(frame, app, pal, cols[2]);
    } else if area.width >= 54 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
            .split(area);

        let cat_h = 10.min(cols[0].height / 2).max(3);
        let left_rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(cat_h), Constraint::Min(3)])
            .split(cols[0]);

        render_categories(frame, app, pal, left_rows[0]);
        render_plugins_column(frame, app, pal, left_rows[1]);
        render_details_column(frame, app, pal, cols[1]);
    } else {
        // Ultra-compact single-pane mode for very narrow windows
        match app.focus {
            FocusPane::Categories => render_categories(frame, app, pal, area),
            FocusPane::Plugins => render_plugins_column(frame, app, pal, area),
            FocusPane::Details => render_details_column(frame, app, pal, area),
        }
    }
}

fn pane_block(title: String, focused: bool, pal: &Palette) -> Block<'static> {
    let border_color = if focused { pal.accent } else { pal.border };
    let title_style = if focused {
        Style::default().fg(pal.accent).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(pal.muted)
    };
    Block::default()
        .title(Span::styled(format!(" {title} "), title_style))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(pal.surface))
}

fn render_categories(frame: &mut Frame, app: &App, pal: &Palette, area: Rect) {
    let focused = app.focus == FocusPane::Categories && !app.search_active && app.modal.is_none();
    let items: Vec<ListItem> = Category::ALL
        .iter()
        .enumerate()
        .map(|(idx, &cat)| {
            let count = app.count_in_category(cat);
            let active = idx == app.category_idx;
            let fg = if active { pal.accent_alt } else { pal.fg };
            let line = Line::from(vec![
                Span::styled(
                    format!(" {} ", cat.icon()),
                    Style::default().fg(if active { pal.accent } else { pal.muted }),
                ),
                Span::styled(
                    cat.label(),
                    Style::default().fg(fg).add_modifier(if active {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
                ),
                Span::styled(format!(" ({count})"), Style::default().fg(pal.muted)),
            ]);
            ListItem::new(line)
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.category_idx));

    let list = List::new(items)
        .block(pane_block("Categorías".to_string(), focused, pal))
        .highlight_style(
            Style::default()
                .bg(pal.selection_bg)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▎");

    frame.render_stateful_widget(list, area, &mut state);
}

fn render_plugins_column(frame: &mut Frame, app: &App, pal: &Palette, area: Rect) {
    let show_search = app.search_active || !app.search_query.is_empty();
    let list_area = if show_search && area.height >= 6 {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(3)])
            .split(area);

        let search_border = if app.search_active {
            pal.accent_alt
        } else {
            pal.border
        };
        let cursor = if app.search_active { "▌" } else { "" };
        let search_widget = Paragraph::new(Line::from(vec![
            Span::styled(" / ", Style::default().fg(pal.accent_alt)),
            Span::styled(app.search_query.clone(), Style::default().fg(pal.fg)),
            Span::styled(cursor, Style::default().fg(pal.accent)),
        ]))
        .block(
            Block::default()
                .title(Span::styled(
                    " Buscar ",
                    Style::default()
                        .fg(search_border)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(search_border))
                .style(Style::default().bg(pal.surface)),
        );
        frame.render_widget(search_widget, rows[0]);
        rows[1]
    } else {
        area
    };

    let indices = app.filtered_indices();
    let focused = app.focus == FocusPane::Plugins && !app.search_active && app.modal.is_none();
    let title = format!(
        "Plugins • {} ({})",
        app.selected_category().label(),
        indices.len()
    );

    if indices.is_empty() {
        let hint = if app.selected_category() == Category::Custom {
            "Sin repos personalizados aún.\n\nPresioná 'n' o Enter para agregar un repositorio 'usuario/repo' de GitHub."
        } else {
            "Ningún plugin coincide con el filtro actual.\n\nPresioná Esc para limpiar la búsqueda o 'n' para instalar 'usuario/repo'."
        };
        let empty = Paragraph::new(hint)
            .style(Style::default().fg(pal.muted))
            .wrap(Wrap { trim: true })
            .block(pane_block(title, focused, pal));
        frame.render_widget(empty, list_area);
        return;
    }

    let items: Vec<ListItem> = indices
        .iter()
        .map(|&idx| {
            let p = &app.plugins[idx];
            let installed = app.installed_repos.contains(&p.repo_id());
            let marker = if installed {
                Span::styled(
                    " ✓ ",
                    Style::default()
                        .fg(pal.success)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled(" • ", Style::default().fg(pal.muted))
            };
            let line = Line::from(vec![
                marker,
                Span::styled(
                    p.name.clone(),
                    Style::default().fg(pal.fg).add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("  {}", p.owner), Style::default().fg(pal.muted)),
            ]);
            ListItem::new(line)
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.plugin_idx.min(indices.len().saturating_sub(1))));

    let list = List::new(items)
        .block(pane_block(title, focused, pal))
        .highlight_style(
            Style::default()
                .bg(pal.selection_bg)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▎");

    frame.render_stateful_widget(list, list_area, &mut state);
}

fn render_details_column(frame: &mut Frame, app: &mut App, pal: &Palette, area: Rect) {
    let focused = app.focus == FocusPane::Details && !app.search_active && app.modal.is_none();
    let block = pane_block("Detalle & Vista Previa".to_string(), focused, pal);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width < 6 || inner.height < 3 {
        return;
    }

    let Some(plugin) = app.selected_plugin().cloned() else {
        let empty =
            Paragraph::new("Seleccioná un plugin o presioná 'n' para ingresar usuario/repo.")
                .style(Style::default().fg(pal.muted))
                .wrap(Wrap { trim: true });
        frame.render_widget(empty, inner);
        return;
    };

    let preview_h = if inner.height >= 16 {
        (inner.height / 2).clamp(7, 13)
    } else if inner.height >= 10 {
        5
    } else {
        0
    };

    let chunks = if preview_h > 0 {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(4), Constraint::Length(preview_h)])
            .split(inner)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1)])
            .split(inner)
    };

    let repo_id = plugin.repo_id();
    let cached_meta = app.repo_meta.get(&repo_id);
    let is_syncing = app.syncing_repos.contains(&repo_id);
    let is_installed = app.installed_repos.contains(&repo_id);

    let stars = cached_meta
        .map(|m| m.stars.max(plugin.stars_hint))
        .unwrap_or(plugin.stars_hint);
    let stars_label = if stars >= 1000 {
        format!("★ {:.1}k", f64::from(stars) / 1000.0)
    } else if stars > 0 {
        format!("★ {stars}")
    } else {
        "★ custom".to_string()
    };

    let source_badge = if is_syncing {
        Span::styled(" [sincronizando GitHub…]", Style::default().fg(pal.warning))
    } else if cached_meta.is_some() {
        Span::styled(" [caché GitHub]", Style::default().fg(pal.success))
    } else {
        Span::styled(" [catálogo offline]", Style::default().fg(pal.muted))
    };

    let description = cached_meta
        .and_then(|m| m.description.as_deref())
        .filter(|_| plugin.is_custom)
        .unwrap_or(&plugin.description);

    let deps_str = if plugin.dependencies.is_empty() {
        "ninguna (standalone)".to_string()
    } else {
        plugin.dependencies.join(", ")
    };

    let mut merged_tags = plugin.tags.clone();
    if let Some(meta) = cached_meta {
        for t in meta.topics.iter().take(4) {
            if !merged_tags.iter().any(|existing| existing == t) {
                merged_tags.push(t.clone());
            }
        }
    }
    let tags_str = merged_tags
        .iter()
        .map(|t| format!("#{t}"))
        .collect::<Vec<_>>()
        .join(" ");

    let trigger_str = match &plugin.trigger {
        LazyTrigger::Event(ev) => format!("event = \"{ev}\""),
        LazyTrigger::Cmd(cmds) => format!("cmd = {}", cmds.join(", ")),
        LazyTrigger::Startup => "lazy = false".to_string(),
    };

    let mut info_lines = vec![
        Line::from(vec![
            Span::styled(
                repo_id.clone(),
                Style::default()
                    .fg(Color::Rgb(
                        plugin.accent_rgb.0,
                        plugin.accent_rgb.1,
                        plugin.accent_rgb.2,
                    ))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  {stars_label}"),
                Style::default().fg(pal.accent_alt),
            ),
            source_badge,
            if is_installed {
                Span::styled(
                    "  [Instalado ✓]",
                    Style::default()
                        .fg(pal.success)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Span::raw("")
            },
        ]),
        Line::from(""),
        Line::from(Span::styled(
            description.to_string(),
            Style::default().fg(pal.fg),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("Carga: ", Style::default().fg(pal.muted)),
            Span::styled(trigger_str, Style::default().fg(pal.accent)),
        ]),
        Line::from(vec![
            Span::styled("Deps:  ", Style::default().fg(pal.muted)),
            Span::styled(deps_str, Style::default().fg(pal.fg)),
        ]),
        Line::from(vec![
            Span::styled("Tags:  ", Style::default().fg(pal.muted)),
            Span::styled(tags_str, Style::default().fg(pal.accent_alt)),
        ]),
    ];

    if let Some(branch) = &plugin.branch {
        info_lines.push(Line::from(vec![
            Span::styled("Rama:  ", Style::default().fg(pal.muted)),
            Span::styled(branch.clone(), Style::default().fg(pal.warning)),
        ]));
    }

    let details_paragraph = Paragraph::new(info_lines)
        .wrap(Wrap { trim: true })
        .scroll((app.detail_scroll, 0));
    frame.render_widget(details_paragraph, chunks[0]);

    if preview_h > 0 && chunks.len() > 1 {
        let img_origin = if app.preview_cache.has_loaded_asset(&repo_id) {
            "imagen repo"
        } else {
            "preview offline"
        };
        let proto_badge = app.capabilities.active_badge(app.preview_mode);
        let preview_block = Block::default()
            .title(Span::styled(
                format!(" Vista [{proto_badge} • {img_origin}] "),
                Style::default().fg(pal.muted),
            ))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(pal.border))
            .style(Style::default().bg(pal.bg));

        let preview_inner = preview_block.inner(chunks[1]);
        frame.render_widget(preview_block, chunks[1]);

        if preview_inner.width > 0 && preview_inner.height > 0 {
            app.last_preview_rect = Some(preview_inner);
            if !app.capabilities.supports_image_rendering() {
                let message = Paragraph::new(IMAGES_UNSUPPORTED_MESSAGE)
                    .alignment(Alignment::Center)
                    .wrap(Wrap { trim: false })
                    .style(
                        Style::default()
                            .fg(pal.warning)
                            .add_modifier(Modifier::BOLD),
                    );
                let fits_on_one_line =
                    usize::from(preview_inner.width) >= IMAGES_UNSUPPORTED_MESSAGE.len();
                let message_area = if fits_on_one_line {
                    Rect::new(
                        preview_inner.x,
                        preview_inner.y + preview_inner.height.saturating_sub(1) / 2,
                        preview_inner.width,
                        1,
                    )
                } else {
                    preview_inner
                };
                frame.render_widget(message, message_area);
            } else if app.preview_cache.uses_kitty_placeholders(
                &app.capabilities,
                app.preview_mode,
                &repo_id,
            ) {
                let placeholder_lines = app.preview_cache.render_placeholder_lines(preview_inner);
                frame.render_widget(Paragraph::new(placeholder_lines), preview_inner);
            } else if !app.preview_cache.uses_native_overlay(
                &app.capabilities,
                app.preview_mode,
                &repo_id,
            ) {
                let art_lines = app.preview_cache.render_fallback_lines(
                    &plugin,
                    preview_inner,
                    app.preview_mode,
                );
                frame.render_widget(Paragraph::new(art_lines), preview_inner);
            }
        }
    }
}

fn render_footer(frame: &mut Frame, app: &App, pal: &Palette, area: Rect) {
    let status_color = match app.status.kind {
        StatusKind::Info => pal.accent,
        StatusKind::Success => pal.success,
        StatusKind::Warning => pal.warning,
        StatusKind::Error => pal.error,
    };

    let keys_line = Line::from(vec![
        Span::styled(" ↑↓/jk ", Style::default().fg(pal.bg).bg(pal.accent)),
        Span::styled(" Nav ", Style::default().fg(pal.muted)),
        Span::styled(" Tab ", Style::default().fg(pal.fg).bg(pal.surface_alt)),
        Span::styled(" Panel ", Style::default().fg(pal.muted)),
        Span::styled(
            " / ",
            Style::default().fg(pal.accent_alt).bg(pal.surface_alt),
        ),
        Span::styled(" Buscar ", Style::default().fg(pal.muted)),
        Span::styled(" Enter ", Style::default().fg(pal.bg).bg(pal.success)),
        Span::styled(" Instalar ", Style::default().fg(pal.muted)),
        Span::styled(" n ", Style::default().fg(pal.fg).bg(pal.surface_alt)),
        Span::styled(" Custom ", Style::default().fg(pal.muted)),
        Span::styled(" f ", Style::default().fg(pal.fg).bg(pal.surface_alt)),
        Span::styled(" Sync ", Style::default().fg(pal.muted)),
        Span::styled(" v ", Style::default().fg(pal.fg).bg(pal.surface_alt)),
        Span::styled(" Vista ", Style::default().fg(pal.muted)),
        Span::styled(" t ", Style::default().fg(pal.fg).bg(pal.surface_alt)),
        Span::styled(" Tema ", Style::default().fg(pal.muted)),
        Span::styled(" q ", Style::default().fg(pal.fg).bg(pal.surface_alt)),
        Span::styled(" Salir", Style::default().fg(pal.muted)),
    ]);

    if area.height >= 2 {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Length(1)])
            .split(area);

        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                format!(" {}", app.status.text),
                Style::default().fg(status_color),
            )))
            .style(Style::default().bg(pal.surface)),
            rows[0],
        );
        frame.render_widget(
            Paragraph::new(keys_line).style(Style::default().bg(pal.bg)),
            rows[1],
        );
    } else {
        frame.render_widget(
            Paragraph::new(keys_line).style(Style::default().bg(pal.surface)),
            area,
        );
    }
}

fn centered_rect(area: Rect, max_w: u16, max_h: u16) -> Rect {
    let w = max_w.min(area.width.saturating_sub(2)).max(1);
    let h = max_h.min(area.height.saturating_sub(2)).max(1);
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    Rect::new(x, y, w, h)
}

fn render_modal(frame: &mut Frame, app: &App, pal: &Palette, area: Rect) {
    let Some(modal) = &app.modal else {
        return;
    };

    match modal {
        ModalState::CustomRepo { input, error } => {
            let popup = centered_rect(area, 64, 11);
            frame.render_widget(Clear, popup);

            let block = Block::default()
                .title(Span::styled(
                    " + Instalar repositorio personalizado (GitHub) ",
                    Style::default().fg(pal.accent).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(pal.accent))
                .style(Style::default().bg(pal.surface));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let mut lines = vec![
                Line::from(Span::styled(
                    "Ingresá 'usuario/repo' o URL de GitHub (ej. echasnovski/mini.nvim):",
                    Style::default().fg(pal.muted),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::styled(" > ", Style::default().fg(pal.accent_alt)),
                    Span::styled(
                        input.clone(),
                        Style::default().fg(pal.fg).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled("▌", Style::default().fg(pal.accent)),
                ]),
                Line::from(""),
            ];

            if let Some(err) = error {
                lines.push(Line::from(Span::styled(
                    format!("✗ {err}"),
                    Style::default().fg(pal.error),
                )));
            } else {
                lines.push(Line::from(Span::styled(
                    "Enter: continuar a instalación • Esc: cancelar",
                    Style::default().fg(pal.muted),
                )));
            }

            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
        }

        ModalState::Install {
            plugin,
            target_dir,
            filename,
            active_field,
            error,
        } => {
            let popup = centered_rect(area, 74, 21);
            frame.render_widget(Clear, popup);

            let block = Block::default()
                .title(Span::styled(
                    format!(" Instalar {} en lazy.nvim / NvChad ", plugin.repo_id()),
                    Style::default()
                        .fg(pal.success)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(pal.success))
                .style(Style::default().bg(pal.surface));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let dir_focused = *active_field == InstallField::TargetDir;
            let file_focused = *active_field == InstallField::FileName;

            let resolved_preview =
                resolve_install_path(target_dir, filename, app.home_override.as_deref())
                    .map(|(_, _, full)| full.display().to_string())
                    .unwrap_or_else(|e| format!("(ruta inválida: {e})"));

            let mut lines = vec![
                Line::from(vec![
                    Span::styled(
                        if dir_focused {
                            "▸ Carpeta destino: "
                        } else {
                            "  Carpeta destino: "
                        },
                        Style::default().fg(if dir_focused { pal.accent } else { pal.muted }),
                    ),
                    Span::styled(
                        target_dir.clone(),
                        Style::default().fg(pal.fg).add_modifier(if dir_focused {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                    ),
                    Span::styled(
                        if dir_focused { "▌" } else { "" },
                        Style::default().fg(pal.accent),
                    ),
                ]),
                Line::from(vec![
                    Span::styled(
                        if file_focused {
                            "▸ Archivo .lua:    "
                        } else {
                            "  Archivo .lua:    "
                        },
                        Style::default().fg(if file_focused { pal.accent } else { pal.muted }),
                    ),
                    Span::styled(
                        filename.clone(),
                        Style::default().fg(pal.fg).add_modifier(if file_focused {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                    ),
                    Span::styled(
                        if file_focused { "▌" } else { "" },
                        Style::default().fg(pal.accent),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("  Ruta final:      ", Style::default().fg(pal.muted)),
                    Span::styled(resolved_preview, Style::default().fg(pal.accent_alt)),
                ]),
                Line::from(""),
            ];

            if let Some(err) = error {
                lines.push(Line::from(Span::styled(
                    format!("✗ {err}"),
                    Style::default().fg(pal.error).add_modifier(Modifier::BOLD),
                )));
                lines.push(Line::from(""));
            }

            if inner.height >= 10 {
                lines.push(Line::from(Span::styled(
                    "Vista previa spec lazy.nvim:",
                    Style::default().fg(pal.muted),
                )));
                for spec_line in generate_lazy_spec(plugin).lines().take(9) {
                    lines.push(Line::from(Span::styled(
                        format!("  {spec_line}"),
                        Style::default().fg(pal.fg),
                    )));
                }
            }

            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "Tab/↑↓: cambiar campo • Ctrl+U: limpiar • Enter: escribir archivo • Esc: cancelar",
                Style::default().fg(pal.muted),
            )));

            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
        }

        ModalState::ConfirmOverwrite { req, existing_path } => {
            let popup = centered_rect(area, 66, 10);
            frame.render_widget(Clear, popup);

            let block = Block::default()
                .title(Span::styled(
                    " ⚠ Confirmar sobrescritura ",
                    Style::default()
                        .fg(pal.warning)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(pal.warning))
                .style(Style::default().bg(pal.surface));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let lines = vec![
                Line::from(Span::styled(
                    format!("El archivo ya existe para {}:", req.plugin.repo_id()),
                    Style::default().fg(pal.fg),
                )),
                Line::from(Span::styled(
                    existing_path.display().to_string(),
                    Style::default()
                        .fg(pal.accent_alt)
                        .add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "¿Querés sobrescribirlo con la nueva configuración?",
                    Style::default().fg(pal.fg),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::styled(
                        " [y / Enter] Sobrescribir ",
                        Style::default()
                            .fg(pal.bg)
                            .bg(pal.warning)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw("   "),
                    Span::styled(
                        " [n / Esc] Editar nombre ",
                        Style::default().fg(pal.fg).bg(pal.surface_alt),
                    ),
                ]),
            ];

            frame.render_widget(
                Paragraph::new(lines)
                    .alignment(Alignment::Center)
                    .wrap(Wrap { trim: true }),
                inner,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::CacheStore;
    use crate::image_preview::{GraphicsProtocol, PreviewRenderMode, TerminalCapabilities};
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::{backend::TestBackend, Terminal};

    fn dummy_caps() -> TerminalCapabilities {
        TerminalCapabilities {
            host_protocol: GraphicsProtocol::AnsiUnicode,
            effective_protocol: GraphicsProtocol::AnsiUnicode,
            inside_nvim_pty: true,
            inside_multiplexer: false,
        }
    }

    #[test]
    fn renders_cleanly_without_overflow_across_tiny_floating_and_wide_viewports() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CacheStore::new(tmp.path().join("cache"));
        let mut app = App::new_headless(store, dummy_caps(), Some(tmp.path().to_path_buf()));

        for (w, h) in [
            (1, 1),
            (6, 2),
            (20, 6),
            (48, 14),
            (76, 20),
            (96, 26),
            (140, 40),
        ] {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|f| draw(f, &mut app)).unwrap();
        }
    }

    #[test]
    fn floating_viewport_displays_rounded_borders_columns_and_modals() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CacheStore::new(tmp.path().join("cache"));
        let mut app = App::new_headless(store, dummy_caps(), Some(tmp.path().to_path_buf()));

        let backend = TestBackend::new(104, 28);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let rendered: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect();

        assert!(rendered.contains('╭'), "expected rounded top-left border ╭");
        assert!(rendered.contains("Categorías"));
        assert!(rendered.contains("Plugins"));
        assert!(rendered.contains("conform.nvim"));

        // Open install modal and verify modal rendering
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        terminal.draw(|f| draw(f, &mut app)).unwrap();
        let modal_rendered: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(modal_rendered.contains("Carpeta destino"));
        assert!(modal_rendered.contains("conform.lua"));
    }

    #[test]
    fn kitty_placeholder_mode_renders_placeholder_cells_in_preview() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CacheStore::new(tmp.path().join("cache"));
        let caps = TerminalCapabilities {
            host_protocol: GraphicsProtocol::Kitty,
            effective_protocol: GraphicsProtocol::Kitty,
            inside_nvim_pty: true,
            inside_multiplexer: false,
        };
        let mut app = App::new_headless(store, caps, Some(tmp.path().to_path_buf()));
        let backend = TestBackend::new(104, 28);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let rendered: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(rendered.contains("Kitty Protocol"));
        assert!(rendered.contains('\u{10EEEE}'));
        assert!(!rendered.contains("images not respond"));
    }

    #[test]
    fn unsupported_terminal_preview_shows_exact_images_not_respond_message() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CacheStore::new(tmp.path().join("cache"));
        let mut app = App::new_headless(store, dummy_caps(), Some(tmp.path().to_path_buf()));
        let backend = TestBackend::new(104, 28);
        let mut terminal = Terminal::new(backend).unwrap();

        for mode in [
            PreviewRenderMode::Auto,
            PreviewRenderMode::HalfBlock,
            PreviewRenderMode::Braille,
        ] {
            app.preview_mode = mode;
            terminal.draw(|f| draw(f, &mut app)).unwrap();
            let rendered: String = terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            assert!(
                rendered.contains("images not respond"),
                "unsupported terminal must show the exact English message in mode {mode:?}"
            );
            assert!(!rendered.contains('\u{10EEEE}'));
        }
    }

    #[test]
    fn supported_terminal_renders_images_without_unsupported_message() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CacheStore::new(tmp.path().join("cache"));
        let caps = TerminalCapabilities {
            host_protocol: GraphicsProtocol::Kitty,
            effective_protocol: GraphicsProtocol::Kitty,
            inside_nvim_pty: true,
            inside_multiplexer: false,
        };
        let mut app = App::new_headless(store, caps, Some(tmp.path().to_path_buf()));
        let backend = TestBackend::new(104, 28);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(rendered.contains("Kitty Protocol"));
        assert!(rendered.contains('\u{10EEEE}'));
        assert!(!rendered.contains("images not respond"));
    }
}
