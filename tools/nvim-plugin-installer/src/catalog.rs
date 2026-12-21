use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;

const CACHE_TTL_SECS: u64 = 24 * 60 * 60;
const MAX_IMAGE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("Formato inválido '{0}': usá 'usuario/repo' (ej. folke/flash.nvim)")]
    InvalidRepoSpec(String),
    #[error("Error de E/S en caché: {0}")]
    Io(#[from] std::io::Error),
    #[error("Error de serialización en caché: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Category {
    All,
    Lsp,
    Ui,
    Editing,
    Navigation,
    Git,
    Ai,
    Custom,
}

impl Category {
    pub const ALL: [Category; 8] = [
        Category::All,
        Category::Lsp,
        Category::Ui,
        Category::Editing,
        Category::Navigation,
        Category::Git,
        Category::Ai,
        Category::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::All => "Todos",
            Category::Lsp => "LSP",
            Category::Ui => "UI",
            Category::Editing => "Edición",
            Category::Navigation => "Navegación",
            Category::Git => "Git",
            Category::Ai => "AI",
            Category::Custom => "Personalizado",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Category::All => "◈",
            Category::Lsp => "⚙",
            Category::Ui => "✦",
            Category::Editing => "✎",
            Category::Navigation => "⌖",
            Category::Git => "⎇",
            Category::Ai => "⚡",
            Category::Custom => "+",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreviewMotif {
    LspDiagnostics,
    FloatingUi,
    SyntaxEditing,
    JumpNavigation,
    GitDiff,
    AiAssistant,
    CustomPlugin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LazyTrigger {
    Event(String),
    Cmd(Vec<String>),
    Startup,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginEntry {
    pub owner: String,
    pub name: String,
    pub category: Category,
    pub description: String,
    pub dependencies: Vec<String>,
    pub tags: Vec<String>,
    pub stars_hint: u32,
    pub branch: Option<String>,
    pub trigger: LazyTrigger,
    pub opts_lua: Option<String>,
    pub accent_rgb: (u8, u8, u8),
    pub motif: PreviewMotif,
    pub is_custom: bool,
}

impl PluginEntry {
    pub fn repo_id(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }

    pub fn cache_slug(&self) -> String {
        let sanitize = |s: &str| -> String {
            s.chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect()
        };
        format!("{}__{}", sanitize(&self.owner), sanitize(&self.name))
    }

    pub fn from_custom_repo(spec: &str) -> Result<Self, CatalogError> {
        let (owner, name) = parse_repo_spec(spec)?;
        let hash = owner
            .bytes()
            .chain(name.bytes())
            .fold(37u32, |acc, b| acc.wrapping_mul(31).wrapping_add(u32::from(b)));
        let palette = [
            (137, 180, 250),
            (166, 227, 161),
            (203, 166, 247),
            (249, 226, 175),
            (148, 226, 213),
            (243, 139, 168),
        ];
        let accent_rgb = palette[(hash as usize) % palette.len()];

        Ok(Self {
            owner,
            name,
            category: Category::Custom,
            description: "Repositorio personalizado de GitHub para Neovim/lazy.nvim. Presioná 'f' para sincronizar metadata e imagen desde GitHub o instalalo directamente.".to_string(),
            dependencies: Vec::new(),
            tags: vec!["custom".to_string(), "github".to_string(), "lazy.nvim".to_string()],
            stars_hint: 0,
            branch: None,
            trigger: LazyTrigger::Event("VeryLazy".to_string()),
            opts_lua: Some("{}".to_string()),
            accent_rgb,
            motif: PreviewMotif::CustomPlugin,
            is_custom: true,
        })
    }

    pub fn matches_filter(&self, category: Category, query: &str) -> bool {
        if category != Category::All && self.category != category {
            return false;
        }
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        self.owner.to_lowercase().contains(&q)
            || self.name.to_lowercase().contains(&q)
            || self.repo_id().to_lowercase().contains(&q)
            || self.description.to_lowercase().contains(&q)
            || self.tags.iter().any(|t| t.to_lowercase().contains(&q))
    }
}

pub fn parse_repo_spec(spec: &str) -> Result<(String, String), CatalogError> {
    let trimmed = spec
        .trim()
        .trim_start_matches("https://github.com/")
        .trim_end_matches(".git")
        .trim_matches('/');

    let mut parts = trimmed.split('/');
    let Some(owner) = parts.next() else {
        return Err(CatalogError::InvalidRepoSpec(spec.to_string()));
    };
    let Some(repo) = parts.next() else {
        return Err(CatalogError::InvalidRepoSpec(spec.to_string()));
    };
    if parts.next().is_some() {
        return Err(CatalogError::InvalidRepoSpec(spec.to_string()));
    }

    let valid_segment = |seg: &str| -> bool {
        !seg.is_empty()
            && seg != "."
            && seg != ".."
            && seg.len() <= 100
            && seg
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };

    if !valid_segment(owner) || !valid_segment(repo) {
        return Err(CatalogError::InvalidRepoSpec(spec.to_string()));
    }

    Ok((owner.to_string(), repo.to_string()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedRepoMetadata {
    pub repo_id: String,
    pub description: Option<String>,
    pub stars: u32,
    pub topics: Vec<String>,
    pub default_branch: Option<String>,
    pub fetched_at_unix: u64,
    pub image_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct CacheStore {
    root: PathBuf,
}

impl CacheStore {
    pub fn default_location() -> Self {
        let base = env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .unwrap_or_else(|| env::temp_dir().join("nvim-plugin-installer-cache"));
        Self::new(base.join("nvim-plugin-installer"))
    }

    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn repos_dir(&self) -> PathBuf {
        self.root.join("repos")
    }

    pub fn images_dir(&self) -> PathBuf {
        self.root.join("images")
    }

    pub fn custom_catalog_path(&self) -> PathBuf {
        self.root.join("custom_plugins.json")
    }

    pub fn ensure_dirs(&self) -> Result<(), CatalogError> {
        fs::create_dir_all(self.repos_dir())?;
        fs::create_dir_all(self.images_dir())?;
        Ok(())
    }

    pub fn metadata_path(&self, slug: &str) -> PathBuf {
        self.repos_dir().join(format!("{slug}.json"))
    }

    pub fn find_local_image(&self, slug: &str) -> Option<PathBuf> {
        for ext in ["png", "jpg", "jpeg", "webp", "ansi"] {
            let candidate = self.images_dir().join(format!("{slug}.{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }

    pub fn load_metadata(&self, slug: &str) -> Option<CachedRepoMetadata> {
        let bytes = fs::read(self.metadata_path(slug)).ok()?;
        let mut meta: CachedRepoMetadata = serde_json::from_slice(&bytes).ok()?;
        if meta.image_path.is_none() {
            meta.image_path = self.find_local_image(slug);
        }
        Some(meta)
    }

    pub fn save_metadata(&self, slug: &str, meta: &CachedRepoMetadata) -> Result<(), CatalogError> {
        self.ensure_dirs()?;
        let json = serde_json::to_vec_pretty(meta)?;
        fs::write(self.metadata_path(slug), json)?;
        Ok(())
    }

    pub fn save_image_bytes(&self, slug: &str, bytes: &[u8]) -> Result<PathBuf, CatalogError> {
        self.ensure_dirs()?;
        let dest = self.images_dir().join(format!("{slug}.png"));
        fs::write(&dest, bytes)?;
        Ok(dest)
    }

    pub fn load_custom_plugins(&self) -> Vec<PluginEntry> {
        let Ok(bytes) = fs::read(self.custom_catalog_path()) else {
            return Vec::new();
        };
        serde_json::from_slice(&bytes).unwrap_or_default()
    }

    pub fn save_custom_plugins(&self, plugins: &[PluginEntry]) -> Result<(), CatalogError> {
        self.ensure_dirs()?;
        let custom_only: Vec<&PluginEntry> = plugins.iter().filter(|p| p.is_custom).collect();
        let json = serde_json::to_vec_pretty(&custom_only)?;
        fs::write(self.custom_catalog_path(), json)?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct FetchRequest {
    pub owner: String,
    pub name: String,
    pub slug: String,
    pub force_refresh: bool,
}

#[derive(Debug, Clone)]
pub enum FetchEvent {
    Loaded {
        repo_id: String,
        metadata: CachedRepoMetadata,
        from_cache: bool,
    },
    Offline {
        repo_id: String,
        reason: String,
    },
}

pub struct AsyncCatalogWorker {
    tx: Sender<FetchRequest>,
    pub rx: Receiver<FetchEvent>,
}

#[derive(Deserialize)]
struct GithubApiRepo {
    description: Option<String>,
    stargazers_count: Option<u32>,
    topics: Option<Vec<String>>,
    default_branch: Option<String>,
}

impl AsyncCatalogWorker {
    pub fn spawn(cache: CacheStore) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<FetchRequest>();
        let (evt_tx, evt_rx) = mpsc::channel::<FetchEvent>();

        thread::spawn(move || {
            let agent = ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(4)))
                .build()
                .new_agent();

            while let Ok(req) = req_rx.recv() {
                let repo_id = format!("{}/{}", req.owner, req.name);
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);

                if !req.force_refresh {
                    if let Some(mut cached) = cache.load_metadata(&req.slug) {
                        if cached.image_path.is_none() {
                            cached.image_path = cache.find_local_image(&req.slug);
                        }
                        if now.saturating_sub(cached.fetched_at_unix) < CACHE_TTL_SECS {
                            let _ = evt_tx.send(FetchEvent::Loaded {
                                repo_id,
                                metadata: cached,
                                from_cache: true,
                            });
                            continue;
                        }
                    }
                }

                let api_url = format!("https://api.github.com/repos/{}/{}", req.owner, req.name);
                let resp = agent
                    .get(&api_url)
                    .header("User-Agent", "nvim-plugin-installer/0.1")
                    .header("Accept", "application/vnd.github+json")
                    .call();

                match resp {
                    Ok(mut response) => {
                        let parsed: Result<GithubApiRepo, _> = response.body_mut().read_json();
                        match parsed {
                            Ok(gh) => {
                                let mut image_path = cache.find_local_image(&req.slug);
                                if image_path.is_none() || req.force_refresh {
                                    let og_url = format!(
                                        "https://opengraph.githubassets.com/1/{}/{}",
                                        req.owner, req.name
                                    );
                                    if let Ok(mut img_resp) = agent
                                        .get(&og_url)
                                        .header("User-Agent", "nvim-plugin-installer/0.1")
                                        .call()
                                    {
                                        let mut buf = Vec::new();
                                        if img_resp
                                            .body_mut()
                                            .as_reader()
                                            .take(MAX_IMAGE_BYTES as u64)
                                            .read_to_end(&mut buf)
                                            .is_ok()
                                            && buf.len() > 64
                                        {
                                            if let Ok(saved) =
                                                cache.save_image_bytes(&req.slug, &buf)
                                            {
                                                image_path = Some(saved);
                                            }
                                        }
                                    }
                                }

                                let meta = CachedRepoMetadata {
                                    repo_id: repo_id.clone(),
                                    description: gh.description,
                                    stars: gh.stargazers_count.unwrap_or(0),
                                    topics: gh.topics.unwrap_or_default(),
                                    default_branch: gh.default_branch,
                                    fetched_at_unix: now,
                                    image_path,
                                };
                                let _ = cache.save_metadata(&req.slug, &meta);
                                let _ = evt_tx.send(FetchEvent::Loaded {
                                    repo_id,
                                    metadata: meta,
                                    from_cache: false,
                                });
                            }
                            Err(err) => {
                                if let Some(cached) = cache.load_metadata(&req.slug) {
                                    let _ = evt_tx.send(FetchEvent::Loaded {
                                        repo_id,
                                        metadata: cached,
                                        from_cache: true,
                                    });
                                } else {
                                    let _ = evt_tx.send(FetchEvent::Offline {
                                        repo_id,
                                        reason: format!("Respuesta GitHub inválida ({err})"),
                                    });
                                }
                            }
                        }
                    }
                    Err(err) => {
                        if let Some(cached) = cache.load_metadata(&req.slug) {
                            let _ = evt_tx.send(FetchEvent::Loaded {
                                repo_id,
                                metadata: cached,
                                from_cache: true,
                            });
                        } else {
                            let _ = evt_tx.send(FetchEvent::Offline {
                                repo_id,
                                reason: format!("Modo offline ({err})"),
                            });
                        }
                    }
                }
            }
        });

        Self {
            tx: req_tx,
            rx: evt_rx,
        }
    }

    pub fn request(&self, plugin: &PluginEntry, force_refresh: bool) {
        let _ = self.tx.send(FetchRequest {
            owner: plugin.owner.clone(),
            name: plugin.name.clone(),
            slug: plugin.cache_slug(),
            force_refresh,
        });
    }
}

pub fn embedded_catalog() -> Vec<PluginEntry> {
    vec![
        // LSP (3)
        PluginEntry {
            owner: "stevearc".into(),
            name: "conform.nvim".into(),
            category: Category::Lsp,
            description: "Formateador ligero y asíncrono para Neovim que preserva extmarks, folds y soporta format-on-save sin bloquear el buffer.".into(),
            dependencies: vec![],
            tags: vec!["formatter".into(), "lsp".into(), "async".into()],
            stars_hint: 3900,
            branch: None,
            trigger: LazyTrigger::Event("BufWritePre".into()),
            opts_lua: Some("{ formatters_by_ft = { lua = { \"stylua\" }, rust = { \"rustfmt\" } } }".into()),
            accent_rgb: (137, 180, 250),
            motif: PreviewMotif::LspDiagnostics,
            is_custom: false,
        },
        PluginEntry {
            owner: "folke".into(),
            name: "trouble.nvim".into(),
            category: Category::Lsp,
            description: "Lista interactiva y estructurada de diagnósticos LSP, referencias, símbolos Treesitter, quickfix y loclist.".into(),
            dependencies: vec!["nvim-tree/nvim-web-devicons".into()],
            tags: vec!["diagnostics".into(), "lsp".into(), "quickfix".into()],
            stars_hint: 5900,
            branch: None,
            trigger: LazyTrigger::Cmd(vec!["Trouble".into()]),
            opts_lua: Some("{}".into()),
            accent_rgb: (243, 139, 168),
            motif: PreviewMotif::LspDiagnostics,
            is_custom: false,
        },
        PluginEntry {
            owner: "nvimdev".into(),
            name: "lspsaga.nvim".into(),
            category: Category::Lsp,
            description: "Interfaz visual avanzada para LSP: code actions con preview diff, hover docs flotantes, rename inline y breadcrumbs.".into(),
            dependencies: vec![
                "nvim-treesitter/nvim-treesitter".into(),
                "nvim-tree/nvim-web-devicons".into(),
            ],
            tags: vec!["lsp".into(), "code-actions".into(), "ui".into()],
            stars_hint: 3600,
            branch: None,
            trigger: LazyTrigger::Event("LspAttach".into()),
            opts_lua: Some("{}".into()),
            accent_rgb: (116, 199, 236),
            motif: PreviewMotif::LspDiagnostics,
            is_custom: false,
        },
        // UI (3)
        PluginEntry {
            owner: "folke".into(),
            name: "noice.nvim".into(),
            category: Category::Ui,
            description: "Rediseña cmdline, mensajes y progreso LSP en vistas flotantes modernas con resaltado Treesitter e historial filtrable.".into(),
            dependencies: vec![
                "MunifTanjim/nui.nvim".into(),
                "rcarriga/nvim-notify".into(),
            ],
            tags: vec!["ui".into(), "cmdline".into(), "notifications".into()],
            stars_hint: 4800,
            branch: None,
            trigger: LazyTrigger::Event("VeryLazy".into()),
            opts_lua: Some("{ lsp = { override = { [\"vim.lsp.util.convert_input_to_markdown_lines\"] = true } } }".into()),
            accent_rgb: (203, 166, 247),
            motif: PreviewMotif::FloatingUi,
            is_custom: false,
        },
        PluginEntry {
            owner: "MeanderingProgrammer".into(),
            name: "render-markdown.nvim".into(),
            category: Category::Ui,
            description: "Renderiza encabezados, tablas, callouts, checkboxes y bloques de código Markdown directamente en el buffer de Neovim.".into(),
            dependencies: vec![
                "nvim-treesitter/nvim-treesitter".into(),
                "nvim-tree/nvim-web-devicons".into(),
            ],
            tags: vec!["markdown".into(), "ui".into(), "docs".into()],
            stars_hint: 2800,
            branch: None,
            trigger: LazyTrigger::Event("VeryLazy".into()),
            opts_lua: Some("{}".into()),
            accent_rgb: (148, 226, 213),
            motif: PreviewMotif::FloatingUi,
            is_custom: false,
        },
        PluginEntry {
            owner: "rcarriga".into(),
            name: "nvim-notify".into(),
            category: Category::Ui,
            description: "Gestor de notificaciones animadas en ventanas flotantes con niveles de severidad, historial Telescope y etapas configurables.".into(),
            dependencies: vec![],
            tags: vec!["notifications".into(), "ui".into(), "float".into()],
            stars_hint: 3800,
            branch: None,
            trigger: LazyTrigger::Event("VeryLazy".into()),
            opts_lua: Some("{ background_colour = \"#000000\", timeout = 2500 }".into()),
            accent_rgb: (250, 179, 135),
            motif: PreviewMotif::FloatingUi,
            is_custom: false,
        },
        // Editing (3)
        PluginEntry {
            owner: "kylechui".into(),
            name: "nvim-surround".into(),
            category: Category::Editing,
            description: "Agrega, reemplaza o elimina pares de comillas, paréntesis, corchetes y etiquetas HTML/JSX con combinaciones ergonómicas (ys, cs, ds).".into(),
            dependencies: vec![],
            tags: vec!["surround".into(), "editing".into(), "motions".into()],
            stars_hint: 3500,
            branch: None,
            trigger: LazyTrigger::Event("VeryLazy".into()),
            opts_lua: Some("{}".into()),
            accent_rgb: (166, 227, 161),
            motif: PreviewMotif::SyntaxEditing,
            is_custom: false,
        },
        PluginEntry {
            owner: "windwp".into(),
            name: "nvim-ts-autotag".into(),
            category: Category::Editing,
            description: "Cierra y renombra automáticamente etiquetas HTML, XML, JSX, TSX, Vue, Svelte y Astro usando el árbol sintáctico de Treesitter.".into(),
            dependencies: vec!["nvim-treesitter/nvim-treesitter".into()],
            tags: vec!["html".into(), "jsx".into(), "treesitter".into()],
            stars_hint: 2100,
            branch: None,
            trigger: LazyTrigger::Event("InsertEnter".into()),
            opts_lua: Some("{}".into()),
            accent_rgb: (249, 226, 175),
            motif: PreviewMotif::SyntaxEditing,
            is_custom: false,
        },
        PluginEntry {
            owner: "Wansmer".into(),
            name: "treesj".into(),
            category: Category::Editing,
            description: "Divide o une bloques de código (arrays, argumentos, objetos, tablas Lua, structs Rust) en una o múltiples líneas vía Treesitter.".into(),
            dependencies: vec!["nvim-treesitter/nvim-treesitter".into()],
            tags: vec!["split-join".into(), "refactor".into(), "treesitter".into()],
            stars_hint: 1500,
            branch: None,
            trigger: LazyTrigger::Cmd(vec!["TSJToggle".into()]),
            opts_lua: Some("{ use_default_keymaps = false }".into()),
            accent_rgb: (180, 190, 254),
            motif: PreviewMotif::SyntaxEditing,
            is_custom: false,
        },
        // Navigation (3)
        PluginEntry {
            owner: "folke".into(),
            name: "flash.nvim".into(),
            category: Category::Navigation,
            description: "Navegación relámpago por pantalla mediante etiquetas de salto, búsqueda incremental mejorada y selección de nodos Treesitter.".into(),
            dependencies: vec![],
            tags: vec!["motion".into(), "jump".into(), "navigation".into()],
            stars_hint: 2900,
            branch: None,
            trigger: LazyTrigger::Event("VeryLazy".into()),
            opts_lua: Some("{}".into()),
            accent_rgb: (249, 226, 175),
            motif: PreviewMotif::JumpNavigation,
            is_custom: false,
        },
        PluginEntry {
            owner: "ThePrimeagen".into(),
            name: "harpoon".into(),
            category: Category::Navigation,
            description: "Marcadores persistentes por directorio de proyecto para saltar al instante entre los 4–5 archivos que estás editando activamente.".into(),
            dependencies: vec!["nvim-lua/plenary.nvim".into()],
            tags: vec!["bookmarks".into(), "files".into(), "harpoon2".into()],
            stars_hint: 7600,
            branch: Some("harpoon2".into()),
            trigger: LazyTrigger::Event("VeryLazy".into()),
            opts_lua: None,
            accent_rgb: (137, 220, 235),
            motif: PreviewMotif::JumpNavigation,
            is_custom: false,
        },
        PluginEntry {
            owner: "stevearc".into(),
            name: "oil.nvim".into(),
            category: Category::Navigation,
            description: "Explorador de archivos que convierte directorios en buffers editables: renombrá, mové, copiá o creá archivos como texto normal.".into(),
            dependencies: vec!["nvim-tree/nvim-web-devicons".into()],
            tags: vec!["file-explorer".into(), "buffer".into(), "navigation".into()],
            stars_hint: 4900,
            branch: None,
            trigger: LazyTrigger::Cmd(vec!["Oil".into()]),
            opts_lua: Some("{ view_options = { show_hidden = true } }".into()),
            accent_rgb: (166, 227, 161),
            motif: PreviewMotif::JumpNavigation,
            is_custom: false,
        },
        // Git (2)
        PluginEntry {
            owner: "kdheepak".into(),
            name: "lazygit.nvim".into(),
            category: Category::Git,
            description: "Lanza LazyGit en una ventana flotante nativa de Neovim para staging interactivo, commits, rebases y ramas sin salir del editor.".into(),
            dependencies: vec!["nvim-lua/plenary.nvim".into()],
            tags: vec!["git".into(), "lazygit".into(), "tui".into()],
            stars_hint: 3200,
            branch: None,
            trigger: LazyTrigger::Cmd(vec!["LazyGit".into(), "LazyGitCurrentFile".into()]),
            opts_lua: None,
            accent_rgb: (250, 179, 135),
            motif: PreviewMotif::GitDiff,
            is_custom: false,
        },
        PluginEntry {
            owner: "sindrets".into(),
            name: "diffview.nvim".into(),
            category: Category::Git,
            description: "Interfaz dedicada en pestañas para inspeccionar git diffs completos, historial de commits por archivo y resolución de conflictos 3-way.".into(),
            dependencies: vec!["nvim-lua/plenary.nvim".into()],
            tags: vec!["git".into(), "diff".into(), "merge".into()],
            stars_hint: 4300,
            branch: None,
            trigger: LazyTrigger::Cmd(vec!["DiffviewOpen".into(), "DiffviewFileHistory".into()]),
            opts_lua: Some("{}".into()),
            accent_rgb: (166, 227, 161),
            motif: PreviewMotif::GitDiff,
            is_custom: false,
        },
        // AI (2)
        PluginEntry {
            owner: "olimorris".into(),
            name: "codecompanion.nvim".into(),
            category: Category::Ai,
            description: "Chat AI integrado, edición inline asistida y flujos agentic con herramientas directamente en buffers nativos de Neovim.".into(),
            dependencies: vec![
                "nvim-lua/plenary.nvim".into(),
                "nvim-treesitter/nvim-treesitter".into(),
            ],
            tags: vec!["ai".into(), "llm".into(), "assistant".into()],
            stars_hint: 3100,
            branch: None,
            trigger: LazyTrigger::Cmd(vec!["CodeCompanion".into(), "CodeCompanionChat".into()]),
            opts_lua: Some("{}".into()),
            accent_rgb: (203, 166, 247),
            motif: PreviewMotif::AiAssistant,
            is_custom: false,
        },
        PluginEntry {
            owner: "Exafunction".into(),
            name: "windsurf.nvim".into(),
            category: Category::Ai,
            description: "Autocompletado AI rápido con texto virtual inline y soporte multi-lenguaje para Neovim (evolución oficial de codeium.nvim).".into(),
            dependencies: vec![
                "nvim-lua/plenary.nvim".into(),
                "hrsh7th/nvim-cmp".into(),
            ],
            tags: vec!["ai".into(), "completion".into(), "inline".into()],
            stars_hint: 2400,
            branch: None,
            trigger: LazyTrigger::Event("InsertEnter".into()),
            opts_lua: None,
            accent_rgb: (148, 226, 213),
            motif: PreviewMotif::AiAssistant,
            is_custom: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curated_catalog_has_at_least_twelve_real_plugins_across_categories() {
        let plugins = embedded_catalog();
        assert!(plugins.len() >= 12, "expected >=12 plugins, got {}", plugins.len());

        for required in [
            Category::Lsp,
            Category::Ui,
            Category::Editing,
            Category::Navigation,
            Category::Git,
            Category::Ai,
        ] {
            assert!(
                plugins.iter().any(|p| p.category == required),
                "missing category {:?}",
                required
            );
        }
    }

    #[test]
    fn parse_repo_spec_accepts_valid_and_rejects_traversal_or_malformed() {
        assert_eq!(
            parse_repo_spec("folke/flash.nvim").unwrap(),
            ("folke".to_string(), "flash.nvim".to_string())
        );
        assert_eq!(
            parse_repo_spec("https://github.com/stevearc/oil.nvim.git").unwrap(),
            ("stevearc".to_string(), "oil.nvim".to_string())
        );

        for invalid in [
            "",
            "onlyowner",
            "../evil",
            "owner/../evil",
            "owner/repo/extra",
            "owner/..",
            "./repo",
            "owner/re po",
        ] {
            assert!(
                parse_repo_spec(invalid).is_err(),
                "expected error for invalid spec: {invalid}"
            );
        }
    }

    #[test]
    fn filtering_combines_category_and_case_insensitive_search() {
        let plugins = embedded_catalog();
        let git_only: Vec<_> = plugins
            .iter()
            .filter(|p| p.matches_filter(Category::Git, ""))
            .collect();
        assert_eq!(git_only.len(), 2);

        let flash: Vec<_> = plugins
            .iter()
            .filter(|p| p.matches_filter(Category::All, "FLASH"))
            .collect();
        assert_eq!(flash.len(), 1);
        assert_eq!(flash[0].repo_id(), "folke/flash.nvim");
    }

    #[test]
    fn cache_store_persists_metadata_images_and_custom_plugins_in_isolated_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CacheStore::new(tmp.path().join("cache"));

        let custom = PluginEntry::from_custom_repo("echasnovski/mini.nvim").unwrap();
        store.save_custom_plugins(std::slice::from_ref(&custom)).unwrap();
        let loaded_custom = store.load_custom_plugins();
        assert_eq!(loaded_custom.len(), 1);
        assert_eq!(loaded_custom[0].repo_id(), "echasnovski/mini.nvim");

        let img_path = store
            .save_image_bytes(&custom.cache_slug(), &[137, 80, 78, 71])
            .unwrap();
        assert!(img_path.is_file());

        let meta = CachedRepoMetadata {
            repo_id: custom.repo_id(),
            description: Some("Mini modules".into()),
            stars: 6500,
            topics: vec!["neovim".into()],
            default_branch: Some("main".into()),
            fetched_at_unix: 1_700_000_000,
            image_path: None,
        };
        store.save_metadata(&custom.cache_slug(), &meta).unwrap();

        let roundtrip = store.load_metadata(&custom.cache_slug()).unwrap();
        assert_eq!(roundtrip.stars, 6500);
        assert_eq!(roundtrip.image_path, Some(img_path));
    }
}
