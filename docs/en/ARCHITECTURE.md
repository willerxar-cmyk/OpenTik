# Architecture

## Overview

OpenTik is a single Rust crate (`opentik`) with two execution modes:

1. **Server + web panel** (`cargo run`): starts the local API and serves the panel embedded in the binary.
2. **Native studio** (`cargo run --features desktop -- --studio`): starts the same server on a thread with its own Tokio runtime and opens the `eframe/egui` window on the main thread.

Engine plugins are thin WebSocket clients: they do not know the TikTok protocol, do not execute rules and do not need Rust. All the complexity lives in the local server.

```text
Source (TikTok / Relay / Simulator)
        │
        ▼
Provider (Tokio task) ──► AppState.ingest(event)
                                │
              ┌─────────────────┼──────────────────┐
              ▼                 ▼                  ▼
           Stats           Rule engine      Persistence (rules/config/music)
           Viewers         (cooldown, likes)
           Gifts                │
              │                 ▼
              │          action events
              ▼                 ▼
        broadcast::Sender<ServerMessage> (2,048)
              │
      ┌───────┼────────┬───────────┐
      ▼       ▼        ▼           ▼
   WebSocket  SSE   Web panel   Native studio
      │
      ▼
  Godot / Unity / Unreal / OBS / bots
```

## Modules

| File | Responsibility |
| --- | --- |
| `src/main.rs` | CLI (`--host`, `--port`, `--data-dir`, `--headless`, `--studio`), logging and boot. |
| `src/lib.rs` | Exports the public modules and the `desktop` feature. |
| `src/model.rs` | Serializable structs: `LiveEvent`, `Rule`, `RuleAction`, `Config`, `MusicState`, `StatusResponse`, `ServerMessage`. |
| `src/state.rs` | `AppState` core: ingestion, deduplication, stats, viewers, gift catalog, rule evaluation, history, provider session, rules/config persistence. |
| `src/rules.rs` | Presets, rule validation/normalization, filter matching and action event construction. |
| `src/api.rs` | REST routes, WebSocket upgrade, SSE, static assets and `serve()`. |
| `src/providers/tiktok.rs` | Room resolution, signer, WebSocket connection, heartbeat, ACK and reconnection. |
| `src/providers/tiktok_proto.rs` | Protobuf messages (Prost), `PushFrame` codec, gzip and mapping to `LiveEvent`. |
| `src/providers/relay.rs` | Generic WebSocket client + OpenTik/TikFinity converters. |
| `src/music.rs` | `rodio` player on a dedicated thread, playlist, upload and persistence. |
| `src/storage.rs` | Atomic JSON read/write (`file.tmp` + rename). |
| `src/studio.rs` | Native `eframe/egui` studio (`desktop` feature). |
| `src/i18n.rs` | Built-in language catalog (`en`, `pt-BR`) + custom locales in `opentik-data/locales/`. |
| `src/web/` | Web panel without a build step (`index.html`, `style.css`, `app.js`, `favicon.svg`, `locales/*.json`). |

## Execution and concurrency model

- **Tokio multi-thread** runs the HTTP/WS/SSE server and the provider tasks.
- **Providers** run in `tokio::spawn`; the `JoinHandle` is kept in `AppState` and aborted on `disconnect` or when switching providers.
- **Ingestion** is synchronous inside the provider/handler task: it updates stats, viewers, gifts, history and evaluates rules before returning. Locks are short-scoped (`std::sync::Mutex`/`RwLock`) and never hold network I/O.
- **Broadcast** uses `tokio::sync::broadcast` with capacity 2,048. Each WS/SSE client has its own receiver; slow clients accumulate `Lagged` and are notified without blocking the others.
- **WebSocket** uses a send task (select between direct replies and broadcast) and the receive loop in the upgrade task.
- **Music** runs on an OS thread (`opentik-audio`) because `rodio`/`cpal` are not `Send` for the runtime. The thread receives commands over `std::sync::mpsc`, updates the shared `MusicState` and automatically advances to the next track when the player runs empty.
- **Native studio**: the server runs on a separate thread with its own Tokio runtime; the `egui` UI reads state directly through `AppState` (no HTTP) every frame (repaint every 300 ms).

### Locks and ordering

No function holds two subsystem locks while calling broadcast or user code. The only nested pairs are reading `stats` + `viewers` in `stats()` and `status()` (always in that order), and `rules`/`like_milestones`/`cooldowns` in `evaluate_rules` (locks released before emitting events).

## Ingestion step by step

`AppState::ingest(event)`:

1. `ensure_defaults()`: fills `id`, `timestamp`, `source`, normalizes `type` to lowercase.
2. `action`/`system`: only records in history and broadcasts (does not count stats or re-evaluate rules).
3. Deduplication: if `dedup_key` already exists in the 4,096-key cache, returns `duplicate: true` with no effects.
4. Stats and type-specific normalization:
   - `gift`: quantity ≥ 1, diamonds ≥ 0; gifts/stats/viewers only count when `combo_completed` is true.
   - `like`: `total_likes = max(previous_total + count, reported_total)`.
   - `viewer_count`: updates `viewers_online`/`total_viewers`.
