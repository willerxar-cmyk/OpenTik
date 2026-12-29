# OpenTik local API

The local server exposes three transports on the same process and port:

| Transport | Default URL | Use |
| --- | --- | --- |
| REST | `http://127.0.0.1:21213/api/v1` | Commands, queries, configuration, uploads |
| WebSocket | `ws://127.0.0.1:21213/ws` | Real-time stream of events, status, rules and music |
| TikFinity-compatible WebSocket | `ws://127.0.0.1:21213/tikfinity` | Read-only `{ "event", "data" }` stream for overlays and games that consume TikFinity Event API |
| SSE | `http://127.0.0.1:21213/api/v1/stream` | Unidirectional real-time stream over HTTP |

The host/port can be changed with `--host` and `--port`. By default the server listens only on `127.0.0.1` and **has no authentication**. Do not expose the port to the internet.

> **Transport:** real time uses WebSocket (bidirectional) and SSE (unidirectional) over local HTTP/1.1. WebTransport (HTTP/3/QUIC) is not used in this version.

> API error messages are returned in English; translation happens in the UI.

## Conventions

- All bodies are UTF-8 JSON (`Content-Type: application/json`), except `POST /api/v1/music/upload` (`multipart/form-data`).
- Errors return `{ "error": "message" }` with status `400` (validation), `404` (not found) or `413` (body too large).
- Dates/times are `timestamp` in milliseconds since the Unix epoch (UTC).
- Optional event fields are omitted when empty.
- The default JSON body limit is 2 MB; music uploads accept up to 210 MB.

### Normalized event format

```json
{
  "id": "2f0c3c0e-8a6c-4a0d-9b4d-7b8b1f0e8c11",
  "type": "gift",
  "source": "tiktok",
  "timestamp": 1798543947133,
  "username": "player123",
  "display_name": "Player 123",
  "user_id": "123456789",
  "avatar": "https://...",
  "gift_id": 5655,
  "gift_name": "Rose",
  "diamonds": 1,
  "quantity": 5,
  "repeat_count": 5,
  "combo_completed": true,
  "group_id": "0",
  "message": null,
  "count": null,
  "total_likes": null,
  "viewers": null,
  "total_viewers": null,
  "sub_month": null,
  "action": null,
  "target": null,
  "amount": null,
  "text": null,
  "rule_id": null,
  "rule_name": null,
  "detail": null
}
```

> In real JSON, null/empty fields are **omitted**. The table above shows all possible fields for reference.

| Field | Present in | Description |
| --- | --- | --- |
| `id` | all | Event UUID. |
| `type` | all | `gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join`, `viewer_count`, `action` or `system`. |
| `source` | all | `tiktok`, `relay`, `simulator`, `rule`, `api`... |
| `timestamp` | all | Milliseconds since 1970 (UTC). |
| `username`, `display_name`, `user_id`, `avatar` | events with a user | Viewer identification. |
| `gift_id`, `gift_name`, `diamonds`, `quantity`, `repeat_count`, `combo_completed`, `group_id` | `gift` | Gift, unit value in diamonds, combo quantity and whether the combo finished. |
| `message` | `chat` | Comment text. |
| `count`, `total_likes` | `like` | Likes in the batch and cumulative total in the session. |
| `viewers`, `total_viewers` | `viewer_count` | Online viewers and total. |
| `sub_month` | `subscribe` | Subscription month. |
| `action`, `target`, `amount`, `text`, `rule_id`, `rule_name` | `action` | Action triggered by the rule. |
| `detail` | `system` | Informational text (errors, connection, end of live). |

### Actions (`type: "action"`)

| `action` | Typical use | Fields |
| --- | --- | --- |
| `spawn` | Spawn a creature/NPC/object | `target`, `amount` |
| `heal` | Heal | `target`, `amount` |
| `damage` | Damage | `target`, `amount` |
| `give_coins` | Virtual currency | `target`, `amount` |
| `command` | Generic game command | `target`, `amount`, `text` |
| `overlay` | Alert/overlay | `target`, `text` |
| `sound` | Sound effect | `target`, `amount` |
| `chat_reply` | Chat reply | `text` |
| `custom` | Free-form | `target`, `amount`, `text` |

The `action` event also carries the context of the source event (`username`, `gift_name`, `quantity`, `message`...).

---

## REST

### `GET /api/v1/health`

```json
{ "status": "ok", "name": "OpenTik", "version": "0.1.0", "uptime_ms": 12480 }
```

