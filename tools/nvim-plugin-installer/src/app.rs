use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

use crate::catalog::{
    embedded_catalog, AsyncCatalogWorker, CacheStore, CachedRepoMetadata, Category, FetchEvent,
    PluginEntry,
};
use crate::image_preview::{
    preload_plugin_image, PreviewCache, PreviewRenderMode, TerminalCapabilities,
};
use crate::installer::{
    default_filename_for_plugin, install_plugin_spec, is_plugin_installed, InstallError,
    InstallRequest, DEFAULT_PLUGINS_DIR,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusPane {
    Categories,
    Plugins,
    Details,
}

impl FocusPane {
    pub fn next(self) -> Self {
        match self {
            FocusPane::Categories => FocusPane::Plugins,
            FocusPane::Plugins => FocusPane::Details,
            FocusPane::Details => FocusPane::Categories,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            FocusPane::Categories => FocusPane::Details,
            FocusPane::Plugins => FocusPane::Categories,
            FocusPane::Details => FocusPane::Plugins,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeKind {
    NvChadAyu,
    CatppuccinMocha,
    TokyoNight,
}

impl ThemeKind {
    pub fn next(self) -> Self {
        match self {
            ThemeKind::NvChadAyu => ThemeKind::CatppuccinMocha,
            ThemeKind::CatppuccinMocha => ThemeKind::TokyoNight,
            ThemeKind::TokyoNight => ThemeKind::NvChadAyu,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ThemeKind::NvChadAyu => "NvChad Ayu",
            ThemeKind::CatppuccinMocha => "Catppuccin",
            ThemeKind::TokyoNight => "TokyoNight",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallField {
    TargetDir,
    FileName,
}

impl InstallField {
    pub fn toggle(self) -> Self {
        match self {
            InstallField::TargetDir => InstallField::FileName,
            InstallField::FileName => InstallField::TargetDir,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ModalState {
    CustomRepo {
        input: String,
        error: Option<String>,
    },
    Install {
        plugin: PluginEntry,
        target_dir: String,
        filename: String,
        active_field: InstallField,
        error: Option<String>,
    },
    ConfirmOverwrite {
        req: InstallRequest,
        existing_path: PathBuf,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct StatusMessage {
    pub kind: StatusKind,
    pub text: String,
}

pub struct App {
    pub should_quit: bool,
    pub focus: FocusPane,
    pub search_active: bool,
    pub search_query: String,
    pub category_idx: usize,
    pub plugin_idx: usize,
    pub detail_scroll: u16,
    pub theme: ThemeKind,
    pub preview_mode: PreviewRenderMode,
    pub capabilities: TerminalCapabilities,
    pub plugins: Vec<PluginEntry>,
    pub repo_meta: HashMap<String, CachedRepoMetadata>,
    pub syncing_repos: HashSet<String>,
    pub installed_repos: HashSet<String>,
    pub default_target_dir: String,
    pub home_override: Option<PathBuf>,
    pub modal: Option<ModalState>,
    pub status: StatusMessage,
    pub cache_store: CacheStore,
    pub preview_cache: PreviewCache,
    pub last_preview_rect: Option<Rect>,
    worker: Option<AsyncCatalogWorker>,
}

impl App {
    pub fn new(cache_store: CacheStore, capabilities: TerminalCapabilities) -> Self {
        let worker = AsyncCatalogWorker::spawn(cache_store.clone());
        Self::build(cache_store, capabilities, Some(worker), None)
    }

    pub fn new_headless(
        cache_store: CacheStore,
        capabilities: TerminalCapabilities,
        home_override: Option<PathBuf>,
    ) -> Self {
        Self::build(cache_store, capabilities, None, home_override)
    }

    fn build(
        cache_store: CacheStore,
        capabilities: TerminalCapabilities,
        worker: Option<AsyncCatalogWorker>,
        home_override: Option<PathBuf>,
    ) -> Self {
        let mut plugins = embedded_catalog();
        for custom in cache_store.load_custom_plugins() {
            if !plugins
                .iter()
                .any(|p| p.repo_id().eq_ignore_ascii_case(&custom.repo_id()))
            {
                plugins.push(custom);
            }
        }

        let mut preview_cache = PreviewCache::new();
        let mut repo_meta = HashMap::new();
        for plugin in &plugins {
            let slug = plugin.cache_slug();
            if let Some(meta) = cache_store.load_metadata(&slug) {
                preload_plugin_image(&mut preview_cache, plugin, meta.image_path.as_ref());
                repo_meta.insert(plugin.repo_id(), meta);
            } else if let Some(local_img) = cache_store.find_local_image(&slug) {
                preview_cache.preload_from_disk(&plugin.repo_id(), &local_img);
            }
        }

        let mut app = Self {
            should_quit: false,
            focus: FocusPane::Plugins,
            search_active: false,
            search_query: String::new(),
            category_idx: 0,
            plugin_idx: 0,
            detail_scroll: 0,
            theme: ThemeKind::NvChadAyu,
            preview_mode: PreviewRenderMode::Auto,
            capabilities,
            plugins,
            repo_meta,
            syncing_repos: HashSet::new(),
            installed_repos: HashSet::new(),
            default_target_dir: DEFAULT_PLUGINS_DIR.to_string(),
            home_override,
            modal: None,
            status: StatusMessage {
                kind: StatusKind::Info,
                text: "Listo • Enter/i instala en lazy.nvim • / filtra • n agrega usuario/repo"
                    .to_string(),
            },
            cache_store,
            preview_cache,
            last_preview_rect: None,
            worker,
        };

        app.refresh_installed_badges();
        app.request_selected_metadata(false);
        app
    }

    pub fn selected_category(&self) -> Category {
        Category::ALL
            .get(self.category_idx)
            .copied()
            .unwrap_or(Category::All)
    }

    pub fn count_in_category(&self, category: Category) -> usize {
        self.plugins
            .iter()
            .filter(|p| p.matches_filter(category, &self.search_query))
            .count()
    }

    pub fn filtered_indices(&self) -> Vec<usize> {
        let cat = self.selected_category();
        self.plugins
            .iter()
            .enumerate()
            .filter(|(_, p)| p.matches_filter(cat, &self.search_query))
            .map(|(idx, _)| idx)
            .collect()
    }

    pub fn selected_plugin(&self) -> Option<&PluginEntry> {
        let indices = self.filtered_indices();
        let &real_idx = indices.get(self.plugin_idx)?;
        self.plugins.get(real_idx)
    }

    pub fn clamp_selection(&mut self) {
        let len = self.filtered_indices().len();
        if len == 0 {
            self.plugin_idx = 0;
        } else if self.plugin_idx >= len {
            self.plugin_idx = len - 1;
        }
    }

    pub fn refresh_installed_badges(&mut self) {
        self.installed_repos.clear();
        for plugin in &self.plugins {
            if is_plugin_installed(
                plugin,
                &self.default_target_dir,
                self.home_override.as_deref(),
            ) {
                self.installed_repos.insert(plugin.repo_id());
            }
        }
    }

    pub fn request_selected_metadata(&mut self, force_refresh: bool) {
        let Some(plugin) = self.selected_plugin().cloned() else {
            return;
        };
        let repo_id = plugin.repo_id();
        if !force_refresh && self.repo_meta.contains_key(&repo_id) {
            return;
        }
        if let Some(worker) = &self.worker {
            self.syncing_repos.insert(repo_id);
            worker.request(&plugin, force_refresh);
        }
    }

    pub fn poll_async_events(&mut self) -> bool {
        let Some(worker) = &self.worker else {
            return false;
        };

        let mut changed = false;
        while let Ok(evt) = worker.rx.try_recv() {
            changed = true;
            match evt {
                FetchEvent::Loaded {
                    repo_id,
                    metadata,
                    from_cache,
                } => {
                    self.syncing_repos.remove(&repo_id);
                    if let Some(plugin) = self.plugins.iter().find(|p| p.repo_id() == repo_id) {
                        preload_plugin_image(
                            &mut self.preview_cache,
                            plugin,
                            metadata.image_path.as_ref(),
                        );
                    }
                    self.repo_meta.insert(repo_id.clone(), metadata);
                    if !from_cache {
                        self.status = StatusMessage {
                            kind: StatusKind::Success,
                            text: format!("✓ Metadata e imagen sincronizadas para {repo_id}"),
                        };
                    }
                }
                FetchEvent::Offline { repo_id, reason } => {
                    self.syncing_repos.remove(&repo_id);
                    self.status = StatusMessage {
                        kind: StatusKind::Warning,
                        text: format!("{repo_id}: catálogo embebido activo ({reason})"),
                    };
                }
            }
        }
        changed
    }

    pub fn open_install_modal(&mut self, plugin: PluginEntry) {
        let filename = default_filename_for_plugin(&plugin);
        self.preview_cache.invalidate_native_overlay();
        self.modal = Some(ModalState::Install {
            plugin,
            target_dir: self.default_target_dir.clone(),
            filename,
            active_field: InstallField::FileName,
            error: None,
        });
    }

    pub fn open_custom_repo_modal(&mut self) {
        self.preview_cache.invalidate_native_overlay();
        self.modal = Some(ModalState::CustomRepo {
            input: String::new(),
            error: None,
        });
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }

        if self.modal.is_some() {
            self.handle_modal_key(key);
            return;
        }

        if self.search_active {
            self.handle_search_key(key);
            return;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                if !self.search_query.is_empty() && key.code == KeyCode::Esc {
                    self.search_query.clear();
                    self.clamp_selection();
                    self.status = StatusMessage {
                        kind: StatusKind::Info,
                        text: "Filtro limpiado".to_string(),
                    };
                } else {
                    self.should_quit = true;
                }
            }
            KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                self.focus = self.focus.next();
            }
            KeyCode::BackTab | KeyCode::Left | KeyCode::Char('h') => {
                self.focus = self.focus.prev();
            }
            KeyCode::Char('/') => {
                self.search_active = true;
                self.status = StatusMessage {
                    kind: StatusKind::Info,
                    text: "Búsqueda activa: escribí para filtrar • Enter confirma • Esc cancela"
                        .to_string(),
                };
            }
            KeyCode::Char('n') | KeyCode::Char('a') | KeyCode::Char('+') => {
                self.open_custom_repo_modal();
            }
            KeyCode::Char('t') => {
                self.theme = self.theme.next();
                self.status = StatusMessage {
                    kind: StatusKind::Info,
                    text: format!("Tema cambiado a {}", self.theme.name()),
                };
            }
            KeyCode::Char('v') => {
                self.preview_mode = self.preview_mode.next();
                self.preview_cache.invalidate_native_overlay();
                self.status = StatusMessage {
                    kind: StatusKind::Info,
                    text: format!(
                        "Vista previa: {} ({})",
                        self.preview_mode.label(),
                        self.capabilities.active_badge(self.preview_mode)
                    ),
                };
            }
            KeyCode::Char('f') => {
                if let Some(p) = self.selected_plugin() {
                    let id = p.repo_id();
                    self.status = StatusMessage {
                        kind: StatusKind::Info,
                        text: format!("Sincronizando {id} desde GitHub en segundo plano..."),
                    };
                }
                self.request_selected_metadata(true);
            }
            KeyCode::Down | KeyCode::Char('j') => self.move_down(),
            KeyCode::Up | KeyCode::Char('k') => self.move_up(),
            KeyCode::Enter | KeyCode::Char('i') => {
                if self.focus == FocusPane::Categories
                    && self.selected_category() == Category::Custom
                    && self.filtered_indices().is_empty()
                {
                    self.open_custom_repo_modal();
                } else if let Some(plugin) = self.selected_plugin().cloned() {
                    self.open_install_modal(plugin);
                } else if self.selected_category() == Category::Custom {
                    self.open_custom_repo_modal();
                }
            }
            _ => {}
        }
    }

    fn move_down(&mut self) {
        match self.focus {
            FocusPane::Categories => {
                self.category_idx = (self.category_idx + 1) % Category::ALL.len();
                self.plugin_idx = 0;
                self.detail_scroll = 0;
                self.request_selected_metadata(false);
            }
            FocusPane::Plugins => {
                let len = self.filtered_indices().len();
                if len > 0 {
                    self.plugin_idx = (self.plugin_idx + 1) % len;
                    self.detail_scroll = 0;
                    self.request_selected_metadata(false);
                }
            }
            FocusPane::Details => {
                self.detail_scroll = self.detail_scroll.saturating_add(1).min(24);
            }
        }
    }

    fn move_up(&mut self) {
        match self.focus {
            FocusPane::Categories => {
                self.category_idx = if self.category_idx == 0 {
                    Category::ALL.len() - 1
                } else {
                    self.category_idx - 1
                };
                self.plugin_idx = 0;
                self.detail_scroll = 0;
                self.request_selected_metadata(false);
            }
            FocusPane::Plugins => {
                let len = self.filtered_indices().len();
                if len > 0 {
                    self.plugin_idx = if self.plugin_idx == 0 {
                        len - 1
                    } else {
                        self.plugin_idx - 1
                    };
                    self.detail_scroll = 0;
                    self.request_selected_metadata(false);
                }
            }
            FocusPane::Details => {
                self.detail_scroll = self.detail_scroll.saturating_sub(1);
            }
        }
    }

    fn handle_search_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.search_active = false;
                self.search_query.clear();
                self.clamp_selection();
                self.status = StatusMessage {
                    kind: StatusKind::Info,
                    text: "Búsqueda cancelada".to_string(),
                };
            }
            KeyCode::Enter | KeyCode::Down => {
                self.search_active = false;
                self.focus = FocusPane::Plugins;
                self.clamp_selection();
                self.request_selected_metadata(false);
            }
            KeyCode::Backspace => {
                self.search_query.pop();
                self.plugin_idx = 0;
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.search_query.clear();
                self.plugin_idx = 0;
            }
            KeyCode::Char(c)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT) =>
            {
                self.search_query.push(c);
                self.plugin_idx = 0;
            }
            _ => {}
        }
    }

    fn handle_modal_key(&mut self, key: KeyEvent) {
        let Some(modal) = self.modal.take() else {
            return;
        };

        match modal {
            ModalState::CustomRepo { mut input, .. } => match key.code {
                KeyCode::Esc => {
                    self.status = StatusMessage {
                        kind: StatusKind::Info,
                        text: "Ingreso de repositorio cancelado".to_string(),
                    };
                }
                KeyCode::Backspace => {
                    input.pop();
                    self.modal = Some(ModalState::CustomRepo { input, error: None });
                }
                KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    input.clear();
                    self.modal = Some(ModalState::CustomRepo { input, error: None });
                }
                KeyCode::Enter => match PluginEntry::from_custom_repo(&input) {
                    Ok(entry) => {
                        let repo_id = entry.repo_id();
                        let existing = self
                            .plugins
                            .iter()
                            .find(|p| p.repo_id().eq_ignore_ascii_case(&repo_id))
                            .cloned();

                        let chosen = if let Some(found) = existing {
                            found
                        } else {
                            self.plugins.push(entry.clone());
                            let _ = self.cache_store.save_custom_plugins(&self.plugins);
                            entry
                        };

                        if let Some(worker) = &self.worker {
                            self.syncing_repos.insert(chosen.repo_id());
                            worker.request(&chosen, false);
                        }

                        self.category_idx = 0; // All
                        self.search_query.clear();
                        if let Some(pos) = self
                            .filtered_indices()
                            .iter()
                            .position(|&idx| self.plugins[idx].repo_id() == chosen.repo_id())
                        {
                            self.plugin_idx = pos;
                        }
                        self.open_install_modal(chosen);
                    }
                    Err(err) => {
                        self.modal = Some(ModalState::CustomRepo {
                            input,
                            error: Some(err.to_string()),
                        });
                    }
                },
                KeyCode::Char(c)
                    if !key.modifiers.contains(KeyModifiers::CONTROL)
                        && !key.modifiers.contains(KeyModifiers::ALT) =>
                {
                    input.push(c);
                    self.modal = Some(ModalState::CustomRepo { input, error: None });
                }
                _ => {
                    self.modal = Some(ModalState::CustomRepo { input, error: None });
                }
            },

            ModalState::Install {
                plugin,
                mut target_dir,
                mut filename,
                mut active_field,
                ..
            } => match key.code {
                KeyCode::Esc => {
                    self.status = StatusMessage {
                        kind: StatusKind::Info,
                        text: "Instalación cancelada".to_string(),
                    };
                }
                KeyCode::Tab | KeyCode::BackTab | KeyCode::Up | KeyCode::Down => {
                    active_field = active_field.toggle();
                    self.modal = Some(ModalState::Install {
                        plugin,
                        target_dir,
                        filename,
                        active_field,
                        error: None,
                    });
                }
                KeyCode::Backspace => {
                    match active_field {
                        InstallField::TargetDir => {
                            target_dir.pop();
                        }
                        InstallField::FileName => {
                            filename.pop();
                        }
                    }
                    self.modal = Some(ModalState::Install {
                        plugin,
                        target_dir,
                        filename,
                        active_field,
                        error: None,
                    });
                }
                KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    match active_field {
                        InstallField::TargetDir => target_dir.clear(),
                        InstallField::FileName => filename.clear(),
                    }
                    self.modal = Some(ModalState::Install {
                        plugin,
                        target_dir,
                        filename,
                        active_field,
                        error: None,
                    });
                }
                KeyCode::Enter => {
                    let req = InstallRequest {
                        plugin: plugin.clone(),
                        target_dir_input: target_dir.clone(),
                        filename_input: filename.clone(),
                    };
                    match install_plugin_spec(&req, false, self.home_override.as_deref()) {
                        Ok(outcome) => {
                            self.default_target_dir = target_dir;
                            self.refresh_installed_badges();
                            self.installed_repos.insert(plugin.repo_id());
                            self.status = StatusMessage {
                                kind: StatusKind::Success,
                                text: format!(
                                    "✓ {} escrito en {} • ejecutá :Lazy sync en Neovim",
                                    plugin.repo_id(),
                                    outcome.written_path.display()
                                ),
                            };
                        }
                        Err(InstallError::AlreadyExists(existing_path)) => {
                            self.modal = Some(ModalState::ConfirmOverwrite { req, existing_path });
                        }
                        Err(err) => {
                            let msg = err.to_string();
                            self.status = StatusMessage {
                                kind: StatusKind::Error,
                                text: msg.clone(),
                            };
                            self.modal = Some(ModalState::Install {
                                plugin,
                                target_dir,
                                filename,
                                active_field,
                                error: Some(msg),
                            });
                        }
                    }
                }
                KeyCode::Char(c)
                    if !key.modifiers.contains(KeyModifiers::CONTROL)
                        && !key.modifiers.contains(KeyModifiers::ALT) =>
                {
                    match active_field {
                        InstallField::TargetDir => target_dir.push(c),
                        InstallField::FileName => filename.push(c),
                    }
                    self.modal = Some(ModalState::Install {
                        plugin,
                        target_dir,
                        filename,
                        active_field,
                        error: None,
                    });
                }
                _ => {
                    self.modal = Some(ModalState::Install {
                        plugin,
                        target_dir,
                        filename,
                        active_field,
                        error: None,
                    });
                }
            },

            ModalState::ConfirmOverwrite { req, existing_path } => match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Char('s') | KeyCode::Char('S')
                | KeyCode::Enter => {
                    match install_plugin_spec(&req, true, self.home_override.as_deref()) {
                        Ok(outcome) => {
                            self.default_target_dir = req.target_dir_input.clone();
                            self.refresh_installed_badges();
                            self.installed_repos.insert(req.plugin.repo_id());
                            self.status = StatusMessage {
                                kind: StatusKind::Success,
                                text: format!(
                                    "✓ Sobrescrito {} en {} • ejecutá :Lazy sync",
                                    req.plugin.repo_id(),
                                    outcome.written_path.display()
                                ),
                            };
                        }
                        Err(err) => {
                            self.status = StatusMessage {
                                kind: StatusKind::Error,
                                text: err.to_string(),
                            };
                        }
                    }
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.status = StatusMessage {
                        kind: StatusKind::Warning,
                        text: format!(
                            "Sobrescritura cancelada; podés editar el nombre de archivo ({})",
                            existing_path.display()
                        ),
                    };
                    self.modal = Some(ModalState::Install {
                        plugin: req.plugin,
                        target_dir: req.target_dir_input,
                        filename: req.filename_input,
                        active_field: InstallField::FileName,
                        error: None,
                    });
                }
                _ => {
                    self.modal = Some(ModalState::ConfirmOverwrite { req, existing_path });
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image_preview::GraphicsProtocol;

    fn test_caps() -> TerminalCapabilities {
        TerminalCapabilities {
            host_protocol: GraphicsProtocol::AnsiUnicode,
            effective_protocol: GraphicsProtocol::AnsiUnicode,
            inside_nvim_pty: true,
            inside_multiplexer: false,
        }
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn search_and_custom_repo_install_with_overwrite_flow_works_end_to_end() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CacheStore::new(tmp.path().join("cache"));
        let home = tmp.path().join("home");
        let mut app = App::new_headless(store, test_caps(), Some(home.clone()));

        // Search '/' for "lazygit"
        app.handle_key(key(KeyCode::Char('/')));
        for ch in "lazygit".chars() {
            app.handle_key(key(KeyCode::Char(ch)));
        }
        app.handle_key(key(KeyCode::Enter));
        assert_eq!(app.selected_plugin().unwrap().repo_id(), "kdheepak/lazygit.nvim");

        // Clear filter with Esc, then add custom repo 'echasnovski/mini.files'
        app.handle_key(key(KeyCode::Esc));
        app.handle_key(key(KeyCode::Char('n')));
        for ch in "echasnovski/mini.files".chars() {
            app.handle_key(key(KeyCode::Char(ch)));
        }
        app.handle_key(key(KeyCode::Enter));

        // Should transition directly into Install modal
        assert!(matches!(app.modal, Some(ModalState::Install { .. })));
        app.handle_key(key(KeyCode::Enter));
        assert!(app.modal.is_none());
        assert_eq!(app.status.kind, StatusKind::Success);

        let expected_lua = home.join(".config/nvim/lua/plugins/mini-files.lua");
        assert!(expected_lua.is_file());

        // Re-installing same plugin triggers ConfirmOverwrite modal
        app.handle_key(key(KeyCode::Enter));
        app.handle_key(key(KeyCode::Enter));
        assert!(matches!(app.modal, Some(ModalState::ConfirmOverwrite { .. })));

        // Pressing 'n' returns to Install modal without overwriting; pressing Enter then 'y' overwrites
        app.handle_key(key(KeyCode::Char('n')));
        assert!(matches!(app.modal, Some(ModalState::Install { .. })));
        app.handle_key(key(KeyCode::Enter));
        app.handle_key(key(KeyCode::Char('y')));
        assert!(app.modal.is_none());
        assert_eq!(app.status.kind, StatusKind::Success);
    }

    #[test]
    fn path_traversal_in_install_modal_is_rejected_and_keeps_modal_open() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CacheStore::new(tmp.path().join("cache"));
        let home = tmp.path().join("home");
        let mut app = App::new_headless(store, test_caps(), Some(home.clone()));

        app.handle_key(key(KeyCode::Enter));
        // Clear filename and enter '../hack.lua'
        app.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
        for ch in "../hack.lua".chars() {
            app.handle_key(key(KeyCode::Char(ch)));
        }
        app.handle_key(key(KeyCode::Enter));

        assert!(matches!(
            app.modal,
            Some(ModalState::Install {
                error: Some(_),
                ..
            })
        ));
        assert_eq!(app.status.kind, StatusKind::Error);
        assert!(!home.join("hack.lua").exists());
    }
}
