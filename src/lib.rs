mod color;
mod config;
mod context_key;
mod palette;
mod pipe_cmd;
mod ssh_parser;
mod state;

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
            EventType::CwdChanged,
            EventType::CommandChanged,
            EventType::PaneClosed,
        ]);
        self.permissions_pending = true;
    }

    fn update(&mut self, event: Event) -> bool {
        // DIAGNOSTIC: log every relevant event before guards so we can see
        // CommandChanged / CwdChanged that the current guards may be filtering.
        match &event {
            Event::CommandChanged(pid, argv, is_fg, _) => {
                eprintln!(
                    "zctx-diag: CommandChanged pane={pid:?} argv={argv:?} is_foreground={is_fg}"
                );
            }
            Event::CwdChanged(pid, cwd, _) => {
                eprintln!("zctx-diag: CwdChanged pane={pid:?} cwd={cwd:?}");
            }
            Event::PaneUpdate(_) => {
                eprintln!("zctx-diag: PaneUpdate");
            }
            Event::PaneClosed(pid) => {
                eprintln!("zctx-diag: PaneClosed pane={pid:?}");
            }
            _ => {}
        }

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
            Event::CwdChanged(PaneId::Terminal(pane_id), new_cwd, _clients)
                if self.permissions_granted =>
            {
                let normalised = ContextKey::normalise_cwd(
                    &new_cwd.to_string_lossy(),
                    &self.home,
                );
                self.with_pane(pane_id, |ctx| ctx.on_cwd_changed(normalised));
                self.apply(pane_id);
            }
            Event::CommandChanged(PaneId::Terminal(pane_id), argv, _is_foreground, _clients)
                if self.permissions_granted =>
            {
                // is_foreground is intentionally ignored: when SSH exits and
                // the local shell resumes, Zellij emits the shell event with
                // is_foreground=false. Filtering on it would drop the only
                // signal that the SSH session ended, leaving in_ssh stuck.
                // on_command_changed is a no-op for non-ssh argv when not
                // in_ssh, so accepting all CommandChanged events is safe.
                eprintln!(
                    "zctx-diag: dispatching on_command_changed pane={pane_id} argv={argv:?}"
                );
                self.with_pane(pane_id, |ctx| ctx.on_command_changed(&argv));
                self.apply(pane_id);
            }
            Event::PaneClosed(PaneId::Terminal(pane_id)) => {
                self.panes.remove(&pane_id);
            }
            _ => {}
        }
        false
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        if !self.permissions_granted { return false; }
        let Some(payload) = pipe_message.payload else { return false; };
        let Some((color, pane_id)) = pipe_cmd::parse_zctx_payload(&payload) else {
            eprintln!("zellij-context-colors: malformed zctx payload: {payload:?}");
            return false;
        };
        self.ensure_pane(pane_id);
        let key = self.panes[&pane_id].key().to_string();
        self.config.colors.insert(key.clone(), color);
        if let Err(e) = self.config.save_to(&self.config_path) {
            eprintln!("zellij-context-colors: failed to save config: {e}");
        }
        // Re-apply to every pane currently on this key. apply() short-circuits
        // when the new color equals last_color, so this is a no-op for panes
        // that already display the override.
        let matching: Vec<u32> = self.panes.iter()
            .filter(|(_, c)| c.key().to_string() == key)
            .map(|(id, _)| *id).collect();
        for id in matching {
            self.apply(id);
        }
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {}
}

impl State {
    fn handle_pane_update(&mut self, manifest: PaneManifest) {
        let local_host = self.local_host.clone();
        for (_, panes) in manifest.panes {
            for info in panes {
                if info.is_plugin { continue; }
                let pane_id = info.id;
                let lh = local_host.clone();
                self.panes.entry(pane_id).or_insert_with(|| {
                    PaneContext::new(lh, "~".to_string())
                });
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
        let Some(ctx) = self.panes.get_mut(&pane_id) else { return };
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
        if ctx.last_color == Some(color) { return; }
        ctx.last_color = Some(color);
        set_pane_color(PaneId::Terminal(pane_id), None, Some(color.to_rgb_hex()));
    }
}

// Provide a no-op stub for the WASM host import so `cargo test --lib`
// can link on native targets. At runtime inside Zellij this symbol is
// supplied by the WASM host; the stub is compiled in only for tests.
#[cfg(test)]
#[no_mangle]
extern "C" fn host_run_plugin_command() {}

// Zellij's plugin host invokes `_start` to initialize the module before
// calling any plugin callback. On wasm32-wasip1, `cdylib` does not emit
// `_start` automatically (only `bin` crates do), so we export it here and
// run the linker-emitted WASI constructors so stdio / env / allocator are
// initialized. Without this, instantiation fails with
// "could not find exported function".
#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn _start() {
    extern "C" {
        fn __wasm_call_ctors();
    }
    unsafe { __wasm_call_ctors(); }
}

register_plugin!(State);