### `GET /api/v1/status`

```json
{
  "server": {
    "name": "OpenTik",
    "version": "0.1.0",
    "api_base": "http://127.0.0.1:21213",
    "ws_url": "ws://127.0.0.1:21213/ws",
    "sse_url": "http://127.0.0.1:21213/api/v1/stream",
    "bind": "127.0.0.1",
    "port": 21213,
    "started_at": 1798543900000,
    "uptime_ms": 47000
  },
  "connection": {
    "state": "connected",
    "provider": "tiktok",
    "channel": "@yourchannel",
    "room_id": "7483920192837465",
    "since": 1798543920000,
    "error": null,
    "reconnects": 0
  },
  "stats": {
    "events_total": 128,
    "events_per_minute": 34,
    "gifts": 12,
    "diamonds": 3456,
    "likes": 900,
    "follows": 4,
    "shares": 2,
    "subscribers": 1,
    "joins": 80,
    "unique_viewers": 42,
    "viewers_online": 1284,
    "total_viewers": 5000,
    "actions_fired": 21
  }
}
```

`connection.state` can be `disconnected`, `connecting`, `connected`, `reconnecting` or `error`.

### `POST /api/v1/connect`

```json
{ "provider": "tiktok", "channel": "@yourchannel", "room_id": "optional" }
```

- `provider`: `tiktok`, `simulator` or `relay`.
- `channel`:
  - TikTok: `@user`, `user` or URL `https://www.tiktok.com/@user/live`.
  - Simulator: optional label (default `simulator`).
  - Relay: URL `ws://...` or `wss://...`.
- `room_id`: optional (TikTok); when omitted, OpenTik resolves the room through the public API/HTML.

Returns the initial `ConnectionStatus`. For TikTok/relay the connection happens in the background; follow it via `GET /api/v1/status`, WebSocket (`status`) or SSE. Connecting replaces the previous session.

Examples:

```bash
curl -X POST http://127.0.0.1:21213/api/v1/connect \
  -H "Content-Type: application/json" \
  -d '{"provider":"simulator","channel":"demo"}'

curl -X POST http://127.0.0.1:21213/api/v1/connect \
  -H "Content-Type: application/json" \
  -d '{"provider":"tiktok","channel":"@yourchannel"}'

curl -X POST http://127.0.0.1:21213/api/v1/connect \
  -H "Content-Type: application/json" \
  -d '{"provider":"relay","channel":"ws://127.0.0.1:9000"}'
```

### `POST /api/v1/disconnect`

No body. Ends the active session (aborts the provider task) and returns `ConnectionStatus` with `state: "disconnected"`.

### `GET /api/v1/events?limit=200`

Returns a list (oldest → newest) of the latest in-memory events. `limit` defaults to `200`, maximum `500`. Includes `action` and `system` events.

### `DELETE /api/v1/events`

Clears the in-memory history. Returns `{ "ok": true }`.

### `POST /api/v1/events/simulate`

Body (`SimulateRequest`):

| Field | Type | Description |
| --- | --- | --- |
| `type` (or `event`) | string | `gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join` or `viewer_count`. |
| `username` | string | Viewer (default `sim_player`; accepts `@`). |
| `display_name`, `user_id` | string | Optional. |
| `gift_name` | string | Required for `gift`. |
| `gift_id`, `diamonds` | int | Optional; when omitted, uses the catalog for known gifts. |
| `quantity` | int | Gift: 1–100,000 (default 1). |
| `combo_completed` | bool | Gift: default `true`. |
| `message` | string | Required for `chat`. |
| `count` | int | Likes in the batch (default 1; 1–1,000,000). |
| `viewers`, `total_viewers` | int | For `viewer_count`. |
| `sub_month` | int | For `subscribe`. |

Response:

```json
{
  "event": { "type": "gift", "gift_name": "Rose", "quantity": 5, "combo_completed": true, "...": "..." },
  "actions": [
    { "type": "action", "action": "spawn", "target": "slime", "amount": 1, "rule_name": "Rose → Slime", "...": "..." }
  ]
}
```

Examples:

```bash
# Gift
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" \
  -d '{"type":"gift","username":"player123","gift_name":"Rose","quantity":5,"combo_completed":true}'

# Combo in progress (does not trigger rules that require a completed combo)
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" \
  -d '{"type":"gift","username":"player123","gift_name":"Lion","quantity":1,"combo_completed":false}'

# Chat
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" \
  -d '{"type":"chat","username":"ana","message":"!fire"}'

# 100 likes (fires at every 100-like milestone)
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" \
  -d '{"type":"like","username":"bia","count":100}'

# Others
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" -d '{"type":"follow","username":"carla"}'
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" -d '{"type":"viewer_count","viewers":1284,"total_viewers":5000}'
```

