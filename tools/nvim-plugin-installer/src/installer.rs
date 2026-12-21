use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process;

use thiserror::Error;

use crate::catalog::{LazyTrigger, PluginEntry};

pub const DEFAULT_PLUGINS_DIR: &str = "~/.config/nvim/lua/plugins";

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("Nombre de archivo inválido '{0}': solo se permiten letras, números, '-', '_' o '.' sin rutas ('../' prohibido)")]
    InvalidFileName(String),
    #[error("Carpeta destino inválida '{0}': no se permite traversal ('..') ni rutas vacías")]
    InvalidTargetDir(String),
    #[error("No se pudo resolver '~' (variable HOME no definida)")]
    HomeNotFound,
    #[error("El archivo '{0}' ya existe")]
    AlreadyExists(PathBuf),
    #[error("Error de escritura en '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, Clone)]
pub struct InstallRequest {
    pub plugin: PluginEntry,
    pub target_dir_input: String,
    pub filename_input: String,
}

#[derive(Debug, Clone)]
pub struct InstallOutcome {
    pub written_path: PathBuf,
    pub overwritten: bool,
    pub lua_content: String,
}

pub fn default_filename_for_plugin(plugin: &PluginEntry) -> String {
    let raw = plugin
        .name
        .trim_end_matches(".nvim")
        .trim_end_matches(".lua")
        .trim_start_matches("nvim-")
        .to_lowercase();

    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();

    let stem = cleaned.trim_matches('-');
    if stem.is_empty() {
        "plugin.lua".to_string()
    } else {
        format!("{stem}.lua")
    }
}

pub fn sanitize_lua_filename(input: &str) -> Result<String, InstallError> {
    let trimmed = input.trim();
    if trimmed.is_empty()
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.contains('\0')
    {
        return Err(InstallError::InvalidFileName(input.to_string()));
    }

    let with_ext = if trimmed.ends_with(".lua") {
        trimmed.to_string()
    } else {
        format!("{trimmed}.lua")
    };

    let stem = with_ext.trim_end_matches(".lua");
    if stem.is_empty() || stem.starts_with('.') {
        return Err(InstallError::InvalidFileName(input.to_string()));
    }

    if !stem
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err(InstallError::InvalidFileName(input.to_string()));
    }

    let mut comps = Path::new(&with_ext).components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(_)), None) => Ok(with_ext),
        _ => Err(InstallError::InvalidFileName(input.to_string())),
    }
}

pub fn expand_target_dir(
    target_dir_input: &str,
    home_override: Option<&Path>,
) -> Result<PathBuf, InstallError> {
    let trimmed = target_dir_input.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err(InstallError::InvalidTargetDir(target_dir_input.to_string()));
    }

    let expanded = if trimmed == "~" || trimmed.starts_with("~/") {
        let home = match home_override {
            Some(p) => p.to_path_buf(),
            None => env::var_os("HOME")
                .map(PathBuf::from)
                .ok_or(InstallError::HomeNotFound)?,
        };
        if trimmed == "~" {
            home
        } else {
            home.join(&trimmed[2..])
        }
    } else {
        PathBuf::from(trimmed)
    };

    for comp in expanded.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(InstallError::InvalidTargetDir(target_dir_input.to_string()));
        }
    }

    Ok(expanded)
}

pub fn resolve_install_path(
    target_dir_input: &str,
    filename_input: &str,
    home_override: Option<&Path>,
) -> Result<(PathBuf, String, PathBuf), InstallError> {
    let dir = expand_target_dir(target_dir_input, home_override)?;
    let filename = sanitize_lua_filename(filename_input)?;
    let full = dir.join(&filename);
    Ok((dir, filename, full))
}

pub fn is_plugin_installed(
    plugin: &PluginEntry,
    target_dir_input: &str,
    home_override: Option<&Path>,
) -> bool {
    let filename = default_filename_for_plugin(plugin);
    let Ok((_, _, full)) = resolve_install_path(target_dir_input, &filename, home_override) else {
        return false;
    };
    full.is_file()
}

fn escape_lua_str(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ")
}

pub fn generate_lazy_spec(plugin: &PluginEntry) -> String {
    let mut lines = Vec::new();
    lines.push(format!(
        "-- Plugin: {} ({})",
        plugin.repo_id(),
        plugin.category.label()
    ));
    lines.push("---@type NvPluginSpec".to_string());
    lines.push("return {".to_string());
    lines.push(format!("  \"{}\",", escape_lua_str(&plugin.repo_id())));

    if let Some(branch) = &plugin.branch {
        lines.push(format!("  branch = \"{}\",", escape_lua_str(branch)));
    }

    match &plugin.trigger {
        LazyTrigger::Event(ev) => {
            lines.push(format!("  event = \"{}\",", escape_lua_str(ev)));
        }
        LazyTrigger::Cmd(cmds) if cmds.len() == 1 => {
            lines.push(format!("  cmd = \"{}\",", escape_lua_str(&cmds[0])));
        }
        LazyTrigger::Cmd(cmds) if !cmds.is_empty() => {
            let quoted: Vec<String> = cmds
                .iter()
                .map(|c| format!("\"{}\"", escape_lua_str(c)))
                .collect();
            lines.push(format!("  cmd = {{ {} }},", quoted.join(", ")));
        }
        LazyTrigger::Cmd(_) | LazyTrigger::Startup => {
            lines.push("  lazy = false,".to_string());
        }
    }

    if !plugin.dependencies.is_empty() {
        lines.push("  dependencies = {".to_string());
        for dep in &plugin.dependencies {
            lines.push(format!("    \"{}\",", escape_lua_str(dep)));
        }
        lines.push("  },".to_string());
    }

    if let Some(opts) = &plugin.opts_lua {
        lines.push(format!("  opts = {},", opts.trim()));
    }

    lines.push("}".to_string());
    lines.push(String::new());
    lines.join("\n")
}

