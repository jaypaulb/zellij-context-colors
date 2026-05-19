mod color;
mod config;
mod context_key;
mod palette;
mod ssh_parser;
mod state;

use crate::color::Rgba;
use crate::config::Config;
use crate::context_key::ContextKey;
use crate::palette::deterministic_color;
use crate::state::PaneContext;

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use zellij_tile::prelude::*;

const CONFIG_RELPATH: &str = ".config/zellij/context-colors.toml";

#[derive(Default)]
struct State {
    permissions_granted: bool,
    config: Config,
    config_path: PathBuf,
    panes: HashMap<u32, PaneContext>,
    local_host: String,
    home: String,
    permissions_pending: bool,
}

impl ZellijPlugin for State {
    fn load(&mut self, _configuration: BTreeMap<String, String>) {
        self.home = std::env::var("HOME").unwrap_or_else(|_| "/".to_string());
        self.local_host = std::env::var("HOSTNAME")
            .or_else(|_| std::env::var("HOST"))
            .unwrap_or_else(|_| "local".to_string());
        self.config_path = PathBuf::from(&self.home).join(CONFIG_RELPATH);
        self.config = Config::load_from(&self.config_path).unwrap_or_default();

        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
        ]);
        subscribe(&[
            EventType::PermissionRequestResult,
            EventType::PaneUpdate,
            EventType::PaneClosed,
        ]);
        self.permissions_pending = true;
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(PermissionStatus::Granted) => {
                self.permissions_granted = true;
                self.permissions_pending = false;
                set_selectable(false);
            }
            Event::PermissionRequestResult(PermissionStatus::Denied) => {
                self.permissions_pending = false;
                eprintln!("zellij-context-colors: permissions denied; plugin idle");
            }
            Event::PaneUpdate(manifest) if self.permissions_granted => {
                self.handle_pane_update(manifest);
            }
            Event::PaneClosed(PaneId::Terminal(pane_id)) => {
                self.panes.remove(&pane_id);
            }
            _ => {}
        }
        false
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        // Handled in Task 9; placeholder until then.
        let _ = pipe_message;
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {}
}

impl State {
    fn handle_pane_update(&mut self, manifest: PaneManifest) {
        let local_host = self.local_host.clone();
        let home = self.home.clone();
        for (_, panes) in manifest.panes {
            for info in panes {
                if info.is_plugin {
                    continue;
                }
                let pane_id = info.id;
                let lh = local_host.clone();
                self.panes.entry(pane_id).or_insert_with(|| {
                    PaneContext::new(lh, "~".to_string())
                });

                // Drive the SSH-detection state machine from terminal_command.
                // terminal_command is a single space-separated string of argv.
                if let Some(cmd) = &info.terminal_command {
                    let argv: Vec<String> = cmd
                        .split_whitespace()
                        .map(|s| s.to_string())
                        .collect();
                    if let Some(ctx) = self.panes.get_mut(&pane_id) {
                        ctx.on_command_changed(&argv);
                    }
                }

                // Best-effort cwd extraction from pane title.
                // Many shells set OSC 7 / title to contain the working directory.
                // Common title formats: "user@host: /path" or just "/path".
                // We normalise whatever looks path-like (starts with / or ~).
                let raw_title = &info.title;
                if let Some(cwd_candidate) = extract_cwd_from_title(raw_title) {
                    let normalised = ContextKey::normalise_cwd(&cwd_candidate, &home);
                    if let Some(ctx) = self.panes.get_mut(&pane_id) {
                        ctx.on_cwd_changed(normalised);
                    }
                }

                self.apply(pane_id);
            }
        }
    }

    fn ensure_pane(&mut self, pane_id: u32) {
        let local_host = self.local_host.clone();
        self.panes.entry(pane_id).or_insert_with(|| {
            PaneContext::new(local_host, "~".to_string())
        });
    }

    fn with_pane<F: FnOnce(&mut PaneContext)>(&mut self, pane_id: u32, f: F) {
        self.ensure_pane(pane_id);
        if let Some(ctx) = self.panes.get_mut(&pane_id) {
            f(ctx);
        }
    }

    fn apply(&mut self, pane_id: u32) {
        let Some(ctx) = self.panes.get_mut(&pane_id) else {
            return;
        };
        let key = ctx.key().to_string();
        let color = match self.config.colors.get(&key) {
            Some(c) => *c,
            None => {
                let c = deterministic_color(&key);
                self.config.colors.insert(key.clone(), c);
                if let Err(e) = self.config.save_to(&self.config_path) {
                    eprintln!("zellij-context-colors: failed to save config: {e}");
                }
                c
            }
        };
        if ctx.last_color == Some(color) {
            return;
        }
        ctx.last_color = Some(color);
        // zellij-tile 0.41 has no set_pane_color API; we embed the color
        // in the pane title as a visual indicator until the API is available.
        rename_terminal_pane(pane_id, color_prefix(color));
    }
}

/// Extract a cwd candidate from a pane title string.
/// Handles common shell title formats, e.g.:
///   "user@host: /some/path"  → "/some/path"
///   "~/Projects/foo"         → "~/Projects/foo"
///   "/tmp"                   → "/tmp"
///   "bash"                   → None
fn extract_cwd_from_title(title: &str) -> Option<String> {
    // "user@host: /path" — take everything after the last ": "
    if let Some(after_colon) = title.rsplit(": ").next() {
        let candidate = after_colon.trim();
        if candidate.starts_with('/') || candidate.starts_with('~') {
            return Some(candidate.to_string());
        }
    }
    // Plain path (starts with / or ~)
    let t = title.trim();
    if t.starts_with('/') || t.starts_with('~') {
        return Some(t.to_string());
    }
    None
}

/// Format a color as a short pane-title prefix, e.g. "[#1A2B3C] ".
fn color_prefix(color: Rgba) -> String {
    format!("[{}] ", color.to_rgb_hex())
}

register_plugin!(State);
