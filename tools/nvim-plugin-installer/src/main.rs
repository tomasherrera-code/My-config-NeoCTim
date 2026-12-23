pub mod app;
pub mod catalog;
pub mod image_preview;
pub mod installer;
pub mod rowcol_diacritics;
pub mod ui;

use std::io::{self, IsTerminal, Stdout, Write};
use std::panic;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use crossterm::{
    cursor::Show,
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::app::App;
use crate::catalog::CacheStore;
use crate::image_preview::{GraphicsProtocol, TerminalCapabilities};

fn restore_terminal_best_effort(clear_kitty: bool) {
    let _ = disable_raw_mode();
    let mut stdout = io::stdout();
    if clear_kitty {
        let _ = stdout.write_all(b"\x1b_Ga=d,d=A,q=2;\x1b\\");
    }
    let _ = execute!(stdout, LeaveAlternateScreen, Show);
    let _ = stdout.flush();
}

fn install_panic_hook(clear_kitty: bool) {
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        restore_terminal_best_effort(clear_kitty);
        original_hook(panic_info);
    }));
}

struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    clear_kitty: bool,
}

impl TerminalGuard {
    fn enter(clear_kitty: bool) -> Result<Self> {
        enable_raw_mode().context("No se pudo activar raw mode en el terminal")?;
        let mut stdout = io::stdout();
        if let Err(err) = execute!(stdout, EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(err).context("No se pudo abrir Alternate Screen");
        }

        let backend = CrosstermBackend::new(stdout);
        match Terminal::new(backend) {
            Ok(mut terminal) => {
                let _ = terminal.clear();
                Ok(Self {
                    terminal,
                    clear_kitty,
                })
            }
            Err(err) => {
                restore_terminal_best_effort(clear_kitty);
                Err(err).context("No se pudo inicializar ratatui::Terminal")
            }
        }
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = self.terminal.show_cursor();
        restore_terminal_best_effort(self.clear_kitty);
    }
}

fn run_event_loop(guard: &mut TerminalGuard, app: &mut App) -> Result<()> {
    let mut dirty = true;

    while !app.should_quit {
        if app.poll_async_events() {
            dirty = true;
        }

        if dirty {
            guard
                .terminal
                .draw(|frame| ui::draw(frame, app))
                .context("Error al renderizar frame TUI")?;

            if let (Some(plugin), Some(rect)) = (app.selected_plugin().cloned(), app.last_preview_rect)
            {
                let caps = app.capabilities.clone();
                let mode = app.preview_mode;
                let modal_open = app.modal.is_some();
                let mut stdout = io::stdout();
                let _ = app.preview_cache.sync_native_overlay(
                    &mut stdout,
                    &plugin,
                    &caps,
                    mode,
                    rect,
                    modal_open,
                );
                let _ = app.preview_cache.sync_kitty_placeholders(
                    &plugin,
                    &caps,
                    mode,
                    rect,
                    modal_open,
                );
            }
            dirty = false;
        }

        if event::poll(Duration::from_millis(60)).context("Error consultando eventos de teclado")? {
            match event::read().context("Error leyendo evento de terminal")? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    app.handle_key(key);
                    dirty = true;
                }
                Event::Resize(_, _) => {
                    app.preview_cache.invalidate_native_overlay();
                    dirty = true;
                }
                _ => {}
            }
        }
    }

    Ok(())
}

fn main() -> Result<()> {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        bail!(
            "nvim-plugin-installer requiere un TTY interactivo (ejecutalo en tu terminal o mediante termopen en Neovim)."
        );
    }

    let capabilities = TerminalCapabilities::detect();
    let clear_kitty = capabilities.effective_protocol == GraphicsProtocol::Kitty;
    install_panic_hook(clear_kitty);

    let cache_store = CacheStore::default_location();
    let mut app = App::new(cache_store, capabilities);
    let mut guard = TerminalGuard::enter(clear_kitty)?;

    let result = run_event_loop(&mut guard, &mut app);
    app.preview_cache.cleanup_kitty_placeholders();
    result
}
