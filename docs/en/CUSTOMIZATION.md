# Customization & generic usage

OpenTik is intentionally **generic and customizable**: the engine knows nothing about a specific game, streamer, brand or language. Events are normalized, actions are just typed data (`spawn`, `heal`, `command`...), and everything user-facing can be changed **without modifying Rust code**.

All runtime customization lives in the data folder (`--data-dir`, default `./opentik-data`). Templates are in [`templates/`](../../templates).

| File in `opentik-data/` | Purpose | Template |
| --- | --- | --- |
| `config.json` | Language, branding, TikTok signer, auto-connect. | `templates/config.json` |
| `locales/<code>.json` | Add a language or override any UI string. | `templates/locale.es.json` |
| `custom.css` | Extra CSS loaded after the default theme (`/custom.css`). | — |
| `rules.default.json` | Initial rules used when `rules.json` does not exist. | `templates/rules.default.json`, `templates/rules.pt-BR.json` |
| `gifts.json` | Extra/overridden gift presets for the catalog and simulator. | `templates/gifts.json` |
| `rules.json` | Live rules (created on first boot, editable in the panel/API). | generated |
| `music.json`, `music/` | Music playlist and uploads. | generated |

## 1. Language & locales

- Built-in locales: **`en` (default)** and **`pt-BR`**.
- The source of truth for UI keys is [`src/web/locales/en.json`](../../src/web/locales/en.json). `pt-BR.json` must contain the same keys (covered by a unit test).
- Both the web panel and the native studio read the same locale catalog; keys starting with `studio.` are used by the native studio.
- The active language is `language` in `config.json` (change it in **Settings → Branding & language**, in the top-bar selector, or via `PUT /api/v1/config`).

### Add a new language

1. Copy `templates/locale.es.json` to `opentik-data/locales/es.json` (code = filename without `.json`).
2. Translate the keys you want. Files may be **nested** (`{ "nav": { "dashboard": "Panel" } }`) or **flat** (`{ "nav.dashboard": "Panel" }`); keys are flattened with dots.
3. Set `_meta.label` (name shown in the language selector) and optionally `_meta.dir` (`ltr` or `rtl`).
4. Missing keys automatically fall back to **English**. Custom locales appear in the selector with a `✦` marker and in `GET /api/v1/i18n`.

```json
{
  "_meta": { "label": "Español" },
  "nav": { "dashboard": "Panel", "settings": "Ajustes" },
  "conn": { "title": "Conecta tu directo", "connect": "Conectar" }
}
```

### Override built-in strings (white-label wording)

Create a partial file with the same built-in code, e.g. `opentik-data/locales/pt-BR.json` or `opentik-data/locales/en.json`:

```json
{ "quick": { "title": "Test Interactions" }, "studio": { "kicker": "MY STUDIO" } }
```

Your keys are merged **over** the built-in locale. No restart or recompile is required; reload the panel (or change language) to see changes.

> Custom locales are local administrator files. They may contain HTML markup in values (some built-in hints use `<code>`), so only install locale files you trust.

### Locale API

- `GET /api/v1/i18n` → `{ "default": "en", "languages": [{ "code", "label", "builtin", "dir" }] }`
- `GET /api/v1/i18n/{code}` → flat `{ "key": "text" }` merged over English.

## 2. Branding

Edit `config.json` (or **Settings**):

```json
{
  "language": "en",
  "brand_name": "LiveQuest Engine",
  "brand_tagline": "Real-time play for your community",
  "tiktok_signer_url": "",
  "tiktok_user_agent": "Mozilla/5.0 ...",
  "auto_connect_provider": "",
  "auto_connect_channel": ""
}
```

