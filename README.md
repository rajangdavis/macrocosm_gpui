# macrocosm_gpui

GPUI pedalboard controller and composed HTTP MCP server built with [`r2r`](https://github.com/rajangdavis/r2r) (`r2r-gpui` + `r2r-rmcp` + `r2r-midir`). `app.rbst` composes `midi_rig.rbst` (`dsl: :audio`), `midi_mcp.rbst` (`dsl: :mcp`), and `macrocosm.rbst` (`dsl: :ui, crate: :gpui`) into a single Rust binary for Meris pedals, Strymon Mobius, Morningstar ML10X (v1.2.0), Morningstar MC8 Pro (v3.14.0), and NUX Loop Core Stereo.

![macrocosm_gpui — BIO Dark Enzo](docs/screenshots/bio-dark-enzo.png)

## Screenshots

| TOKYO / LIGHT — Polymoon | ORBITAL / DARK — Mercury7 |
| :---: | :---: |
| ![TOKYO / LIGHT — Polymoon](docs/screenshots/tokyo-light-polymoon.png) | ![ORBITAL / DARK — Mercury7](docs/screenshots/orbital-dark-mercury7.png) |
| **Macros — BIO / DARK** | **Main Menu → ML10X Loops — BIO / DARK** |
| ![Macros — BIO / DARK](docs/screenshots/macros-dark.png) | ![Main Menu → ML10X Loops — BIO / DARK](docs/screenshots/menu-loops-dark.png) |

To recapture all 5 Retina screenshots on macOS, run `make readme-shots` while `make run-compose` is running.

## Supported Hardware

- **Meris (5 pedals):** **Enzo** (`pedals/enzo.rbst`), **Hedra** (`pedals/hedra.rbst`), **Polymoon** (`pedals/polymoon.rbst`), **Mercury7** (`pedals/mercury7.rbst`), and **Ottobit Jr** (`pedals/ottobit_jr.rbst`) — full knob/alt-knob/switch/expression UI with 39-byte SysEx preset editing and recall.
- **Strymon:** **Mobius** (`pedals/mobius.rbst`) — CC parameter control and 0–199 program recall.
- **Morningstar:** **ML10X** rev B (v1.2.0) loop switcher and **MC8 Pro** (v3.14.0) MIDI controller.
- **NUX:** **Loop Core Stereo** (`ch 7` MIDI CC control via `midi_rig.rbst` and the `nux_control` MCP tool, plus ML10X loop routing).

## Prerequisites

- **Rust** toolchain (`cargo` / `rustc`)
- **[`r2r`](https://github.com/rajangdavis/r2r)** CLI on `PATH` (or checked out locally at `../r2r`)

## Build & Run (`Makefile` Targets)

`app.rbst` composes `midi_rig.rbst` (`r2r-midir` pedalboard rig), `midi_mcp.rbst` (Streamable HTTP MCP server at `http://127.0.0.1:7420/mcp` on a background thread), and `macrocosm.rbst` (GPUI UI on the main thread) into a single binary:

```sh
# Composed GPUI window + background MCP server (http://127.0.0.1:7420/mcp)
make run-compose

# Headless MCP server only (no GPUI window)
make serve-mcp

# Emit and build the composed binary (build/composed)
make build-compose

# Standalone GPUI app (without MCP server)
make run

# Verification, screenshots & lockfile maintenance
make check-fast      # r2r check & --emit-only for midi_rig, macrocosm, midi_mcp, and app.rbst
make check-compose   # Emit composed workspace + cargo test --locked
make check-build     # Standalone GPUI emit + cargo test --locked + r2r build
make readme-shots    # Capture macOS Retina README screenshots from a running `make run-compose` window
make vet-lock        # Regenerate vetted/Cargo.lock
```

## MCP Server & Client Setup

When running via `make run-compose` or `make serve-mcp`, the Streamable HTTP MCP endpoint listens on `http://127.0.0.1:7420/mcp` (allowed `Host` headers: `127.0.0.1:7420`, `localhost:7420`, `host.docker.internal:7420`).

Example MCP client configuration:

```json
{
  "mcpServers": {
    "macrocosm": {
      "type": "http",
      "url": "http://127.0.0.1:7420/mcp"
    }
  }
}
```

## MCP Tools (28 Total)

### MIDI, Meris, Morningstar & NUX Hardware Tools (12 tools)

All SysEx builder tools return raw SysEx hex by default (dry-run); pass a non-empty `port` (from `midi_outputs`) to transmit live:

- `midi_outputs` — list live MIDI output ports on this machine (read-only)
- `midi_send_cc` — send a MIDI Control Change message (`port`, `channel`, `cc`, `value`)
- `midi_send_pc` — send a MIDI Program Change message (`port`, `channel`, `program`)
- `midi_send_sysex` — send raw SysEx hex bytes (`port`, `hex`)
- `meris_tweak` — update one byte (`9..37`) of a 39-byte Meris SysEx (and optionally send)
- `ml10x_route` — build Simple (`06 00`; `save: false` = RAM-only live `P3=00`, `save: true` = flash `P3=7F`) or Advanced (`06 02`; requires `save: true`) ML10X v1.2.0 routing SysEx
- `ml10x_ctrl` — build 16-byte ML10X loop-control SysEx (`set`/`engage`/`bypass`/`toggle`, `loops`, `device_id`)
- `ml10x_select` — select ML10X bank (`1..4`) + preset (`0..127`)
- `mc8_preset` — build a 1030-byte MC8 Pro v3.14.0 `06 11` preset from `sysex:`, `pc:`, `cc:`, and `ml10x:` specs (with `port`, sends `connect → 06 11 → disconnect`)
- `mc8_expression` — build a 1030-byte MC8 Pro `06 11` (`P5=01`) Expression Preset from `cc:<ch>:<cc>:<min>:<max>` assignments
- `mc8_push_macro` — build and persist an MC8 Pro preset plus optional Expression Preset (`exp: 1..4`) in one `connect → 06 11 → [exp 06 11] → disconnect` session
- `nux_control` — send a NUX Loop Core Stereo MIDI CC control command (`port`, `channel` default `7`, `action` for transport/track/drum/level control, optional `value`)

### Live GPUI Window Tools (16 `ui_*` tools)

Drive the live composed GPUI window (animates controls and dispatches MIDI through the app):

- `ui_watch` — long-poll queued live UI commands by generation (read-only; used by the GPUI window)
- `ui_select_pedal` — switch the active pedal page (`Enzo`, `Hedra`, `Polymoon`, `Mercury7`, `Ottobit Jr`, `Mobius`)
- `ui_set_knob` — turn a Meris knob live (`cc` `16..27`, `value` `0..127`, optional `pedal`)
- `ui_set_switch` — toggle a Meris switch/bypass live (`cc`, SysEx `index` `9..37`, `value`, optional `pedal`)
- `ui_set_expression` — move the expression fader live (`value` `0..127`, optional `pedal`) and send CC 4 / CC 100
- `ui_mobius_cc` — adjust a Strymon Mobius parameter/bypass live (`cc`, `value`)
- `ui_mobius_program` — recall a Strymon Mobius preset (`program` `0..199`) live
- `ui_recall_preset` — recall a named Meris factory or saved user preset live (`name`, optional `pedal`)
- `ui_recall_macro` — recall a saved Macro live (`name`)
- `ui_connect_midi` — connect the live GPUI window to a MIDI output port (`port`)
- `ui_all_off` — bypass all pedals live in the GPUI window
- `ui_set_appearance` — switch the console appearance between `"dark"` and `"light"`
- `ui_set_console_mode` — switch the console mode between `"bio"`, `"tokyo"`, and `"orbital"`
- `ui_set_view` — switch the active view (`target`: `"pedals"`, `"macros"`, `"menu"`, or `"presets"`, with optional `menu_tab`: `"midi"`, `"loops"`, or `"backup"`)
- `ui_import_file` — import or restore a `macrocosm-v1` JSON bundle into the live window (`path`, `replace: false` merges by default)
- `ui_backup_now` — save a timestamped `macrocosm-v1` JSON backup from the live window

## Console Modes, Appearances & Fonts

The interface uses a monochrome FUI console shell with **BIO / TOKYO / ORBITAL** modes across **DARK / LIGHT** appearances — switchable from the left rail, **MAIN MENU → MIDI**, or the `ui_set_console_mode` / `ui_set_appearance` MCP tools. Highlights include CNC machined matte knobs, clipped left-to-right pedal tile wipes, context-aware hardware cursors, and macOS App/Window menus & shortcuts (`Cmd+M`, `Cmd+H`, `Cmd+Q`).

Any `.ttf` or `.otf` files placed in `fonts/` (gitignored) are loaded automatically at startup; when `fonts/` is empty, the UI falls back cleanly to system fonts.

## Backup, Import, Export & Clipboard Share (`macrocosm-v1`)

Presets, macros, and full board backups use the deterministic `macrocosm-v1` JSON format (clipboard paste/import also auto-detects raw 39-byte Meris SysEx hex strings):

- **MAIN MENU → BACKUP**:
  - **BACKUP NOW** writes a timestamped `macrocosm-YYYYMMDD-HHMMSS.json` snapshot to `<data_dir>/macrocosm/backups/`.
  - **COPY BACKUP** copies a full `macrocosm-v1` JSON backup to the clipboard.
  - **FILE IMPORT / EXPORT** lets you pick any discovered backup file or enter a path (`~/...`, full path, or filename in `backups/`) to **EXPORT**, **IMPORT (MERGE)** (collision-safe and idempotent), or **IMPORT (REPLACE)**.
- **Clipboard Share**: every saved preset row and the **EDIT MACRO** footer include a **SHARE** button that copies a shareable `macrocosm-v1` JSON bundle to the clipboard.
- **Local Captures (`backups/`)**: `backups/` is gitignored so personal preset and macro captures stay local; any local `backups/*.json` file is auto-discovered in **MAIN MENU → BACKUP** and can also be loaded via `ui_import_file`.

## Per-Macro MC8 Pro & ML10X Workflow

- **MAIN MENU → MIDI & ML10X LOOPS**: configure the MIDI output port and channels (including dedicated `MC8 PRO` ch 15, `ML10X` ch 16, and `NUX` ch 7 channels), map each pedal to an ML10X stereo TRS loop (`A`–`E`) or mono split loop (`A TIP`–`E RING`), and add, rename, or remove custom non-MIDI analog loops.
- **EDIT MACRO → PEDALS**: choose pedals, presets, `EXP`/`RANGE`/`TEMPO` flags, and toggle custom non-MIDI loops. Custom loops participate in the visual signal chain, and when full ML10X routing isn't embedded, macros emit lightweight 1-slot `ml10x:engage` / `ml10x:bypass` loop-control messages on live recall and MC8 Pro push (and `ALL OFF` bypasses all custom loops).
- **EDIT MACRO → MC8 PRO** (tab displays the target bank/preset, e.g. `MC8 PRO (1A)`):
  - Live **32-slot budget** and ML10X edge validation banner (`MC8 SLOTS: N / 32`), checked live and before pushing.
  - Per-macro **ML10X PC** (`0..127` on the configured ML10X channel) for 5-pin DIN / BLE Thru preset recall and targeting an ML10X slot before an embedded Advanced `06 02 7F` write.
- **EDIT MACRO → ML10X** (shows `ML10X (ON)` when embedded routing is enabled):
  - Visual **Signal Chain** builder: toggle loops `A`–`E` (with dynamic mono `A TIP`/`A RING` splits), `FROM PEDALS`, `PARALLEL`, reorder `<`/`>`, toggle Simple-mode `:bypass`, or hand-edit Advanced edges directly.
  - Send routing immediately with `SEND LIVE (RAM)` (`06 00 00`) or persist with `SAVE SLOT (FLASH)` / `SAVE ADVANCED SLOT (06 02 7F)`.
- **Live Macro Recall**: sends Meris SysEx + Mobius PC/CC, optional `ML10X PC`, and (when Simple embedded routing is enabled) live RAM-only `06 00 00` SysEx (never flashes Advanced `06 02 7F` on live clicks).

## Documentation

- [`docs/morningstar-sysex.md`](docs/morningstar-sysex.md) — verified Morningstar MC8 Pro (v3.14.0) & ML10X (v1.2.0) SysEx wire specification
- [`docs/morningstar-external-sysex-updated.md`](docs/morningstar-external-sysex-updated.md) — Morningstar external SysEx reference (`0x70` API)
- [`NUX-ML10X-ROUTING.md`](NUX-ML10X-ROUTING.md) — NUX Loop Core Stereo + ML10X recursive ping-pong and parallel drums/guitar routing guide

## License

Licensed under **AGPL-3.0-only** — see [`LICENSE`](LICENSE).