5. Gift catalog (for `gift`): creates or updates the entry by name (case-insensitive), incrementing `count` on completion.
6. `touch_viewer`: creates/updates the viewer profile and its points.
7. Records in history (limit 500) and broadcasts `ServerMessage::Event`.
8. `evaluate_rules`: for each enabled rule with a matching trigger, applies filter, quantity, combo, like milestone and cooldown; generates zero or more `action` events.
9. Actions are counted in `stats.actions_fired`, recorded in history and broadcast.

The return value is `IngestResult { event, actions, duplicate }`; the simulator uses `actions` to respond in the same REST call.

## Provider layer

```rust
AppState::connect(provider, channel, room_id)
  ├─ simulator: sets status "connected" and emits system; no task
  ├─ tiktok:   tokio::spawn(tiktok::run)
  └─ relay:    tokio::spawn(relay::run)
```

- Connection status lives in `RwLock<ConnectionStatus>`; changes produce `ServerMessage::Status`.
- `abort_provider()` cancels the previous task; since all logic is asynchronous, cancellation happens at the next `await` point.
- Reconnection: exponential backoff (2→4→…→30 s on TikTok; 1→2→…→30 s on relay), incrementing `reconnects` and keeping the last error visible.
- TikTok emits `system` with `stream_ended` when it receives `WebcastControlMessage action=3`; the task ends with state `disconnected`.

## Persistence

Data folder (`--data-dir`, default `./opentik-data`):

| File | Content | Written |
| --- | --- | --- |
| `config.json` | General settings (signer, UA, auto-connect). | When saving settings. |
| `rules.json` | List of rules. | Create/edit/delete rule (and presets on first boot). |
| `music.json` | `enabled`, `volume`, playlist and `current_index`. | Music changes. |
| `music/` | Audio uploads (`<id>_<name>.<ext>`). | Upload. |
| `locales/<code>.json` | Custom language or text overrides (optional, edited manually). | Manual. |
| `rules.default.json` | Custom initial rules (optional; used only when `rules.json` does not exist). | Manual. |
| `gifts.json` | Extra/override gifts for the catalog (optional). | Manual. |
| `custom.css` | Panel CSS loaded after the theme (optional). | Manual. |

Events, chat, stats, viewers, gifts, cooldowns, like milestones, deduplication and session are kept **in memory only**.

Writes use a temporary file + rename; if rename fails on Windows, it removes the destination and tries again. There is no database or migrations in this version.

## Design decisions

| Decision | Reason |
| --- | --- |
| Single Rust core, thin plugins | One protocol/rules implementation for all engines; plugins without heavy dependencies. |
| Local API instead of proprietary IPC | Any language/engine integrates via WebSocket/REST/SSE; easy to debug with `curl`. |
| WebSocket + SSE + REST | WebSocket for bidirectional real time; SSE for unidirectional clients; REST for commands and queries. |
| Web panel embedded with `include_str!` | Zero front-end build, zero Node, works offline; always available even without a GUI. |
| Optional native studio (`desktop`) | Serves those who want a native Rust window without pulling GUI dependencies into the default build. |
| Built-in i18n + file locales | UI and studio read the same catalog; anyone can add a language or override texts without recompiling. |
| Configurable visual identity | `brand_name`/`brand_tagline` in `config.json` and `custom.css` allow reusing the project under another brand without touching code. |
| JSON instead of SQLite | Fewer native dependencies, files versionable in Git, atomic writes sufficient for config/rules/playlist. |
| First-class simulator | Development and testing without a live stream, credentials or cost. |
| Pluggable TikTok signer | The anti-bot handshake changes and is not public; the core embeds no bypass and does not depend on a fixed vendor. |

## Limits and overload protection

- Event history: 500 (oldest discarded).
- Broadcast buffer: 2,048 messages; slow clients receive a `lagged` `ack`.
- Deduplication: 4,096 keys (`tiktok:<method>:<msg_id>`).
- Likes: at most 100 milestone crossings evaluated per event.
- Rules: 8 actions; `cooldown_ms` up to 1 h; quantity up to 1 billion (gift up to 100 thousand in the simulator).
- Upload: 210 MB body, 200 MB file; restricted extensions.
- Webcast heartbeat: 10 s; first-response timeout: 25 s.
- TikTok provider network requests: 15 s timeout.

## Testability

- **Unit** (`src/**`): rules/filters/validation, presets, state (gifts, combo, likes, cooldown, dedup, CRUD), relay, Protobuf codec with synthetic gzip frames, music (upload validation), i18n catalog (key parity, custom locale merge) and custom presets.
- **Integration** (`tests/api.rs`): starts the router on an ephemeral port and validates REST, WebSocket (hello, broadcast, commands, ack), SSE, rules, configuration, simulator connection, music (add/volume/upload/remove/persistence) and a real relay via local WebSocket.
- **Manual**: web panel (headless Chrome) and native studio (local run + window capture).

## Architectural roadmap

- Optional SQLite persistence for history/replay and viewer economy.
- Overlays/TTS/OBS layer as OpenTik plugins themselves (consuming the same public API).
- Separate authoritative multiplayer server, consuming events and exposing validated commands.
- Visual graph editor generating the same rules JSON.
- Reproducible throughput/latency benchmarks with a load harness.
