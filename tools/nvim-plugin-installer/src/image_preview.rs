use std::collections::HashMap;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use base64::Engine;
use crossterm::{cursor::MoveTo, queue};
use image::{imageops::FilterType, DynamicImage, ImageFormat, Rgba, RgbaImage};
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
};

use crate::catalog::{PluginEntry, PreviewMotif};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GraphicsProtocol {
    Kitty,
    ITerm2,
    Sixel,
    AnsiUnicode,
}

impl GraphicsProtocol {
    pub fn short_name(self) -> &'static str {
        match self {
            GraphicsProtocol::Kitty => "Kitty",
            GraphicsProtocol::ITerm2 => "iTerm2",
            GraphicsProtocol::Sixel => "Sixel",
            GraphicsProtocol::AnsiUnicode => "ANSI/Unicode",
        }
    }

    pub fn is_native_graphics(self) -> bool {
        matches!(
            self,
            GraphicsProtocol::Kitty | GraphicsProtocol::ITerm2 | GraphicsProtocol::Sixel
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PreviewRenderMode {
    Auto,
    HalfBlock,
    Braille,
}

impl PreviewRenderMode {
    pub fn next(self) -> Self {
        match self {
            PreviewRenderMode::Auto => PreviewRenderMode::HalfBlock,
            PreviewRenderMode::HalfBlock => PreviewRenderMode::Braille,
            PreviewRenderMode::Braille => PreviewRenderMode::Auto,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PreviewRenderMode::Auto => "Auto",
            PreviewRenderMode::HalfBlock => "Half-Block",
            PreviewRenderMode::Braille => "Braille",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalCapabilities {
    pub host_protocol: GraphicsProtocol,
    pub effective_protocol: GraphicsProtocol,
    pub inside_nvim_pty: bool,
    pub inside_multiplexer: bool,
}

impl TerminalCapabilities {
    pub fn detect() -> Self {
        Self::detect_from(|key| env::var(key).ok())
    }

    pub fn detect_from<F>(get_env: F) -> Self
    where
        F: Fn(&str) -> Option<String>,
    {
        let inside_nvim_pty = get_env("NVIM").is_some_and(|v| !v.trim().is_empty());
        let inside_multiplexer = get_env("TMUX").is_some_and(|v| !v.trim().is_empty())
            || get_env("ZELLIJ").is_some_and(|v| !v.trim().is_empty());

        if let Some(forced) = get_env("NVIM_INSTALLER_PROTOCOL") {
            let f = forced.trim().to_ascii_lowercase();
            let proto = match f.as_str() {
                "kitty" => Some(GraphicsProtocol::Kitty),
                "iterm" | "iterm2" => Some(GraphicsProtocol::ITerm2),
                "sixel" => Some(GraphicsProtocol::Sixel),
                "ansi" | "unicode" | "halfblock" | "braille" => Some(GraphicsProtocol::AnsiUnicode),
                _ => None,
            };
            if let Some(p) = proto {
                return Self {
                    host_protocol: p,
                    effective_protocol: p,
                    inside_nvim_pty,
                    inside_multiplexer,
                };
            }
        }

        let term = get_env("TERM").unwrap_or_default().to_ascii_lowercase();
        let term_program = get_env("TERM_PROGRAM")
            .unwrap_or_default()
            .to_ascii_lowercase();
        let lc_terminal = get_env("LC_TERMINAL")
            .unwrap_or_default()
            .to_ascii_lowercase();

        let host_protocol = if get_env("KITTY_WINDOW_ID").is_some()
            || term.contains("kitty")
            || term_program == "ghostty"
            || get_env("GHOSTTY_RESOURCES_DIR").is_some()
        {
            GraphicsProtocol::Kitty
        } else if term_program.contains("iterm")
            || lc_terminal.contains("iterm")
            || term_program == "wezterm"
            || get_env("WEZTERM_EXECUTABLE").is_some()
        {
            GraphicsProtocol::ITerm2
        } else if term.starts_with("foot")
            || term.contains("mlterm")
            || term.contains("yaft")
            || get_env("SIO_SIXEL").is_some()
        {
            GraphicsProtocol::Sixel
        } else {
            GraphicsProtocol::AnsiUnicode
        };

        // Neovim's built-in libvterm PTY (termopen) and standard multiplexers do not forward
        // raw graphics escape sequences directly into cell buffers without corruption; degrade
        // gracefully to crisp Truecolor Unicode/Braille cells automatically.
        let effective_protocol = if inside_nvim_pty || inside_multiplexer {
            GraphicsProtocol::AnsiUnicode
        } else {
            host_protocol
        };

        Self {
            host_protocol,
            effective_protocol,
            inside_nvim_pty,
            inside_multiplexer,
        }
    }

    pub fn active_badge(&self, mode: PreviewRenderMode) -> String {
        match mode {
            PreviewRenderMode::HalfBlock => "ANSI Half-Block".to_string(),
            PreviewRenderMode::Braille => "Unicode Braille".to_string(),
            PreviewRenderMode::Auto => {
                if self.effective_protocol.is_native_graphics() {
                    format!("{} Protocol", self.effective_protocol.short_name())
                } else if self.inside_nvim_pty && self.host_protocol.is_native_graphics() {
                    format!("ANSI Half-Block (Neovim PTY • {})", self.host_protocol.short_name())
                } else if self.inside_nvim_pty {
                    "ANSI Half-Block (Neovim PTY)".to_string()
                } else {
                    "ANSI Half-Block Fallback".to_string()
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
enum DecodedAsset {
    Raster(RgbaImage),
    AnsiLines(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct RenderedLinesKey {
    repo_id: String,
    has_disk_asset: bool,
    width: u16,
    height: u16,
    use_braille: bool,
}

#[derive(Default)]
pub struct PreviewCache {
    assets: HashMap<String, DecodedAsset>,
    rendered_lines: HashMap<RenderedLinesKey, Vec<Line<'static>>>,
    last_native_signature: Option<(String, GraphicsProtocol, Rect)>,
}

impl PreviewCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn invalidate_repo(&mut self, repo_id: &str) {
        self.assets.remove(repo_id);
        self.rendered_lines.retain(|k, _| k.repo_id != repo_id);
        if self
            .last_native_signature
            .as_ref()
            .is_some_and(|(id, _, _)| id == repo_id)
        {
            self.last_native_signature = None;
        }
    }

    pub fn invalidate_native_overlay(&mut self) {
        self.last_native_signature = None;
    }

    /// Preload/decode local image outside of the Ratatui `draw` closure so rendering stays pure.
    pub fn preload_from_disk(&mut self, repo_id: &str, path: &Path) {
        let Ok(bytes) = fs::read(path) else {
            return;
        };

        let is_ansi = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("ansi"));

        if is_ansi {
            if let Ok(text) = String::from_utf8(bytes) {
                let clean_lines: Vec<String> = text
                    .lines()
                    .map(strip_control_except_printable)
                    .collect();
                if !clean_lines.is_empty() {
                    self.invalidate_repo(repo_id);
                    self.assets
                        .insert(repo_id.to_string(), DecodedAsset::AnsiLines(clean_lines));
                }
            }
            return;
        }

        if let Ok(img) = image::load_from_memory(&bytes) {
            self.invalidate_repo(repo_id);
            self.assets
                .insert(repo_id.to_string(), DecodedAsset::Raster(img.to_rgba8()));
        }
    }

    pub fn has_loaded_asset(&self, repo_id: &str) -> bool {
        self.assets.contains_key(repo_id)
    }

    pub fn uses_native_overlay(
        &self,
        caps: &TerminalCapabilities,
        mode: PreviewRenderMode,
        repo_id: &str,
    ) -> bool {
        if mode != PreviewRenderMode::Auto || !caps.effective_protocol.is_native_graphics() {
            return false;
        }
        !matches!(self.assets.get(repo_id), Some(DecodedAsset::AnsiLines(_)))
    }

    pub fn render_fallback_lines(
        &mut self,
        plugin: &PluginEntry,
        area: Rect,
        mode: PreviewRenderMode,
    ) -> Vec<Line<'static>> {
        if area.width == 0 || area.height == 0 {
            return Vec::new();
        }

        let repo_id = plugin.repo_id();
        if let Some(DecodedAsset::AnsiLines(raw_lines)) = self.assets.get(&repo_id) {
            return raw_lines
                .iter()
                .take(usize::from(area.height))
                .map(|s| {
                    let clipped: String = s.chars().take(usize::from(area.width)).collect();
                    Line::from(Span::styled(
                        clipped,
                        Style::default().fg(Color::Rgb(
                            plugin.accent_rgb.0,
                            plugin.accent_rgb.1,
                            plugin.accent_rgb.2,
                        )),
                    ))
                })
                .collect();
        }

        let use_braille = mode == PreviewRenderMode::Braille;
        let has_disk_asset = self.assets.contains_key(&repo_id);
        let key = RenderedLinesKey {
            repo_id: repo_id.clone(),
            has_disk_asset,
            width: area.width,
            height: area.height,
            use_braille,
        };

        if let Some(cached) = self.rendered_lines.get(&key) {
            return cached.clone();
        }

        let base_img = match self.assets.get(&repo_id) {
            Some(DecodedAsset::Raster(img)) => img.clone(),
            _ => generate_motif_canvas(plugin, 96, 48),
        };

        let lines = if use_braille {
            render_rgba_to_braille(&base_img, area.width, area.height)
        } else {
            render_rgba_to_halfblocks(&base_img, area.width, area.height)
        };

        if self.rendered_lines.len() > 96 {
            self.rendered_lines.clear();
        }
        self.rendered_lines.insert(key, lines.clone());
        lines
    }

    /// Emits native Kitty/iTerm2/Sixel graphics directly to `out` after `Terminal::draw` ONLY when
    /// running in native graphics mode and when the target signature changed.
    pub fn sync_native_overlay<W: Write>(
        &mut self,
        out: &mut W,
        plugin: &PluginEntry,
        caps: &TerminalCapabilities,
        mode: PreviewRenderMode,
        area: Rect,
        modal_open: bool,
    ) -> io::Result<()> {
        if modal_open || !self.uses_native_overlay(caps, mode, &plugin.repo_id()) {
            if let Some((_, proto, _)) = self.last_native_signature.take() {
                if proto == GraphicsProtocol::Kitty {
                    out.write_all(b"\x1b_Ga=d,d=A,q=2;\x1b\\")?;
                    out.flush()?;
                }
            }
            return Ok(());
        }

        if area.width < 4 || area.height < 2 {
            return Ok(());
        }

        let sig = (plugin.repo_id(), caps.effective_protocol, area);
        if self.last_native_signature.as_ref() == Some(&sig) {
            return Ok(());
        }

        let img = match self.assets.get(&plugin.repo_id()) {
            Some(DecodedAsset::Raster(r)) => r.clone(),
            _ => generate_motif_canvas(plugin, 240, 120),
        };

        if caps.effective_protocol == GraphicsProtocol::Kitty {
            out.write_all(b"\x1b_Ga=d,d=A,q=2;\x1b\\")?;
        }
        queue!(out, MoveTo(area.x, area.y))?;

        let payload = match caps.effective_protocol {
            GraphicsProtocol::Kitty => encode_kitty_image(&img, area.width, area.height),
            GraphicsProtocol::ITerm2 => encode_iterm2_image(&img, area.width, area.height),
            GraphicsProtocol::Sixel => encode_sixel_image(&img, area.width, area.height),
            GraphicsProtocol::AnsiUnicode => None,
        };

        if let Some(seq) = payload {
            out.write_all(seq.as_bytes())?;
            out.flush()?;
            self.last_native_signature = Some(sig);
        }

        Ok(())
    }
}

fn strip_control_except_printable(line: &str) -> String {
    line.chars()
        .filter(|c| !c.is_control() || *c == '\t')
        .collect()
}

pub fn encode_kitty_image(img: &RgbaImage, cols: u16, rows: u16) -> Option<String> {
    let mut png_bytes = Vec::new();
    DynamicImage::ImageRgba8(img.clone())
        .resize_exact(
            u32::from(cols).saturating_mul(8).clamp(16, 480),
            u32::from(rows).saturating_mul(16).clamp(16, 280),
            FilterType::Triangle,
        )
        .write_to(&mut io::Cursor::new(&mut png_bytes), ImageFormat::Png)
        .ok()?;

    let b64 = base64::engine::general_purpose::STANDARD.encode(&png_bytes);
    let chunks: Vec<&[u8]> = b64.as_bytes().chunks(4096).collect();
    let mut out = String::with_capacity(b64.len() + chunks.len() * 32);

    for (idx, chunk) in chunks.iter().enumerate() {
        let more = usize::from(idx + 1 < chunks.len());
        let chunk_str = std::str::from_utf8(chunk).ok()?;
        if idx == 0 {
            let _ = write!(
                out,
                "\x1b_Ga=T,f=100,c={cols},r={rows},C=1,q=2,m={more};{chunk_str}\x1b\\"
            );
        } else {
            let _ = write!(out, "\x1b_Gm={more},q=2;{chunk_str}\x1b\\");
        }
    }
    Some(out)
}

pub fn encode_iterm2_image(img: &RgbaImage, cols: u16, rows: u16) -> Option<String> {
    let mut png_bytes = Vec::new();
    DynamicImage::ImageRgba8(img.clone())
        .resize_exact(
            u32::from(cols).saturating_mul(8).clamp(16, 480),
            u32::from(rows).saturating_mul(16).clamp(16, 280),
            FilterType::Triangle,
        )
        .write_to(&mut io::Cursor::new(&mut png_bytes), ImageFormat::Png)
        .ok()?;

    let b64 = base64::engine::general_purpose::STANDARD.encode(&png_bytes);
    Some(format!(
        "\x1b]1337;File=inline=1;width={cols};height={rows};preserveAspectRatio=0;size={}:{b64}\x07",
        png_bytes.len()
    ))
}

pub fn encode_sixel_image(img: &RgbaImage, cols: u16, rows: u16) -> Option<String> {
    let target_w = u32::from(cols).saturating_mul(6).clamp(12, 240);
    let raw_h = u32::from(rows).saturating_mul(12).clamp(12, 144);
    let target_h = (raw_h / 6).max(1) * 6;

    let resized = DynamicImage::ImageRgba8(img.clone())
        .resize_exact(target_w, target_h, FilterType::Nearest)
        .to_rgba8();

    // Compact 64-color (2 bits per channel: 4x4x4) palette for fast, deterministic Sixel output
    let mut out = String::from("\x1bPq");
    for idx in 0..64u16 {
        let r = ((idx >> 4) & 0x3) * 33;
        let g = ((idx >> 2) & 0x3) * 33;
        let b = (idx & 0x3) * 33;
        let _ = write!(out, "#{idx};2;{r};{g};{b}");
    }

    for band_y in (0..target_h).step_by(6) {
        for color_idx in 0..64u8 {
            let mut band_chars = Vec::with_capacity(target_w as usize);
            let mut any_set = false;
            for x in 0..target_w {
                let mut mask = 0u8;
                for dy in 0..6u32 {
                    let p = resized.get_pixel(x, band_y + dy);
                    let q = ((p[0] >> 6) << 4) | ((p[1] >> 6) << 2) | (p[2] >> 6);
                    if q == color_idx {
                        mask |= 1 << dy;
                    }
                }
                if mask != 0 {
                    any_set = true;
                }
                band_chars.push((b'?' + mask) as char);
            }
            if any_set {
                let _ = write!(out, "#{color_idx}");
                for ch in band_chars {
                    out.push(ch);
                }
                out.push('$');
            }
        }
        out.push('-');
    }
    out.push_str("\x1b\\");
    Some(out)
}

pub fn render_rgba_to_halfblocks(img: &RgbaImage, cols: u16, rows: u16) -> Vec<Line<'static>> {
    if cols == 0 || rows == 0 {
        return Vec::new();
    }
    let px_w = u32::from(cols);
    let px_h = u32::from(rows).saturating_mul(2);
    let resized = DynamicImage::ImageRgba8(img.clone())
        .resize_exact(px_w, px_h, FilterType::Triangle)
        .to_rgba8();

    let mut lines = Vec::with_capacity(usize::from(rows));
    for row in 0..u32::from(rows) {
        let mut spans = Vec::with_capacity(usize::from(cols));
        let y_top = row * 2;
        let y_bot = y_top + 1;
        for x in 0..px_w {
            let top = blend_on_dark(*resized.get_pixel(x, y_top));
            let bot = blend_on_dark(*resized.get_pixel(x, y_bot));
            spans.push(Span::styled(
                "▀",
                Style::default()
                    .fg(Color::Rgb(top.0, top.1, top.2))
                    .bg(Color::Rgb(bot.0, bot.1, bot.2)),
            ));
        }
        lines.push(Line::from(spans));
    }
    lines
}

pub fn render_rgba_to_braille(img: &RgbaImage, cols: u16, rows: u16) -> Vec<Line<'static>> {
    if cols == 0 || rows == 0 {
        return Vec::new();
    }
    let px_w = u32::from(cols).saturating_mul(2);
    let px_h = u32::from(rows).saturating_mul(4);
    let resized = DynamicImage::ImageRgba8(img.clone())
        .resize_exact(px_w, px_h, FilterType::Triangle)
        .to_rgba8();

    // Braille dot bit mapping for (dx, dy) in 2x4 grid
    const DOT_BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];

    let mut lines = Vec::with_capacity(usize::from(rows));
    for cy in 0..u32::from(rows) {
        let mut spans = Vec::with_capacity(usize::from(cols));
        for cx in 0..u32::from(cols) {
            let mut mask = 0u8;
            let mut sum_r = 0u32;
            let mut sum_g = 0u32;
            let mut sum_b = 0u32;
            let mut lit_count = 0u32;

            for dx in 0..2u32 {
                for dy in 0..4u32 {
                    let rgb = blend_on_dark(*resized.get_pixel(cx * 2 + dx, cy * 4 + dy));
                    let lum = (u32::from(rgb.0) * 299
                        + u32::from(rgb.1) * 587
                        + u32::from(rgb.2) * 114)
                        / 1000;
                    if lum > 46 {
                        mask |= DOT_BITS[dx as usize][dy as usize];
                        sum_r += u32::from(rgb.0);
                        sum_g += u32::from(rgb.1);
                        sum_b += u32::from(rgb.2);
                        lit_count += 1;
                    }
                }
            }

            let ch = char::from_u32(0x2800 + u32::from(mask)).unwrap_or('⠀');
            let fg = match (
                sum_r.checked_div(lit_count),
                sum_g.checked_div(lit_count),
                sum_b.checked_div(lit_count),
            ) {
                (Some(r), Some(g), Some(b)) => Color::Rgb(r as u8, g as u8, b as u8),
                _ => Color::Rgb(36, 40, 59),
            };
            spans.push(Span::styled(
                ch.to_string(),
                Style::default().fg(fg).bg(Color::Rgb(17, 19, 28)),
            ));
        }
        lines.push(Line::from(spans));
    }
    lines
}

fn blend_on_dark(px: Rgba<u8>) -> (u8, u8, u8) {
    let a = u16::from(px[3]);
    let bg = (18u16, 20u16, 30u16);
    let r = ((u16::from(px[0]) * a + bg.0 * (255 - a)) / 255) as u8;
    let g = ((u16::from(px[1]) * a + bg.1 * (255 - a)) / 255) as u8;
    let b = ((u16::from(px[2]) * a + bg.2 * (255 - a)) / 255) as u8;
    (r, g, b)
}

fn fill_rect(img: &mut RgbaImage, x0: u32, y0: u32, w: u32, h: u32, color: (u8, u8, u8)) {
    let x_end = x0.saturating_add(w).min(img.width());
    let y_end = y0.saturating_add(h).min(img.height());
    let px = Rgba([color.0, color.1, color.2, 255]);
    for y in y0.min(img.height())..y_end {
        for x in x0.min(img.width())..x_end {
            img.put_pixel(x, y, px);
        }
    }
}

/// Generates a rich procedural Neovim buffer mockup specific to each plugin motif so offline
/// previews always render crisp, distinguishable visual cards without network access.
pub fn generate_motif_canvas(plugin: &PluginEntry, width: u32, height: u32) -> RgbaImage {
    let w = width.max(16);
    let h = height.max(12);
    let mut img = RgbaImage::new(w, h);
    let acc = plugin.accent_rgb;

    // Subtle dark gradient backdrop
    for y in 0..h {
        for x in 0..w {
            let t = (x + y) as u16;
            let r = (18u16 + (u16::from(acc.0) * t) / (u16::try_from((w + h) * 7).unwrap_or(900)))
                .min(52) as u8;
            let g = (21u16 + (u16::from(acc.1) * t) / (u16::try_from((w + h) * 7).unwrap_or(900)))
                .min(58) as u8;
            let b = (32u16 + (u16::from(acc.2) * t) / (u16::try_from((w + h) * 6).unwrap_or(800)))
                .min(76) as u8;
            img.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }

    // Editor frame + top tabbar + bottom statusline
    fill_rect(&mut img, 2, 2, w - 4, 4, (30, 34, 50));
    fill_rect(&mut img, 4, 3, 14, 2, acc);
    fill_rect(&mut img, 20, 3, 12, 2, (72, 80, 110));
    fill_rect(&mut img, 2, h - 5, w - 4, 3, (28, 32, 46));
    fill_rect(&mut img, 2, h - 5, 16, 3, acc);

    // Line-number gutter
    fill_rect(&mut img, 2, 6, 6, h - 11, (24, 27, 40));
    for gy in (8..(h - 7)).step_by(4) {
        fill_rect(&mut img, 4, gy, 2, 2, (76, 84, 116));
    }

    match plugin.motif {
        PreviewMotif::LspDiagnostics => {
            fill_rect(&mut img, 12, 9, w / 3, 2, (137, 180, 250));
            fill_rect(&mut img, 16, 14, w / 4, 2, (198, 208, 245));
            // Diagnostic error line + pill
            fill_rect(&mut img, 16, 19, w / 3, 2, (243, 139, 168));
            fill_rect(&mut img, 18 + w / 3, 18, w / 4, 4, (90, 36, 54));
            fill_rect(&mut img, 20 + w / 3, 19, w / 6, 2, (243, 139, 168));
            // Floating hover doc box
            fill_rect(&mut img, w / 3, 25, w / 2, 13, (36, 42, 62));
            fill_rect(&mut img, w / 3, 25, w / 2, 2, acc);
            fill_rect(&mut img, w / 3 + 4, 30, w / 3, 2, (186, 194, 222));
            fill_rect(&mut img, w / 3 + 4, 34, w / 4, 2, (166, 227, 161));
        }
        PreviewMotif::FloatingUi => {
            // Dimmed code lines behind floating cmdline & toast
            for ry in [10u32, 15, 20, 25, 30] {
                fill_rect(&mut img, 12, ry, w / 2, 2, (56, 62, 86));
            }
            // Centered floating cmdline palette
            let box_w = (w * 3) / 5;
            let bx = (w - box_w) / 2;
            fill_rect(&mut img, bx, 13, box_w, 14, (35, 39, 58));
            fill_rect(&mut img, bx, 13, box_w, 2, acc);
            fill_rect(&mut img, bx + 4, 18, box_w - 10, 2, (205, 214, 244));
            fill_rect(&mut img, bx + 4, 22, box_w / 2, 2, (148, 226, 213));
            // Top-right notification toast
            fill_rect(&mut img, w - w / 3 - 4, 7, w / 3, 8, (44, 49, 72));
            fill_rect(&mut img, w - w / 3 - 4, 7, 3, 8, (250, 179, 135));
        }
        PreviewMotif::SyntaxEditing => {
            // Highlighted surrounding brackets / matching AST nodes
            fill_rect(&mut img, 12, 11, 4, 4, acc);
            fill_rect(&mut img, 18, 12, w / 2, 2, (166, 227, 161));
            fill_rect(&mut img, 20 + w / 2, 11, 4, 4, acc);

            fill_rect(&mut img, 16, 19, 6, 3, (249, 226, 175));
            fill_rect(&mut img, 24, 19, w / 3, 3, (186, 194, 222));
            fill_rect(&mut img, 26 + w / 3, 19, 6, 3, (249, 226, 175));

            fill_rect(&mut img, 16, 27, w / 2, 2, (137, 180, 250));
            fill_rect(&mut img, 12, 33, w / 3, 2, acc);
        }
        PreviewMotif::JumpNavigation => {
            // Left explorer/bookmark rail + jump beacons
            fill_rect(&mut img, 9, 7, w / 4, h - 13, (26, 30, 45));
            for (idx, ry) in [10u32, 15, 20, 25, 30].into_iter().enumerate() {
                let c = if idx == 1 { acc } else { (108, 118, 154) };
                fill_rect(&mut img, 12, ry, w / 5, 2, c);
            }
            let cx = 14 + w / 4;
            for (ry, beacon_x) in [(11u32, cx + 10), (18, cx + 26), (25, cx + 6), (32, cx + 20)] {
                fill_rect(&mut img, cx, ry, w / 2, 2, (88, 96, 128));
                fill_rect(&mut img, beacon_x, ry.saturating_sub(1), 5, 4, (249, 226, 175));
            }
        }
        PreviewMotif::GitDiff => {
            // Split diff hunks (red deletions on left, green additions on right)
            let mid = 10 + (w - 14) / 2;
            fill_rect(&mut img, mid - 1, 7, 2, h - 13, (42, 47, 68));
            fill_rect(&mut img, 12, 10, mid - 16, 2, (120, 130, 166));
            fill_rect(&mut img, 12, 15, mid - 15, 4, (86, 34, 48));
            fill_rect(&mut img, 14, 16, mid - 20, 2, (243, 139, 168));
            fill_rect(&mut img, 12, 22, mid - 15, 4, (86, 34, 48));
            fill_rect(&mut img, 14, 23, mid - 22, 2, (243, 139, 168));

            fill_rect(&mut img, mid + 3, 10, w - mid - 8, 2, (120, 130, 166));
            fill_rect(&mut img, mid + 3, 15, w - mid - 7, 5, (30, 74, 52));
            fill_rect(&mut img, mid + 5, 16, w - mid - 12, 2, (166, 227, 161));
            fill_rect(&mut img, mid + 3, 23, w - mid - 7, 5, (30, 74, 52));
            fill_rect(&mut img, mid + 5, 24, w - mid - 14, 2, (166, 227, 161));
        }
        PreviewMotif::AiAssistant => {
            // Code pane + AI ghost text + right chat sidebar
            let chat_x = (w * 3) / 5;
            fill_rect(&mut img, 12, 10, chat_x - 16, 2, (137, 180, 250));
            fill_rect(&mut img, 16, 15, chat_x - 24, 2, (203, 166, 247));
            // Ghost inline completion lines
            fill_rect(&mut img, 16, 20, chat_x - 20, 2, (94, 118, 136));
            fill_rect(&mut img, 16, 24, chat_x - 26, 2, (94, 118, 136));

            fill_rect(&mut img, chat_x, 7, w - chat_x - 4, h - 13, (29, 33, 50));
            fill_rect(&mut img, chat_x, 7, w - chat_x - 4, 3, acc);
            fill_rect(&mut img, chat_x + 3, 13, w - chat_x - 10, 4, (46, 52, 76));
            fill_rect(&mut img, chat_x + 3, 20, w - chat_x - 10, 6, (40, 60, 78));
            fill_rect(&mut img, chat_x + 3, 29, w - chat_x - 12, 4, acc);
        }
        PreviewMotif::CustomPlugin => {
            fill_rect(&mut img, 14, 10, w - 22, 10, (34, 39, 58));
            fill_rect(&mut img, 14, 10, 4, 10, acc);
            fill_rect(&mut img, 22, 13, w / 2, 3, acc);
            fill_rect(&mut img, 14, 24, w / 3, 3, (148, 226, 213));
            fill_rect(&mut img, 14, 30, (w * 3) / 5, 2, (166, 173, 200));
        }
    }

    img
}

/// Resolves whether a disk image exists for `plugin` and preloads it into `PreviewCache`.
pub fn preload_plugin_image(cache: &mut PreviewCache, plugin: &PluginEntry, image_path: Option<&PathBuf>) {
    if let Some(p) = image_path {
        if p.is_file() {
            cache.preload_from_disk(&plugin.repo_id(), p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::embedded_catalog;

    #[test]
    fn capability_detector_identifies_protocols_and_degrades_inside_nvim_pty() {
        let kitty = TerminalCapabilities::detect_from(|k| match k {
            "KITTY_WINDOW_ID" => Some("1".into()),
            "TERM" => Some("xterm-kitty".into()),
            _ => None,
        });
        assert_eq!(kitty.host_protocol, GraphicsProtocol::Kitty);
        assert_eq!(kitty.effective_protocol, GraphicsProtocol::Kitty);

        // Inside Neovim termopen ($NVIM set), must degrade gracefully to cell-safe AnsiUnicode
        let kitty_in_nvim = TerminalCapabilities::detect_from(|k| match k {
            "KITTY_WINDOW_ID" => Some("1".into()),
            "NVIM" => Some("/run/user/1000/nvim.12345.0".into()),
            _ => None,
        });
        assert_eq!(kitty_in_nvim.host_protocol, GraphicsProtocol::Kitty);
        assert_eq!(kitty_in_nvim.effective_protocol, GraphicsProtocol::AnsiUnicode);
        assert!(kitty_in_nvim.inside_nvim_pty);

        let iterm = TerminalCapabilities::detect_from(|k| match k {
            "TERM_PROGRAM" => Some("WezTerm".into()),
            _ => None,
        });
        assert_eq!(iterm.effective_protocol, GraphicsProtocol::ITerm2);

        let sixel = TerminalCapabilities::detect_from(|k| match k {
            "TERM" => Some("foot-extra".into()),
            _ => None,
        });
        assert_eq!(sixel.effective_protocol, GraphicsProtocol::Sixel);

        let dumb = TerminalCapabilities::detect_from(|k| match k {
            "TERM" => Some("xterm-256color".into()),
            _ => None,
        });
        assert_eq!(dumb.effective_protocol, GraphicsProtocol::AnsiUnicode);
    }

    #[test]
    fn fallback_halfblock_and_braille_never_panic_even_on_tiny_or_zero_areas() {
        let plugin = &embedded_catalog()[0];
        let mut cache = PreviewCache::new();

        for (w, h) in [(0, 0), (1, 0), (0, 1), (1, 1), (12, 4), (48, 12)] {
            let area = Rect::new(0, 0, w, h);
            let hb = cache.render_fallback_lines(plugin, area, PreviewRenderMode::HalfBlock);
            let br = cache.render_fallback_lines(plugin, area, PreviewRenderMode::Braille);
            assert_eq!(hb.len(), if w == 0 || h == 0 { 0 } else { usize::from(h) });
            assert_eq!(br.len(), if w == 0 || h == 0 { 0 } else { usize::from(h) });
        }
    }

    #[test]
    fn native_encoders_produce_well_formed_kitty_iterm2_and_sixel_payloads() {
        let plugin = &embedded_catalog()[0];
        let img = generate_motif_canvas(plugin, 48, 24);

        let kitty = encode_kitty_image(&img, 20, 8).unwrap();
        assert!(kitty.starts_with("\x1b_Ga=T,f=100,"));
        assert!(kitty.ends_with("\x1b\\"));

        let iterm = encode_iterm2_image(&img, 20, 8).unwrap();
        assert!(iterm.starts_with("\x1b]1337;File=inline=1;"));
        assert!(iterm.ends_with('\x07'));

        let sixel = encode_sixel_image(&img, 20, 8).unwrap();
        assert!(sixel.starts_with("\x1bPq"));
        assert!(sixel.ends_with("\x1b\\"));
    }

    #[test]
    fn preloading_corrupt_or_valid_local_images_never_panics() {
        let tmp = tempfile::tempdir().unwrap();
        let plugin = &embedded_catalog()[0];
        let mut cache = PreviewCache::new();

        // Corrupt bytes must be ignored gracefully without panic
        let corrupt = tmp.path().join("corrupt.png");
        fs::write(&corrupt, b"not-a-valid-png").unwrap();
        cache.preload_from_disk(&plugin.repo_id(), &corrupt);
        assert!(!cache.has_loaded_asset(&plugin.repo_id()));

        // Valid PNG loads cleanly
        let valid_path = tmp.path().join("valid.png");
        let img = generate_motif_canvas(plugin, 32, 16);
        DynamicImage::ImageRgba8(img)
            .save_with_format(&valid_path, ImageFormat::Png)
            .unwrap();
        cache.preload_from_disk(&plugin.repo_id(), &valid_path);
        assert!(cache.has_loaded_asset(&plugin.repo_id()));
        let lines = cache.render_fallback_lines(
            plugin,
            Rect::new(0, 0, 16, 6),
            PreviewRenderMode::HalfBlock,
        );
        assert_eq!(lines.len(), 6);
    }
}