### Rules

| Method | Route | Description |
| --- | --- | --- |
| `GET` | `/api/v1/rules` | Lists all rules. |
| `POST` | `/api/v1/rules` | Creates a rule (returns `201` + rule with `id`). |
| `PUT` | `/api/v1/rules/{id}` | Replaces the rule with the submitted body. |
| `DELETE` | `/api/v1/rules/{id}` | Removes the rule. |

Body (`Rule`):

```json
{
  "id": "optional-on-post",
  "name": "Rose → Slime",
  "enabled": true,
  "trigger": "gift",
  "filter": "Rose",
  "min_quantity": 1,
  "combo_each": false,
  "cooldown_ms": 0,
  "actions": [
    { "action": "spawn", "target": "slime", "amount": 1, "text": "" }
  ]
}
```

| Field | Rule |
| --- | --- |
| `name` | Required, 1–80 characters. |
| `enabled` | Default `true`. |
| `trigger` | `gift`, `chat`, `like`, `follow`, `share`, `subscribe` or `join`. |
| `filter` | Up to 120 characters. Gift: exact name (case-insensitive), `|` for alternatives, empty = any. Chat: exact text, trailing `*` for prefix, `|` for alternatives, empty = any. Ignored on other triggers. |
| `min_quantity` | 0–1,000,000,000. Gift: minimum quantity. Likes: milestone (e.g. `100`). |
| `combo_each` | `true` fires the gift rule on every combo tick; `false` (default) only on `combo_completed`. |
| `cooldown_ms` | 0–3,600,000. Minimum time between firings of the same rule. |
| `actions` | 1–8 actions. `action` ∈ `spawn`, `damage`, `heal`, `give_coins`, `command`, `overlay`, `sound`, `chat_reply`, `custom`; `target` ≤120; `text` ≤280; `amount` between -1,000,000 and 1,000,000. |

Validation failures return `400`; a nonexistent rule returns `404`. Every change is persisted to `rules.json` and broadcast over the WebSocket (`type: "rules"`).

### `GET /api/v1/gifts`

Lists the dynamic catalog sorted by units received (descending), diamonds and name:

```json
[
  { "id": 5655, "name": "Rose", "diamonds": 1, "count": 5, "source": "preset" },
  { "id": 5879, "name": "Doughnut", "diamonds": 30, "count": 0, "source": "preset" }
]
```

Unknown gifts seen in events enter the catalog automatically with `count` incremented when the combo completes.

### `GET /api/v1/viewers`

In-memory ranking sorted by points:

```json
[
  {
    "username": "player123",
    "display_name": "Player 123",
    "user_id": "sim:player123",
    "avatar": "",
    "points": 30120,
    "diamonds_gifted": 29999,
    "gifts_sent": 1,
    "likes": 100,
    "comments": 1,
    "follows": 0,
    "shares": 0,
    "first_seen": 1798543947000,
    "last_seen": 1798543960000
  }
]
```

Scoring: completed gift = `diamonds × quantity + 5`; chat = `+10`; like = `+1` per like; follow = `+25`; share = `+15`; subscription = `+50`; join = `+1`.

### `GET /api/v1/config` and `PUT /api/v1/config`

```json
{
  "language": "en",
  "brand_name": "OpenTik",
  "brand_tagline": "Live Interaction Engine",
  "tiktok_signer_url": "https://signer.example/webcast/fetch",
  "tiktok_user_agent": "Mozilla/5.0 ...",
  "auto_connect_provider": "tiktok",
  "auto_connect_channel": "@yourchannel"
}
```

- `language`: UI language; default `en`. Accepts `pt-BR` or any available locale (built-in or in `opentik-data/locales/<code>.json`). An unavailable language returns `400`.
- `brand_name`: name shown in the panel, native studio, page title and `/api/v1/health` (up to 40 characters; empty falls back to `OpenTik`).
- `brand_tagline`: tagline shown below the name (up to 80 characters).
- `tiktok_signer_url`: empty or `http(s)://` URL (up to 500 characters).
- `tiktok_user_agent`: up to 500 characters.
- `auto_connect_provider`: empty, `tiktok`, `relay` or `simulator`; if not empty, `auto_connect_channel` is required (relay requires `ws://`/`wss://`).
- Auto-connect happens when the server starts. Changes are saved to `config.json` and applied on the next connection.

