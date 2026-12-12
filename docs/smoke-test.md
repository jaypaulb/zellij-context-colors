# zellij-context-colors — Manual Smoke Test

This is the v0.1.0 acceptance test. There are no automated tests for the live Zellij integration (the plugin runs in a WASM sandbox driven by real events), so this walk-through is how we confirm the feature actually works end-to-end before tagging the release.

## Before you start

You must be in a **fresh Zellij session** (not nested inside an existing one) running the upgraded Zellij **0.44.3** binary at `/usr/local/bin/zellij`. The plugin, layout, and shell alias have already been installed by the controller:

- Plugin: `~/.config/zellij/plugins/zellij-context-colors.wasm`
- Layout: `~/.config/zellij/layouts/context-colors.kdl`
- Shell alias: appended to `~/.bashrc`

Confirm those exist before continuing:

```sh
ls -la ~/.config/zellij/plugins/zellij-context-colors.wasm
ls -la ~/.config/zellij/layouts/context-colors.kdl
grep -c "zctx" ~/.bashrc        # should print a number ≥ 1
```

## Start the test session

In a terminal that is **not** already inside Zellij:

```sh
zellij --layout context-colors
```

The plugin loads as a hidden 1-row pane. Within ~1 second of permission grant, the active terminal pane's background should pick up an auto-assigned color from the 16-color palette.

---

## Check 1 — Auto-assigned color appears

**Expected:** Within a second of the session opening, the active pane's background changes from the default to one of the 16 palette colors (dark muted: red / amber / yellow / lime / green / mint / cyan / sky / blue / purple / magenta / rose / grey / salmon / sage / periwinkle).

**Record:**
- Color you see (rough name or hex if you can read the config): _______________
- Did it actually change from the default? **YES / NO**

If NO, jump to *Troubleshooting* at the bottom.

---

## Check 2 — Config file was written

The plugin should have written `~/.config/zellij/context-colors.toml` with an entry for the current `{hostname}/{cwd}` combo.

```sh
cat ~/.config/zellij/context-colors.toml
```

**Expected:** A `[colors]` section with at least one entry. For example, on `halbuntu` opened in your home directory:

```toml
[colors]
"halbuntu/~" = "#385858FF"
```

**Record:**
- Number of entries you see: _______________
- Paste the full contents into your reply.

---

## Check 3 — Changing directory flips the color

```sh
cd ~/Projects/gh/zellij-context-colors
```

**Expected:** The pane background changes to a different palette color. The config file now has a second entry for the new key (e.g. `"halbuntu/~/Projects/gh/zellij-context-colors"`).

**Record:**
- Color changed? **YES / NO**
- Second entry appeared in the TOML? **YES / NO**

---

## Check 4 — Non-SSH commands do NOT flip the color

Run a few foreground commands that aren't `ssh`:

```sh
cargo --version
git status
sleep 2
```

**Expected:** The pane background stays the same throughout. No new entries appear in the config file.

**Record:** **PASS / FAIL** (PASS = color unchanged, FAIL = color jumped during one of these)

---

## Check 5 — SSH flips the host portion of the key

Pick a host you can reach (e.g. `hal`, `mm`, or any reachable target). Skip this check if you have no working SSH target available.

```sh
ssh hal              # substitute your host
```

**Expected on connect:** Pane background flips to a new color. The key changes from `halbuntu/~/Projects/...` to `hal/~`. A new entry should appear in the config file.

**Expected on exit (run `exit` inside the SSH session):** Pane background reverts to the pre-ssh color (your original `halbuntu/~/Projects/...` key).

**Record:**
- Host you tried: _______________
- Color flipped on connect? **YES / NO**
- Color reverted on exit? **YES / NO**
- New `hal/~` (or similar) entry in TOML? **YES / NO**

---

## Check 6 — Manual override via `zctx`

Pick any pane. Run:

```sh
zctx set '#553355FF'
```

**Expected:** Pane background changes immediately to that muted purple. A new (or updated) entry appears in the config file for the current context key, with value `"#553355FF"`.

```sh
cat ~/.config/zellij/context-colors.toml
```

**Record:**
- Color changed immediately? **YES / NO**
- Config entry matches `#553355FF`? **YES / NO**

**Bonus — multi-pane sync:** if you open a second pane and `cd` to the same directory, it should pick up the same `#553355FF` color (because they share the same context key). Try it:

- Open a second pane (`Ctrl+G`, then `p`, then `n` per your keybinds, or whatever your binding is)
- `cd` to the same directory the override applied to
- Does the second pane get the override color? **YES / NO** (or **SKIPPED**)

---

## Verdict

When you've got results for all six checks, paste them back into the conversation. If everything is **YES / PASS**, we move to Task 12 (tag v0.1.0). If anything failed, paste the failure details and I'll investigate.

---

## Troubleshooting

- **No color at all:** check `~/.config/zellij/plugins/` contains the `.wasm` and the layout at `~/.config/zellij/layouts/context-colors.kdl` is the one with `/home/jaypaulb/...` (not `/home/YOUR_USER/...`). Also confirm `zellij --version` reports `0.44.3`.
- **Permission denied logged to stderr:** the plugin asks for `ReadApplicationState` + `ChangeApplicationState`. Accept the permission prompt when it appears (it may show as a dialogue at the bottom of the screen on first run).
- **`zctx set` does nothing:** the alias's plugin URL must match the layout's plugin URL byte-for-byte. Compare:
  ```sh
  grep "plugin location" ~/.config/zellij/layouts/context-colors.kdl
  grep "plugin file" ~/.bashrc
  ```
  Both should resolve to `file:/home/jaypaulb/.config/zellij/plugins/zellij-context-colors.wasm` after shell expansion. A mismatch makes Zellij spawn a second plugin instance instead of messaging the running one.
- **Stuck on the old binary:** `which zellij` should be `/usr/local/bin/zellij` and `zellij --version` should report `0.44.3`. If not, restart your terminal — bash caches the previous lookup in its hash table.
