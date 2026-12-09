# FrameGui

An open-source, ad-free, fully free Warframe companion — a lightweight
alternative to AlecaFrame.

**Safety first:** FrameGui never reads game memory and never talks to the
game. Its only inventory data source is the local cache file that AlecaFrame
itself writes to disk (`%LOCALAPPDATA%\AlecaFrame\lastData.dat`), decrypted
with the publicly known AES-128-CBC key/IV shipped inside AlecaFrame's own
client. FrameGui only *reads* that folder, never writes to it. No Overwolf, no
injection.

World timers (alerts, events, fissures, sorties, baro, daily deals, island /
cetus / vallis / cambion / zariman / duviri cycles) come from the public
[Warframe World State](https://api.warframestat.us) API.

## What it does

- **Inventory tab** — warframes, weapons, companions, mods, consumables,
  misc items and quests parsed into a typed model; searchable, with quantities
  and totals.
- **Assembled tab** — everything crafted from multiple parts (weapon blueprints,
  weapon/component blueprints, warframe blueprints and component blueprints),
  grouped by category, with a **Prime / all toggle**. Shows which parts you own
  and which are still missing.
- **World tab** — live countdown timers: alerts, quests, events, fissures,
  sortie, baronkey, daily deals and planet cycles. Refreshes every 5 minutes.
- **Live updates** — a filesystem watcher notices when AlecaFrame rewrites
  `lastData.dat` and the app reloads the inventory automatically.

## Usage

Run `framegui.exe` (the GUI). Point it at your AlecaFrame cache — it is
auto-detected.

Headless CLI (same core library):

```
wfkit report                 # cache structure (keys/types/sizes, credentials redacted)
wfkit inventory              # typed inventory summary
wfkit assembly               # set/parts report (blueprints, components, missing parts)
wfkit worldstate             # live world state (alerts, events, fissures, cycles…)

options:
  --cache <PATH>   path to lastData.dat (default: auto-detect)
  --key-hex <HEX>  override the AES-128 key
  --iv-hex <HEX>   override the AES-128 IV
```

## Build

Requires a stable Rust toolchain and the usual Tauri 2 prerequisites on
Windows (WebView2 is preinstalled on Win10/11).

```
cargo build --release
```

Produces:

- `target/release/framegui.exe` — the desktop app (Tauri + plain HTML/JS UI,
  no bundler).
- `target/release/wfkit.exe` — the CLI.

## Architecture

- `src/cache.rs` — locate, validate, decrypt (AES-128-CBC + PKCS7), parse
  JSON. Never prints payload values; sensitive field names are only ever
  reported as `<redacted credential field>`.
- `src/model.rs` — typed inventory model (equipment, mods, consumables, misc,
  quests). Unknown fields are ignored, so newer AlecaFrame/game versions can't
  break parsing.
- `src/assembly.rs` — groups blueprints/components/parts into sets, flags
  Prime variants and detects missing parts.
- `src/worldstate.rs` — cached (120 s TTL) client for api.warframestat.us.
- `src/lib.rs` — `GameState::load()` used by both binaries.
- `src/main.rs` — Tauri app: `get_state` / `get_worldstate` commands plus a
  `notify`-based watcher that emits `cache-changed` on file updates.
- `src/bin/wfkit.rs` — CLI over the same library.
- `ui/` — static HTML/CSS/JS frontend (no build step).

## Roadmap

- [x] Cache reader/decryptor
- [x] Typed inventory model + CLI
- [x] Set/parts assembly analysis
- [x] Tauri desktop UI with live file watching
- [x] Live world timers (worldstate API)
- [ ] Friendly item names / images from the cached or worldstate item DB
- [ ] Price checks & order management (warframe.market API)