### i18n — `GET /api/v1/i18n` and `GET /api/v1/i18n/{lang}`

`GET /api/v1/i18n` lists the available languages:

```json
{
  "default": "en",
  "languages": [
    { "code": "en", "label": "English", "builtin": true, "dir": "ltr" },
    { "code": "pt-BR", "label": "Português (Brasil)", "builtin": true, "dir": "ltr" }
  ]
}
```

`GET /api/v1/i18n/{lang}` returns a flat object `{"key": "text"}` with the language merged over English (fallback). Invalid codes return `400`; unknown languages fall back to English. Custom locales live in `opentik-data/locales/<code>.json` (flat or nested JSON; keys are flattened with dots). See `docs/en/CUSTOMIZATION.md`.

### Custom CSS — `GET /custom.css`

If `opentik-data/custom.css` exists, it is served at `/custom.css` and loaded after the default theme. Without the file, it returns `404` (the panel ignores it).

### Music

| Method | Route | Description |
| --- | --- | --- |
| `GET` | `/api/v1/music` | Returns `MusicState`. |
| `POST` | `/api/v1/music/action` | Executes a transport action. |
| `PUT` | `/api/v1/music/volume` | Sets volume `{ "volume": 0.0–1.0 }`. |
| `POST` | `/api/v1/music/tracks` | Adds a local track `{ "path": "C:\\...\\track.mp3", "title": "optional" }`. |
| `POST` | `/api/v1/music/upload` | `multipart/form-data` upload, field `file` (MP3/WAV/FLAC/OGG, up to 200 MB). |
| `DELETE` | `/api/v1/music/tracks/{id}` | Removes a track from the playlist (uploaded files remain in `opentik-data/music`). |

`POST /api/v1/music/action`:

```json
{ "action": "play", "index": 0 }
```

| `action` | Effect |
| --- | --- |
| `play` | Plays track `index` (if omitted, uses the current one or 0) and enables the player. |
| `pause` | Pauses. |
| `resume` | Resumes the current track. |
| `toggle` | Toggles pause/resume or starts the playlist. |
| `next` / `prev` | Moves forward/back one track (circular). |
| `stop` | Stops and resets the position. |
| `enable` / `disable` | Turns the player on/off; disabling stops playback. |

`MusicState`:

```json
{
  "enabled": true,
  "volume": 0.7,
  "playlist": [
    { "id": "uuid", "title": "track", "path": "C:\\...\\track.mp3", "source": "local" }
  ],
  "current_index": 0,
  "playing": true,
  "paused": false,
  "audio_available": true,
  "position_ms": 1022,
  "duration_ms": 2000,
  "error": null
}
```

Common errors: invalid index, empty playlist, unsupported format, nonexistent file, volume outside `0.0–1.0` (all `400`); nonexistent track on removal (`404`).

---

## SSE — `GET /api/v1/stream`

`text/event-stream` stream with keep-alive every 15 s.

- Event `hello`: same payload as the WebSocket `hello` (`status`, `rules`, `music`).
- Event `message`: any message from the bus (`event`, `status`, `rules`, `music`...), as JSON.

```bash
curl -N http://127.0.0.1:21213/api/v1/stream
```

```text
event: hello
data: {"type":"hello","data":{"status":{...},"rules":[...],"music":{...}}}

event: message
data: {"type":"event","data":{"type":"gift","gift_name":"Rose",...}}
```

Slow SSE clients may miss older messages on the channel; for full ACK control and bidirectional commands use WebSocket.

---

## WebSocket — `GET /ws`

On connect, the server immediately sends:

```json
{
  "type": "hello",
  "data": {
    "status": { "server": {}, "connection": {}, "stats": {} },
    "rules": [],
    "music": {}
  }
}
```

Server → client messages (`{ "type": "...", "data": ... }`):

| `type` | `data` | When |
| --- | --- | --- |
| `hello` | `{ status, rules, music }` | When the connection opens. |
| `event` | Normalized event | On every ingested event and every `action`/`system`. |
| `status` | `StatusResponse` | Connection change (connect/disconnect/error). |
| `rules` | `Rule[]` | After creating/editing/deleting a rule. |
| `music` | `MusicState` | After any player change/action. |
| `ack` | `{ command, ok, error? }` | Response to client commands and `lagged` notice. |
| `pong` | `{ t, server_time }` | Response to `ping`. |

