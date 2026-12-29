# OpenTik

**Languages:** English (default) · [Português (Brasil)](README.pt-BR.md)

**OpenTik is a free, open-source (no-resale) real-time interaction engine between live streams and games.**  
One Rust binary exposes a local real-time API (REST + WebSocket + SSE), a full control panel and a native music player. Plugins for **Godot 4**, **Unity** and **Unreal Engine 5** connect straight to the local WebSocket and turn gifts, comments, likes, followers and shares into events and game actions — no Electron, no TikFinity, no browser dependency for integration.

> **License:** free to use, copy, study, clone and redistribute; **selling the software or replicas/rebrands for sale is prohibited**. See [`LICENSE`](LICENSE).

**Downloads:** prebuilt archives are published on [GitHub Releases](https://github.com/willerxar-cmyk/OpenTik/releases).  
**Docs:** [English](docs/README.md) · [Português (Brasil)](docs/pt-BR/README.md).

---

## Contents

- [What it is](#what-it-is)
- [Comparison with TikFinity](#comparison-with-tikfinity)
- [Architecture](#architecture)
- [Features](#features)
- [Getting started](#getting-started)
- [Multi-language & customization](#multi-language--customization)
- [Quick integration](#quick-integration)
- [Events and actions](#events-and-actions)
- [Music player](#music-player)
- [TikTok LIVE connection](#tiktok-live-connection)
- [Security, performance & privacy](#security-performance--privacy)
- [Verification status](#verification-status)
- [Repository layout](#repository-layout)
- [Documentation](#documentation)
- [License & contributing](#license--contributing)

---

## What it is

OpenTik receives interactions from a live stream, normalizes them into one JSON event format and fans them out in real time to any local client. Configurable rules turn those events into **actions** (`spawn`, `heal`, `damage`, `give_coins`, `command`, `overlay`, `sound`, `chat_reply`, `custom`) that game plugins execute in the game world.

- **Rust core** (`opentik`): transport, providers, rule engine, gift catalog, viewers/points, statistics, persistence, API and music player.
- **Local real-time API**: `http://127.0.0.1:21213/api/v1`, `ws://127.0.0.1:21213/ws`, a TikFinity-compatible read-only `ws://127.0.0.1:21213/tikfinity` for overlays/games, and SSE at `/api/v1/stream`. The real-time web transport is WebSocket + SSE (no WebTransport/HTTP-3 in this version).
- **OpenTik Studio (web)**: embedded in the binary with no front-end build step — dashboard, event monitor, rule editor, simulator, gifts, viewer ranking, music and settings. Default language: **English** (Portuguese included).
- **OpenTik Studio (native, optional)**: pure-Rust `eframe/egui` window plus native `rodio` music player (`--features desktop -- --studio`). It follows the configured language and branding.
- **Official game-engine plugins**: Godot 4 addon (autoload + signals + trigger nodes), Unity UPM package (C# client + editor window + sample) and Unreal Engine 5 plugin (C++ subsystem + Blueprint delegates).
- **Built-in simulator**: test gifts, combos, chat, likes, follows, shares, subscriptions and audience without going live or spending coins.
- **Local music player**: plays MP3/WAV/FLAC/OGG on the streamer's machine with playlist, volume, pause and auto-advance — visible to the streamer, invisible on TikTok.
- **Generic and customizable**: languages, branding, CSS, default rules and gift presets are data/config, not hardcoded game logic.

The name **LiveBridge** appears in docs and plugins as the bridge subsystem between the live stream and the game; the project and binary are called **OpenTik**.

---

## Comparison with TikFinity

| Feature | TikFinity | OpenTik |
| --- | --- | --- |
| TikTok LIVE events | Yes | Yes (direct Webcast client with pluggable signer, or relay) |
| Gifts, chat, likes, followers, shares, subscriptions | Yes | Yes |
| Event simulator | Yes | Yes, with combos, cooldowns and like milestones |
| Alerts / TTS / OBS overlays | Yes | Overlays/OBS/TTS on the roadmap; `overlay`/`sound` actions are already emitted |
| Native engine integration | Via external integration | Yes: Godot 4, Unity, Unreal |
| Rust core with its own local API | No | Yes (REST + WebSocket + SSE) |
| Visual rule editor | No | Card/modal rule editor in the web panel; node graph on the roadmap |
| Local music player invisible on the live | Not verified | Yes, native Rust (`rodio`) |
| Source code under your control | No | Yes |
| Electron / TikFinity dependency | Yes | No |
| Multi-language UI/docs & branding | Not verified | English + Português (BR) built in, custom locales, branding & custom CSS |
| Price | Freemium | Free; selling the software or replicas for sale is prohibited |

---

## Architecture

```mermaid
flowchart LR
    subgraph Sources
        TK["TikTok LIVE\nWebcast / Protobuf"]
        RL["Relay WebSocket\n(OpenTik or TikFinity JSON)"]
        SM["Simulator\n(panel / API / CLI)"]
    end

    subgraph Core["OpenTik Core — Rust"]
        PR["Providers\n(TikTok · Relay · Simulator)"]
        EV["Event normalizer\n+ dedup + combos"]
        RE["Rule engine\nfilters · cooldown · likes"]
        ST["State\nstats · viewers · gifts"]
        MU["Music player\nrodio"]
        I18N["i18n catalog\nen · pt-BR · custom locales"]
        API["Local API\nREST · WebSocket · SSE"]
        WEB["Embedded web panel / native studio"]
    end

    subgraph Engines["Engines and apps"]
        GD["Godot 4\nOpenTik addon"]
        UN["Unity\nUPM package"]
        UE["Unreal Engine 5\nC++/Blueprint subsystem"]
        OUT["Overlays / OBS / bots\n(any WS client)"]
    end

    TK --> PR
    RL --> PR
    SM --> EV
    PR --> EV
    EV --> ST
    EV --> RE
    RE -- "action events" --> API
    EV -- "normalized events" --> API
    ST --> API
    MU --> API
    I18N --> WEB
    WEB <--> API
    API <--> GD
    API <--> UN
    API <--> UE
    API <--> OUT
```

**Flow of a gift:**

1. The provider receives the message (Webcast decoded with Protobuf/gzip, relay JSON or simulator).
2. The event is normalized (`type: "gift"`, user, gift, diamonds, quantity, `combo_completed`).
3. The engine updates statistics, gift catalog and viewers; duplicates are dropped.
4. Enabled rules are evaluated (gift filter, minimum quantity, combo mode, cooldown, like milestone).
5. Each matching action becomes a `type: "action"` event broadcast over WebSocket/SSE.
6. The engine plugin receives `gift_received` and/or `action_received` and changes the game world.

### Stack

| Layer | Technology |
| --- | --- |
| Server & rules | Rust, Tokio, Axum 0.8 |
| Real-time transport | WebSocket (`tokio-tungstenite`), SSE, REST |
| TikTok client | WebSocket + Protobuf (`prost`) + gzip (`flate2`) + HTTP (`reqwest`) |
| Music player | `rodio` (MP3, WAV, FLAC, OGG) |
| Native studio (optional) | `eframe` / `egui`, `rfd` |
| Web panel | Dependency-free HTML/CSS/JS embedded in the binary |
| Persistence | Atomic JSON files in `opentik-data/` |
| Plugins | GDScript (Godot 4), C# (Unity 2021.3+), C++ (Unreal Engine 5) |

---

## Features

| Module | What is implemented |
| --- | --- |
| **Connections** | Providers `tiktok`, `relay`, `simulator`; exponential-backoff reconnection; live connection status. |
| **Events** | Normalization of `gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join`, `viewer_count`, `action`, `system`. |
| **Gifts** | Dynamic catalog (built-in presets + custom `gifts.json` + discovered gifts), ID, diamonds, units received. |
| **Combos** | `repeatEnd`/`repeatCount` handling; rules fire when completed or on every tick (`combo_each`). |
| **Rules** | Trigger, filter (`Rose \| Doughnut`, `!fire*`), minimum quantity, per-rule cooldown, multiple actions, enable/disable. |
| **Likes** | Accumulated `total_likes`; rules fire once per milestone (e.g. every 100) without retroactive triggers. |
| **Viewers** | In-memory ranking, virtual points (LivePoints), gifts, diamonds, likes, comments, follows, shares. |
| **Simulator** | Gift with combo flag, chat, batch likes, follow, share, subscribe, join and audience events; also via WebSocket. |
| **API** | REST `/api/v1/*`, WebSocket `/ws`, TikFinity-compatible read-only `/tikfinity`, SSE `/api/v1/stream`; WS commands `ping`, `simulate`, `connect`, `disconnect`. |
| **i18n** | Built-in `en` (default) and `pt-BR`; custom locales/overrides in `opentik-data/locales/*.json`; merged over English; web + native studio. |
| **Customization** | `brand_name`, `brand_tagline`, `language` in config; `custom.css`; `rules.default.json`; `gifts.json`; templates folder. |
| **Web panel** | Dashboard, events, rules (create/edit/delete/toggle), simulator, gifts, viewers, music and settings. |
| **Music** | Persistent playlist, multipart upload (up to 200 MB), local path, play/pause/next/prev/stop, volume, enable/disable, auto-advance. |
| **Native studio** | `egui` window with dashboard, simulator, rules (toggle/delete), music player and settings (branding/language). Optional `desktop` feature. |
| **Persistence** | `config.json`, `rules.json`, `music.json`, uploads and optional user files in `opentik-data/`. Events/chat stay in memory (500). |
| **Resilience** | Bounded broadcast channel (2,048), bounded history (500), dedup cache (4,096), handshake timeout, Webcast heartbeat. |

### Roadmap (not implemented)

- OBS overlays, alerts and integrated TTS.
- Node-graph visual rule editor (current editor is card/modal based).
- Twitch and YouTube LIVE providers.
- Deterministic session replay.
- Authoritative multiplayer server and database-backed economy.
- Formal latency/CPU benchmarks under thousands of events per second.

---

## Getting started

### Requirements

- **Rust 1.95+** (edition 2021). Verified with Rust 1.96; the native studio (`--features desktop`) uses `eframe 0.38` which requires 1.95+.
- No Node.js, Python or database is needed to run.

### Run from source

```bash
git clone https://github.com/willerxar-cmyk/OpenTik.git
cd OpenTik
cargo run --release
```

Expected output:

```text
OpenTik 0.1.0
Panel:     http://127.0.0.1:21213
API REST:  http://127.0.0.1:21213/api/v1
WebSocket: ws://127.0.0.1:21213/ws
SSE:       http://127.0.0.1:21213/api/v1/stream
```

Open **http://127.0.0.1:21213** in your browser. The panel is already connected to the local WebSocket. Switch language anytime in the top-bar selector (saved to `config.json`).

### Download a build

Prebuilt archives are attached to [GitHub Releases](https://github.com/willerxar-cmyk/OpenTik/releases) by the release workflow (`.github/workflows/release.yml`, triggered by `v*` tags): Windows x86_64, Linux x86_64 and macOS. Archives bundle the binary, READMEs, license, docs, templates, plugins and examples; each has a `.sha256` companion.

### CLI options

```text
opentik [--host 127.0.0.1] [--port 21213] [--data-dir ./opentik-data] [--headless] [--studio]
```

| Option | Description |
| --- | --- |
| `--host <addr>` | Bind address (default `127.0.0.1`; use `0.0.0.0` only on trusted networks). |
| `--port <port>` | API/panel port (default `21213`; `0` picks a free port). |
| `--data-dir <dir>` | Settings, rules, playlist, uploads and optional customizations (default `./opentik-data`). |
| `--headless` | Do not open a native window (the web panel stays available). |
| `--studio` | Open the native Rust studio (requires a build with `--features desktop`). |
| `--version` / `--help` | Version and usage. |

### First test in 30 seconds

1. In the panel, pick the **Simulator** provider and click **Connect** (or use Quick simulator on the Dashboard).
2. Click **Rose** in Quick simulator. The `gift` event appears in the monitor and the default rule “Rose → Slime” emits a `spawn slime` action.
3. Open **Rules** to edit or create automations; open **Settings** to change language/branding.
4. Open **Music**, upload an MP3 and press play.

Or directly via API:

```bash
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate \
  -H "Content-Type: application/json" \
  -d '{"type":"gift","username":"player123","gift_name":"Rose","quantity":5,"combo_completed":true}'
```

### Native studio (optional)

```bash
cargo run --release --features desktop -- --studio
```

The native studio starts the same local server in a background thread and opens a Rust window (`eframe/egui`) with dashboard, simulator, rules, music player (`rodio`) and settings. The web panel stays available on the same port for the full rule editor and other pages.

### Production build

```bash
cargo build --release                       # server + embedded web panel
cargo build --release --features desktop    # also includes the native studio
cargo test                                  # 29 unit tests + 10 integration tests
```

The binary is written to `target/release/opentik.exe` (Windows) or `target/release/opentik` (Linux/macOS).

---

## Multi-language & customization

OpenTik is **English by default** and **generic/customizable without touching Rust code**.

- Docs: English in [`docs/en/`](docs/en/) (default), Portuguese in [`docs/pt-BR/`](docs/pt-BR/).
- UI: built-in `en` and `pt-BR`; active language is `language` in `config.json` (top-bar selector or Settings).
- Add a language or override strings: drop a JSON file in `opentik-data/locales/<code>.json` (flat or nested; merged over English; missing keys fall back to English). It appears in the language selector immediately.
- Brand it: `brand_name` and `brand_tagline` in `config.json` (panel, native studio, page title, `/api/v1/health`).
- Restyle the panel: `opentik-data/custom.css` is served at `/custom.css` after the default theme.
- Change default rules without recompiling: `opentik-data/rules.default.json` (copy from `templates/rules.default.json` or `templates/rules.pt-BR.json`).
- Extend/override gift presets: `opentik-data/gifts.json`.
- Templates: [`templates/`](templates/) (`config.json`, `locale.es.json`, `rules.default.json`, `rules.pt-BR.json`, `gifts.json`).

Full guide: [English](docs/en/CUSTOMIZATION.md) · [Português](docs/pt-BR/CUSTOMIZATION.md).

```json
{
  "language": "es",
  "brand_name": "LiveQuest Engine",
  "brand_tagline": "Real-time play for your community"
}
```

---

## Quick integration

### Godot 4

Copy `plugins/godot/addons/opentik` into `res://addons/opentik`, enable **OpenTik LiveBridge** in *Project Settings → Plugins* (registers the `OpenTik` autoload), then:

```gdscript
extends Node3D

func _ready() -> void:
    OpenTik.gift_received.connect(_on_gift)
    OpenTik.chat_received.connect(_on_chat)
    OpenTik.follow_received.connect(_on_follow)
    OpenTik.action_received.connect(_on_action)
    OpenTik.connect_channel("tiktok", "@yourchannel") # or "simulator", "simulator"

func _on_gift(event: Dictionary) -> void:
    if event.get("gift_name", "") == "Rose" and event.get("combo_completed", false):
        print("Rose x", event.get("quantity", 1), " from @", event.get("username", "?"))

func _on_chat(event: Dictionary) -> void:
    print(event.get("username", "?"), ": ", event.get("message", ""))

func _on_follow(event: Dictionary) -> void:
    print("New follower: @", event.get("username", "?"))

func _on_action(event: Dictionary) -> void:
    match event.get("action", ""):
        "spawn": spawn_enemy(event.get("target", "slime"), int(event.get("amount", 1)))
        "heal":  heal_player(int(event.get("amount", 10)))
        "command": run_command(event.get("target", ""))
```

The addon also ships no-code nodes: `OpenTikGiftTrigger`, `OpenTikChatTrigger`, `OpenTikLikeTrigger`, `OpenTikFollowTrigger`, `OpenTikActionTrigger` and `OpenTikActionManager`. Runnable example: [`examples/godot`](examples/godot/README.md).

### Unity

Install `plugins/unity/com.opentik.livebridge` through Package Manager (disk or git URL), add `LiveBridgeClient` to a GameObject and subscribe:

```csharp
using OpenTik.LiveBridge;
using UnityEngine;

public class MyLive : MonoBehaviour
{
    public LiveBridgeClient client;

    void Start()
    {
        client.GiftReceived += e => Debug.Log($"{e.username} sent {e.gift_name} x{e.quantity}");
        client.ChatReceived += e => Debug.Log($"{e.username}: {e.message}");
        client.ActionReceived += e => Debug.Log($"Action {e.action} {e.target} {e.amount}");
        client.ConnectChannel("tiktok", "@yourchannel");
    }
}
```

The package includes `Samples~/Basic/LiveBridgeSample.cs` and the **OpenTik → Studio** editor window.

### Unreal Engine 5

Copy `plugins/unreal/OpenTikLiveBridge` into your project's `Plugins/OpenTikLiveBridge`, compile, then use the subsystem from your `GameMode`/`Actor`:

```cpp
#include "OpenTikLiveBridgeSubsystem.h"

void AMyGameMode::BeginPlay()
{
    Super::BeginPlay();
    if (UGameInstance* GI = GetGameInstance())
    {
        if (UOpenTikLiveBridgeSubsystem* OpenTik = GI->GetSubsystem<UOpenTikLiveBridgeSubsystem>())
        {
            OpenTik->OnGift.AddDynamic(this, &AMyGameMode::HandleGift);
            OpenTik->OnAction.AddDynamic(this, &AMyGameMode::HandleAction);
            OpenTik->Connect();
            OpenTik->ConnectChannel(TEXT("tiktok"), TEXT("@yourchannel"), TEXT(""));
        }
    }
}
```

In Blueprint: `Get Game Instance → Get Subsystem (OpenTik LiveBridge)`, then use `Connect`, `ConnectChannel`, `SimulateGift` and the `OnGift`, `OnChat`, `OnAction`, `OnConnectionChanged` delegates. Details in [docs/en/PLUGINS.md](docs/en/PLUGINS.md).

### Any language (WebSocket)

```javascript
const ws = new WebSocket("ws://127.0.0.1:21213/ws");
ws.onmessage = (ev) => {
  const msg = JSON.parse(ev.data);
  if (msg.type === "event") console.log(msg.data.type, msg.data);
  if (msg.type === "event" && msg.data.type === "action") game.applyAction(msg.data);
};
ws.onopen = () => ws.send(JSON.stringify({
  type: "connect",
  data: { provider: "simulator", channel: "browser-demo" }
}));
```

---

## Events and actions

Every normalized event uses flat fields (empty fields are omitted):

```json
{
  "id": "uuid",
  "type": "gift",
  "source": "tiktok",
  "timestamp": 1798543947133,
  "username": "player123",
  "display_name": "Player 123",
  "user_id": "123456",
  "avatar": "https://...",
  "gift_id": 5655,
  "gift_name": "Rose",
  "diamonds": 1,
  "quantity": 5,
  "repeat_count": 5,
  "combo_completed": true,
  "group_id": "0"
}
```

| Type | Main fields |
| --- | --- |
| `gift` | `gift_id`, `gift_name`, `diamonds`, `quantity`, `repeat_count`, `combo_completed`, `group_id` |
| `chat` | `message` |
| `like` | `count` (delta), `total_likes` (accumulated) |
| `follow`, `share`, `join` | user data |
| `subscribe` | `sub_month` |
| `viewer_count` | `viewers`, `total_viewers` |
| `action` | `action`, `target`, `amount`, `text`, `rule_id`, `rule_name` (+ source event context) |
| `system` | `detail`, `source` |

### Actions

| `action` | Meaning | Fields used |
| --- | --- | --- |
| `spawn` | Spawn entity/actor | `target` (e.g. `slime`, `void_dragon`, `npc`, `chest`, `ally`), `amount` |
| `heal` | Heal target | `target`, `amount` |
| `damage` | Deal damage | `target`, `amount` |
| `give_coins` | Grant virtual currency | `target`, `amount` |
| `command` | Generic game command | `target` (e.g. `fireball`, `multiply_enemies`), `amount`, `text` |
| `overlay` | Show alert/overlay | `target`, `text` |
| `sound` | Play a sound | `target` (name/URL), `amount` (volume) |
| `chat_reply` | Reply in chat | `text` |
| `custom` | Free use by the game | `target`, `amount`, `text` |

Action targets (such as `slime` or `void_dragon`) are **arbitrary data** interpreted by your game/plugin — not engine logic.

### Default rules

Built-in defaults live in `templates/rules.default.json` (English names, editable):

| Rule | Trigger | Action |
| --- | --- | --- |
| Rose → Slime | `gift` `Rose` (combo completed) | `spawn slime ×1` |
| Doughnut → Heal | `gift` `Doughnut` | `heal player ×20` |
| Lion → Boss | `gift` `Lion` | `spawn void_dragon ×1` |
| 100 likes → Heal | `like` every 100 | `heal player ×10` |
| New follower → NPC | `follow` | `spawn npc ×1` |
| `!fire` → Fireball | `chat` `!fire` (1500 ms cooldown) | `command fireball ×1` |
| Share → Chest | `share` | `spawn chest ×1` |
| Subscription → Ally | `subscribe` | `spawn ally ×1` |
| 5+ combo → Multiply enemies | `gift` quantity ≥ 5 (5000 ms cooldown) | `command multiply_enemies ×2` |

Rules are stored in `opentik-data/rules.json` (versionable in Git) and can be edited in the panel, API or native studio. Use `templates/rules.pt-BR.json` as a Portuguese-named starting point. Full reference: [docs/en/RULES.md](docs/en/RULES.md).

---

## Music player

OpenTik includes a **local native Rust music player** (`rodio`), controlled from the **Music** tab of the web panel or the native studio.

- **Visible to the streamer, invisible on TikTok:** audio plays on the streamer machine's default output. Nothing is sent to TikTok, remote servers or plugins. Keep the Studio window out of OBS capture.
- **Enable/disable:** the “Player enabled” switch starts/stops the player; disabling stops playback.
- **Playlist:** upload MP3/WAV/FLAC/OGG (up to 200 MB) or add a local path; auto-advance, track removal.
- **Controls:** play/pause, previous, next, stop, volume (0–100%).
- **Persistence:** `opentik-data/music.json` and uploads in `opentik-data/music/`.
- **No audio device:** the server still runs; playlist is preserved and the error is shown in the panel.

Details and API: [docs/en/MUSIC.md](docs/en/MUSIC.md).

---

## TikTok LIVE connection

OpenTik **does not depend on TikFinity**. Three providers are available:

1. **`simulator`** — recommended for development and tests; no external connection.
2. **`relay`** — connects to any WebSocket sending JSON. Accepts:
   - normalized OpenTik events: `{"type":"gift","username":"player123","gift_name":"Rose","quantity":5}`;
   - OpenTik envelopes: `{"type":"event","data":{...}}`;
   - TikFinity-compatible envelopes: `{"event":"gift","data":{"uniqueId":"player123","giftName":"Rose","repeatCount":5,"repeatEnd":true,"diamondCount":1}}`.
3. **`tiktok`** — direct Webcast client: resolves `room_id` via TikTok's public API/HTML, opens the Webcast WebSocket, sends `im_enter_room` and heartbeats, ACKs batches, decompresses gzip and decodes Protobuf (`PushFrame`, `ProtoMessageFetchResult`, chat/gift/like/member/social/room-user/sub-notify/control messages).

TikTok requires an anti-bot signature on the WebSocket handshake. OpenTik embeds **no bypass and no third-party service**: in **Settings**, set a compatible **signer URL** returning:

```json
{ "ws_url": "wss://...", "cookies": "optional", "headers": { "optional": "..." } }
```

Without a signer, OpenTik attempts the direct handshake and reports an actionable error. Signer contract, limitations and compliance: [docs/en/TIKTOK.md](docs/en/TIKTOK.md).

---

## Security, performance & privacy

- **Local by default:** binds to `127.0.0.1:21213`. There is no authentication; do not expose the port to the internet without an authenticated TLS proxy. See [docs/en/SECURITY_PRIVACY.md](docs/en/SECURITY_PRIVACY.md).
- **Independent async runtime:** multi-thread Tokio; game rendering is never blocked by the server.
- **Backpressure:** bounded broadcast channel (2,048 messages); slow clients receive a `lagged` notice instead of stalling the engine.
- **Deduplication:** recent event keys (4,096) prevent duplicate gift/message processing.
- **Combos:** gift rules ignore intermediate ticks by default (`combo_completed == true`).
- **Batched likes:** rules fire once per crossed milestone.
- **Per-rule cooldown:** avoids command spam such as `!fire`.
- **Limits:** 2 MB JSON bodies (Axum default); music upload up to 200 MB; 500-event history; validating name/filter/action limits.
- **Privacy:** events and chat stay in memory only (last 500) and are **not written to disk**. Only config, rules, playlist, music uploads and optional user customization files are persisted in `opentik-data/`.
- **No code execution from chat:** chat only matches filters and emits typed actions; nothing is interpreted as code, shell or SQL.
- **Custom locales and `custom.css` are trusted local files** (served to the local panel); only install files you trust.
- **No stored TikTok secrets:** the signer URL is stored in `config.json`; signer cookies stay in memory during the connection and are never persisted.

---

## Verification status

Verified in this repository (Windows, Rust 1.96, Node/headless Chrome):

- `cargo test`: **29 unit tests + 10 integration tests** passing — REST, WebSocket, SSE, TikFinity-compatible `/tikfinity` output, relay WebSocket with TikFinity format, rules CRUD, config/branding, i18n API (built-in locales, custom locale merge, fallback), custom CSS, music (add/volume/upload/remove/persistence), combos, like milestones, cooldown, dedup, Protobuf codec from synthetic frames, custom rules template and custom gift presets.
- `cargo clippy --all-targets -- -D warnings`, `cargo clippy --features desktop -- -D warnings`, `cargo fmt --all -- --check` passing.
- `cargo build --features desktop` compiles; the native studio window opened and rendered the localized dashboard.
- Web panel exercised in headless Chrome with no console errors: simulator, English/Portuguese/custom-locale switching, branding change, custom CSS, rule create/edit/delete, like → heal and music page.
- Music playback verified with a real WAV (play, pause, resume, position, volume, stop).
- Release workflow builds Windows, Linux and macOS archives on `v*` tags (see the Actions run for the current tag).

Not verified in this environment (stated honestly):

- **Real TikTok LIVE handshake** with a live room and an external signer: the codec/client are implemented and tested with synthetic frames, but they depend on anti-bot signing and an active room.
- **Compiling/running the Unity, Unreal and Godot plugins inside their editors**: source is included, but the engines were not installed here.
- **Every interactive tab of the native studio**: the dashboard was rendered and captured; the other tabs compile and share the same components but were not automated end-to-end.
- **Formal benchmarks** for thousands of events per second.

---

## Repository layout

```text
OpenTik/
├── Cargo.toml, Cargo.lock
├── LICENSE                         # OpenTik Community 1.0 (free use, resale prohibited)
├── README.md                       # English (default)
├── README.pt-BR.md                 # Portuguese
├── src/
│   ├── main.rs, lib.rs
│   ├── model.rs                    # events, rules, config, messages
│   ├── state.rs                    # ingestion, rules, stats, providers, customization loading
│   ├── rules.rs                    # validation, filters, actions, embedded default template
│   ├── api.rs                      # REST + WebSocket + SSE + i18n + custom.css + assets
│   ├── i18n.rs                     # built-in + custom locale catalog
│   ├── music.rs                    # rodio player, playlist, upload, persistence
│   ├── storage.rs                  # atomic JSON
│   ├── studio.rs                   # native eframe/egui studio (feature desktop, localized)
│   ├── providers/                  # tiktok.rs, tiktok_proto.rs, relay.rs
│   └── web/                        # index.html, style.css, app.js, favicon.svg
│       └── locales/                # en.json, pt-BR.json
├── templates/                      # config.json, locale.es.json, rules.default.json, rules.pt-BR.json, gifts.json
├── plugins/
│   ├── godot/addons/opentik/       # autoload, triggers, ActionManager, README EN/PT
│   ├── unity/com.opentik.livebridge/ # UPM package, editor window, sample, README EN/PT
│   └── unreal/OpenTikLiveBridge/   # C++ subsystem, types, README EN/PT
├── examples/                       # Godot runnable example + README EN/PT
├── docs/
│   ├── README.md                   # docs index (EN)
│   ├── en/                         # English docs (default)
│   └── pt-BR/                      # Portuguese docs
├── tests/api.rs                    # integration tests
└── .github/workflows/              # ci.yml, release.yml
```

---

## Documentation

| Document | Contents |
| --- | --- |
| [docs/en/API.md](docs/en/API.md) | All REST endpoints, WebSocket/SSE protocol, i18n, errors and examples. |
| [docs/en/ARCHITECTURE.md](docs/en/ARCHITECTURE.md) | Components, concurrency, data flow, persistence and design decisions. |
| [docs/en/RULES.md](docs/en/RULES.md) | Rule engine, filters, combos, like milestones, cooldowns and recipes. |
| [docs/en/PLUGINS.md](docs/en/PLUGINS.md) | Godot, Unity and Unreal install, APIs, events and actions. |
| [docs/en/TIKTOK.md](docs/en/TIKTOK.md) | TikTok provider, signer contract, relay formats, limits and compliance. |
| [docs/en/MUSIC.md](docs/en/MUSIC.md) | Music player, API, formats, OBS notes and limitations. |
| [docs/en/SECURITY_PRIVACY.md](docs/en/SECURITY_PRIVACY.md) | Trust model, data retention, mitigations and deployment guidance. |
| [docs/en/CUSTOMIZATION.md](docs/en/CUSTOMIZATION.md) | Languages, branding, custom CSS, custom presets and white-label checklist. |
| [docs/pt-BR/](docs/pt-BR/README.md) | Portuguese translations of all docs. |
| `plugins/*/README.md` / `README.pt-BR.md` | Per-plugin references (EN/PT). |

---

## License & contributing

OpenTik is released under the **OpenTik Community License 1.0** ([`LICENSE`](LICENSE)):

- **Allowed free of charge:** use, run, study, copy, clone, modify, redistribute and reuse the project, including in your own commercial games, streams and products.
- **Prohibited:** selling the software, charging for copies/access, creating replicas or rebrands for sale, placing it behind a paywall, or removing the license and credits.
- **Distribution:** free, keeping the same license and the source code of modifications.
- **Contributions:** welcome under the same license. Open an issue or pull request describing the use case.

This license is **source-available / open community**, not OSI-approved, because it forbids selling the software itself. The goal is to keep the project free, open and reusable for the community while preventing resale and commercial clones.

### Protocol references & credits

The Webcast codec was written from public field numbers documented by community projects including `zerodytrash/TikTok-Live-Connector`, `isaackogan/TikTokLive`, `isaackogan/TikTok-Webcast-Protobuf` and `tiktok-live-proto`. No third-party code is bundled as a runtime dependency, and OpenTik is not affiliated with TikTok, ByteDance, TikFinity or those authors.

**OpenTik is free, open and community-driven. Use it, clone it, modify it, share it — do not sell it.**