- `brand_name` (≤ 40 chars) appears in the web panel header, native studio, browser title, `/api/v1/health` (`name`) and `/api/v1/status` (`server.name`).
- `brand_tagline` (≤ 80 chars) appears under the brand name.
- The binary name, plugin package names and license notices are not changed by branding; those live in the repository files (see [White-label checklist](#6-white-label-checklist)).

## 3. Custom CSS

Create `opentik-data/custom.css`. It is served at `/custom.css` and loaded **after** the default theme, so any rule wins over the defaults:

```css
:root {
  --pink: #22d3ee;      /* main accent used across buttons, badges and highlights */
  --mint: #a3e635;      /* secondary accent */
}
.brand-mark { background: linear-gradient(135deg, #22d3ee, #6366f1); }
.conn-card::before { background: linear-gradient(90deg, transparent, #22d3ee, transparent); }
```

Useful CSS variables are declared at the top of [`src/web/style.css`](../../src/web/style.css): `--bg`, `--panel`, `--line`, `--text`, `--muted`, `--pink`, `--mint`, `--amber`, `--violet`, `--blue`, `--red`, `--green`, `--radius`, `--font`. Some legacy rules still embed the original pink in `rgba()` values; override the specific class if you need a 100% consistent palette. To change the favicon or inline brand SVG, edit `src/web/favicon.svg` / `src/web/index.html` in a fork.

The native studio uses an egui theme (constants at the top of `src/studio.rs`); `custom.css` applies to the web panel only. `brand_name` applies to both.

## 4. Rules & presets are data, not code

The engine ships no game-specific logic. Actions are strings interpreted by **your** game/plugin:

```json
{ "action": "spawn", "target": "void_dragon", "amount": 1 }
```

Here `void_dragon` is arbitrary — map it to any actor, prefab, entity or command your game understands. You can rename targets, add actions, or create completely different rules from the panel, API or `rules.json`.

### Custom initial rules

1. Stop OpenTik.
2. Copy `templates/rules.default.json` (English) or `templates/rules.pt-BR.json` (Portuguese names) to `opentik-data/rules.default.json` and edit freely. Each rule supports:
   ```json
   {
     "name": "Gift → Action",
     "trigger": "gift",
     "filter": "Rose | Doughnut",
     "min_quantity": 1,
     "combo_each": false,
     "cooldown_ms": 500,
     "actions": [{ "action": "spawn", "target": "my_entity", "amount": 2, "text": "" }]
   }
   ```
3. If `opentik-data/rules.json` does **not** exist, OpenTik uses `rules.default.json` (when valid) or the embedded template, then writes `rules.json`. To regenerate from the template later, back up and delete `rules.json` before restarting.

Validation limits are documented in [RULES.md](RULES.md). Invalid rules are discarded on load.

### Custom gift catalog

`opentik-data/gifts.json` accepts an array of `{ "id": number, "name": string, "diamonds": number }`. Entries override built-in presets with the same name (case-insensitive) or add new ones. They are used by the simulator (automatic `gift_id`/`diamonds` lookup) and shown in the catalog; real events still update the catalog dynamically.

```json
[
  { "id": 900001, "name": "Custom Star", "diamonds": 50 },
  { "id": 5655, "name": "Rose", "diamonds": 2 }
]
```

## 5. Ports, generic embedding

- CLI: `--host`, `--port`, `--data-dir`, `--headless`, `--studio`. Use `--port 0` for an ephemeral port in tests.
- The server exposes only generic transports (REST, WebSocket, SSE); any language, engine, overlay or bot can consume it. The Godot/Unity/Unreal plugins are reference clients, not hard dependencies.
- `POST /api/v1/connect` accepts `provider`, `channel` and optional `room_id`; the relay provider turns any WebSocket with OpenTik/TikFinity JSON into events.
- To expose OpenTik to other machines, keep the HTTP server bound to loopback and put an authenticated TLS proxy in front (see [SECURITY_PRIVACY.md](SECURITY_PRIVACY.md)).
- Installer/CI can pre-seed `opentik-data/` (`config.json`, `locales/`, `custom.css`, `rules.default.json`, `gifts.json`) inside your distribution.

## 6. White-label checklist

Things you can change without touching Rust:

- [ ] `brand_name`, `brand_tagline` → panel, studio, health/title.
- [ ] `language` + `opentik-data/locales/<code>.json` → any language or custom wording.
- [ ] `opentik-data/custom.css` → colors, typography, spacing, logo tweaks.
- [ ] `rules.default.json` → default automations for your game.
- [ ] `gifts.json` → extra/overridden gift catalog entries.

Things that live in source/repository files (fork only):

- [ ] Binary name (`Cargo.toml`, `src/main.rs` usage), default `brand_name`/`brand_tagline` in `model::Config::default()`.
- [ ] Plugin/package names (`plugin.cfg`, `package.json`, `OpenTikLiveBridge.uplugin`, namespaces) and native studio window title (`src/studio.rs` `run_native`).
- [ ] Favicon/brand SVG (`src/web/favicon.svg`, `src/web/index.html`), default theme tokens (`src/web/style.css`), egui colors (`src/studio.rs`).
- [ ] Built-in locale files (`src/web/locales/en.json`, `pt-BR.json`) and embedded default rules (`templates/rules.default.json`).

Under the [OpenTik Community License](../../LICENSE), free use, modification and free redistribution are allowed; **selling the software or replicas/rebrands is prohibited**. Free rebrands must keep the license and copyright notices, and must not imply endorsement by the OpenTik project.

## 7. Quick recipes

**Spanish UI without code, on first run:**

```powershell
# Windows PowerShell
New-Item -ItemType Directory -Force opentik-data\locales | Out-Null
Copy-Item templates\locale.es.json opentik-data\locales\es.json
# Set "language": "es" in opentik-data/config.json (or via the top-bar selector)
```

```bash
# Linux/macOS
mkdir -p opentik-data/locales
cp templates/locale.es.json opentik-data/locales/es.json
```

**Team/community branding:**

```json
{ "language": "pt-BR", "brand_name": "MinhaLive Engine", "brand_tagline": "Interação em tempo real para o meu jogo" }
```

**Generic game with custom actions:** keep the action names (`spawn`, `heal`, `damage`, `give_coins`, `command`, `overlay`, `sound`, `chat_reply`, `custom`) and map `target`/`text`/`amount` in your plugin code — no changes to OpenTik are needed.