Client → server commands:

```json
{ "type": "ping", "data": { "t": 123 } }
{ "type": "simulate", "data": { "type": "gift", "username": "player123", "gift_name": "Rose", "quantity": 5 } }
{ "type": "connect", "data": { "provider": "simulator", "channel": "demo" } }
{ "type": "disconnect", "data": {} }
```

- `simulate`: same body as `POST /api/v1/events/simulate`; the generated events reach all clients via `event`.
- `connect`: body of `POST /api/v1/connect`; response `ack { command: "connect", ok }`.
- `disconnect`: no body; response `ack`.
- `ping`: returns `pong` with the same `t` and `server_time`.

Minimal example (Node.js 22+):

```javascript
const ws = new WebSocket("ws://127.0.0.1:21213/ws");
ws.onmessage = ({ data }) => {
  const msg = JSON.parse(data);
  if (msg.type === "hello") {
    console.log("Connected to OpenTik", msg.data.status.connection.state);
    ws.send(JSON.stringify({ type: "connect", data: { provider: "simulator", channel: "node" } }));
  }
  if (msg.type === "event" && msg.data.type === "action") {
    console.log("ACTION:", msg.data.action, msg.data.target, msg.data.amount);
  }
};
```

If a client falls behind and overflows the broadcast buffer (2,048 messages), it receives `{"type":"ack","data":{"command":"lagged","ok":false,"error":"N old messages were discarded..."}}`. The client should resync with `GET /api/v1/status` and `GET /api/v1/events`.

---

## TikFinity-compatible WebSocket — `GET /tikfinity`

A read-only output for existing TikFinity Event API consumers (overlays, games, bots). It forwards every normalized `gift`, `like`, `follow`, `chat`, `share`, `subscribe`, `join` and `viewer_count` event as a TikFinity envelope:

```json
{
  "event": "gift",
  "data": {
    "msgId": "2f0c3c0e-8a6c-4a0d-9b4d-7b8b1f0e8c11",
    "uniqueId": "player123",
    "userId": "7413885846764711111",
    "nickname": "Player 123",
    "profilePictureUrl": "https://p16-sign.tiktokcdn.com/...",
    "giftId": 5655,
    "giftName": "Rose",
    "diamondCount": 1,
    "repeatCount": 5,
    "repeatEnd": true,
    "giftType": 0,
    "groupId": "0"
  }
}
```

- User fields (`uniqueId`, `userId`, `nickname`, optional `profilePictureUrl`) are at the top level of `data`, matching the shape accepted by the `relay` provider and by Lume CNC's bridge.
- Gifts keep TikTok combo semantics: in-progress ticks have `repeatEnd: false` and `giftType: 1`; completed gifts have `repeatEnd: true` and `giftType: 0`. `diamondCount` is the unit value and `repeatCount` the number of units.
- Likes carry `likeCount` (batch delta) and, when known, `totalLikeCount`. `chat` carries `comment`; `subscribe` carries `subMonth`; `viewer_count` carries `viewerCount`/`totalViewerCount`.
- Events without a TikFinity equivalent (`system`, `action`, empty likes) are not sent. Incoming client frames are ignored; the endpoint only streams.
- The endpoint uses the same no-authentication localhost model as `/ws`; do not expose the server publicly.

---

## Static assets

| Route | Content |
| --- | --- |
| `GET /` and `/index.html` | OpenTik Studio panel. |
| `GET /styles.css` | Panel styles. |
| `GET /app.js` | Panel logic (no build). |
| `GET /favicon.svg` | Icon. |
| `GET /custom.css` | User custom CSS (404 if it does not exist in `opentik-data/custom.css`). |

Unknown routes outside `/api/` fall back to the panel; unknown routes under `/api/` return JSON `404`.

## Limits and defaults

| Item | Value |
| --- | --- |
| Default listen | `127.0.0.1:21213` |
| JSON body | 2 MB (Axum default) |
| Music upload | 210 MB (file limit: 200 MB) |
| Event history | 500 (memory) |
| Broadcast buffer | 2,048 messages |
| Deduplication | 4,096 recent keys |
| Maximum cooldown per rule | 3,600,000 ms |
| Actions per rule | 8 |
| Audio formats | `.mp3`, `.wav`, `.flac`, `.ogg` |
| Built-in languages | `en` (default), `pt-BR`; extensible in `opentik-data/locales/*.json` |
| Locale/CSS upload | Local files in `opentik-data/` (no upload over HTTP) |
