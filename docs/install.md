# Installing zellij-context-colors

## Requirements

Zellij **≥ 0.44** (this plugin uses the `set_pane_color` API and the
`CwdChanged` / `CommandChanged` events, all of which landed in 0.44).

## Build

```sh
cargo build --release --target wasm32-wasip1
```

Output: `target/wasm32-wasip1/release/zellij_context_colors.wasm`.

## Install

```sh
mkdir -p ~/.config/zellij/plugins
cp target/wasm32-wasip1/release/zellij_context_colors.wasm \
   ~/.config/zellij/plugins/zellij-context-colors.wasm
```

## Load at session start

Copy `assets/layout.kdl` from this repo to your Zellij layouts directory, or
merge its `default_tab_template` block into your existing layout.

```sh
mkdir -p ~/.config/zellij/layouts
cp assets/layout.kdl ~/.config/zellij/layouts/context-colors.kdl
```

Then start Zellij with the layout once to load the plugin:

```sh
zellij --layout context-colors
```

(Once active, the plugin runs as a background pane and persists for the session.)

## The `zctx` shell alias

Add to your `~/.zshrc` or `~/.bashrc`:

```sh
zctx() {
  if [ -z "$ZELLIJ_PANE_ID" ]; then
    echo "zctx: not inside a Zellij pane" >&2
    return 1
  fi
  if [ "$1" != "set" ] || [ -z "$2" ]; then
    echo "usage: zctx set #RRGGBBAA" >&2
    return 1
  fi
  zellij pipe \
    --plugin "file:$HOME/.config/zellij/plugins/zellij-context-colors.wasm" \
    -- "set $2 pane=$ZELLIJ_PANE_ID"
}
```

Then in any pane:

```sh
zctx set '#AA3311FF'
```

## Config file

`~/.config/zellij/context-colors.toml` is written automatically the first time
a new context is seen. You can edit it by hand — entries look like:

```toml
[colors]
"hal/~"              = "#123456FF"
"hal/~/Projects/foo" = "#AA3311FF"
"halbuntu/~"         = "#226644FF"
```

The alpha byte is parsed and preserved but not currently applied — Zellij's
`set_pane_color` accepts only `#RRGGBB`. Future Zellij versions may honour the
alpha channel.