pub fn install_plugin_spec(
    req: &InstallRequest,
    allow_overwrite: bool,
    home_override: Option<&Path>,
) -> Result<InstallOutcome, InstallError> {
    let (target_dir, filename, full_path) =
        resolve_install_path(&req.target_dir_input, &req.filename_input, home_override)?;

    let existed = fs::symlink_metadata(&full_path).is_ok();
    if existed && !allow_overwrite {
        return Err(InstallError::AlreadyExists(full_path));
    }

    fs::create_dir_all(&target_dir).map_err(|source| InstallError::Io {
        path: target_dir.clone(),
        source,
    })?;

    let lua_content = generate_lazy_spec(&req.plugin);
    let tmp_name = format!(".{filename}.tmp-{}", process::id());
    let tmp_path = target_dir.join(tmp_name);

    let write_res = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp_path)?;
        file.write_all(lua_content.as_bytes())?;
        file.sync_all()?;
        fs::rename(&tmp_path, &full_path)?;
        Ok(())
    })();

    if let Err(source) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(InstallError::Io {
            path: full_path,
            source,
        });
    }

    Ok(InstallOutcome {
        written_path: full_path,
        overwritten: existed,
        lua_content,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::embedded_catalog;

    #[test]
    fn sanitize_filename_normalizes_extension_and_blocks_path_traversal() {
        assert_eq!(sanitize_lua_filename("flash").unwrap(), "flash.lua");
        assert_eq!(sanitize_lua_filename("flash.lua").unwrap(), "flash.lua");
        assert_eq!(
            sanitize_lua_filename("render-markdown_v2.lua").unwrap(),
            "render-markdown_v2.lua"
        );

        for bad in [
            "",
            ".lua",
            ".hidden.lua",
            "../evil.lua",
            "..\\evil.lua",
            "sub/evil.lua",
            "..",
            "/",
            "bad name.lua",
            "evil\0.lua",
        ] {
            assert!(
                sanitize_lua_filename(bad).is_err(),
                "expected filename rejection for: {bad}"
            );
        }
    }

    #[test]
    fn expand_target_dir_supports_tilde_and_rejects_parent_traversal() {
        let tmp = tempfile::tempdir().unwrap();
        let resolved = expand_target_dir(DEFAULT_PLUGINS_DIR, Some(tmp.path())).unwrap();
        assert_eq!(resolved, tmp.path().join(".config/nvim/lua/plugins"));

        assert!(expand_target_dir("~/../../etc", Some(tmp.path())).is_err());
        assert!(expand_target_dir("/tmp/../etc", Some(tmp.path())).is_err());
        assert!(expand_target_dir("   ", Some(tmp.path())).is_err());
    }

    #[test]
    fn install_writes_valid_lazy_spec_and_enforces_overwrite_confirmation() {
        let tmp = tempfile::tempdir().unwrap();
        let plugin = embedded_catalog()
            .into_iter()
            .find(|p| p.name == "noice.nvim")
            .unwrap();

        let req = InstallRequest {
            plugin: plugin.clone(),
            target_dir_input: DEFAULT_PLUGINS_DIR.to_string(),
            filename_input: "noice".to_string(),
        };

        let first = install_plugin_spec(&req, false, Some(tmp.path())).unwrap();
        assert!(!first.overwritten);
        assert_eq!(
            first.written_path,
            tmp.path().join(".config/nvim/lua/plugins/noice.lua")
        );

        let disk_text = fs::read_to_string(&first.written_path).unwrap();
        assert!(disk_text.contains("return {"));
        assert!(disk_text.contains("\"folke/noice.nvim\""));
        assert!(disk_text.contains("dependencies = {"));
        assert!(disk_text.contains("\"MunifTanjim/nui.nvim\""));
        assert!(is_plugin_installed(&plugin, DEFAULT_PLUGINS_DIR, Some(tmp.path())));

        // Mutate file slightly to prove rejected overwrite leaves bytes untouched
        let sentinel = "-- user edited\nreturn { \"folke/noice.nvim\" }\n";
        fs::write(&first.written_path, sentinel).unwrap();

        let err = install_plugin_spec(&req, false, Some(tmp.path())).unwrap_err();
        assert!(matches!(err, InstallError::AlreadyExists(_)));
        assert_eq!(fs::read_to_string(&first.written_path).unwrap(), sentinel);

        // Confirming overwrite replaces atomically
        let second = install_plugin_spec(&req, true, Some(tmp.path())).unwrap();
        assert!(second.overwritten);
        assert_eq!(
            fs::read_to_string(&second.written_path).unwrap(),
            second.lua_content
        );
    }

    #[test]
    fn rejected_traversal_creates_no_directories_or_files() {
        let tmp = tempfile::tempdir().unwrap();
        let plugin = PluginEntry::from_custom_repo("folke/flash.nvim").unwrap();
        let req = InstallRequest {
            plugin,
            target_dir_input: DEFAULT_PLUGINS_DIR.to_string(),
            filename_input: "../escaped.lua".to_string(),
        };

        assert!(install_plugin_spec(&req, false, Some(tmp.path())).is_err());
        assert!(!tmp.path().join(".config").exists());
        assert!(!tmp.path().join("escaped.lua").exists());
    }
}
