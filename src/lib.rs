mod color;
mod config;
mod context_key;
mod ssh_parser;
mod palette;
mod state;

use zellij_tile::prelude::*;

#[derive(Default)]
struct State;

impl ZellijPlugin for State {
    fn load(&mut self, _configuration: std::collections::BTreeMap<String, String>) {}
    fn update(&mut self, _event: Event) -> bool { false }
    fn render(&mut self, _rows: usize, _cols: usize) {}
}

register_plugin!(State);
