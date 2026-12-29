# Rule engine

Rules turn normalized events into **actions** for the game. They live in `opentik-data/rules.json`, are editable through the **Rules** panel, the REST API (`/api/v1/rules`) and the native studio (enable/delete). The engine is deterministic and evaluated on the server's async thread, without blocking rendering.

## Structure

```json
{
  "id": "uuid",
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

| Field | Role |
| --- | --- |
| `name` | Name shown in the panel and in `action` events (1–80 characters). |
| `enabled` | A disabled rule is ignored without losing its configuration. |
| `trigger` | `gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join`. |
| `filter` | Text filter for the trigger (gift or chat). |
| `min_quantity` | Minimum quantity (gift) or milestone (likes). |
| `combo_each` | For gifts, fires on every combo tick instead of only on completion. |
| `cooldown_ms` | Minimum interval between firings of the same rule (0–3,600,000 ms). |
| `actions` | Up to 8 actions executed in sequence when the rule matches. |

The API validates and normalizes every rule before saving: required name, known trigger and actions, size limits, `amount` between -1,000,000 and 1,000,000, at least one action and at most eight. Errors return `400` with `{ "error": "..." }`.

## Triggers

### Gift (`gift`)

- `filter`: exact gift name, case-insensitive. Empty = any gift. Use `|` for alternatives: `Rose | Doughnut`.
- `min_quantity`: minimum combo quantity (`quantity`). E.g. `5` requires a combo of 5 or more.
- **Combos:** on completion, `combo_completed` is `true` and `quantity` is the combo total. With `combo_each: false` (default), intermediate ticks (`combo_completed: false`) do not fire the rule. With `combo_each: true`, every tick is evaluated and the game receives the action multiple times.
- Stats (`gifts`, `diamonds`) and viewer points only count when the combo is completed; the gift catalog is updated on completion.
- Unknown gifts are accepted: they use the submitted name and reported diamonds (or 0) and enter the catalog.

### Comment (`chat`)

- `filter`: exact case-insensitive comparison (`!fire` matches `!FIRE`, not `!fireball`).
- Use `|` for alternatives (`!heal | !life`) and trailing `*` for prefix (`!fire*`).
- Empty = any comment (use with a cooldown to avoid spam).
- `min_quantity` is not used; `combo_each` is not used.

### Likes (`like`)

- `min_quantity` is the **milestone** (practical default: `100`; zero is treated as `1`).
- The server accumulates `stats.total_likes`; each `like` event carries `count` (delta) and `total_likes` (accumulated).
- The rule fires when the total crosses a new multiple of the milestone: from 0→100 it fires 1 time; from 110→230 it crosses 200 and fires 1 time; from 0→350 it fires 3 times (limited to 100 crossings per event).
- A like rule created after likes already exist starts counting from the total prior to the next event — it does not fire for old likes.
- `filter` and `combo_each` are not used.

### Follower (`follow`), Share (`share`), Subscription (`subscribe`) and Join (`join`)

- Any event of the type fires the rule; `filter` and `min_quantity` are not used.
- Combine with `cooldown_ms` if you want to limit actions during floods of joins (e.g. `join`).

## Actions

Each action becomes an independent `type: "action"` event and is broadcast over WebSocket/SSE. The event carries the context of the original event (user, gift, quantity, etc.) in addition to `rule_id` and `rule_name`.

| `action` | Fields used | Example interpretation in the game |
| --- | --- | --- |
| `spawn` | `target`, `amount` | Create `amount` creatures `target` (slime, void_dragon, npc, chest, ally). |
| `heal` | `target`, `amount` | Heal `target` by `amount` (player). |
| `damage` | `target`, `amount` | Deal damage. |
| `give_coins` | `target`, `amount` | Add virtual currency. |
| `command` | `target`, `amount`, `text` | Execute a game command (`fireball`, `multiply_enemies`...). |
| `overlay` | `target`, `text` | Show an alert/overlay. |
| `sound` | `target`, `amount` | Play sound (`target`) at volume (`amount`). |
| `chat_reply` | `text` | Reply in chat (if the client implements sending). |
| `custom` | `target`, `amount`, `text` | Free use by the game. |

`amount` is an integer; `0` is valid and useful for actions that do not use a value (e.g. `chat_reply`). `text` is omitted when empty.

## Cooldown

- Tracked per rule (`rule.id`), in memory; not persisted.
- The first execution of a rule is never blocked.
- In like rules, the milestone advances even when the cooldown blocks the firing (the cooldown limits the rate, it does not accumulate debt).
- Editing or deleting a rule clears its cooldown and its like milestone.

## Presets

OpenTik starts with nine rules in English defined in `templates/rules.default.json` (Rose → Slime, Doughnut → Heal etc.). You can disable, edit or delete them. To swap the presets without recompiling, copy `templates/rules.pt-BR.json` (or create your own) to `opentik-data/rules.default.json` before the first boot — when `rules.json` does not exist yet, that file is used as the initial template. If `rules.json` does not exist, the presets are written; if an empty list exists, it is respected (no rule is recreated).

## Recipe examples

**Combo of 5 identical gifts → multiply enemies by 2 (once per combo):**

```json
{
  "name": "Combo 5+ → Multiply enemies",
  "trigger": "gift",
  "filter": "",
  "min_quantity": 5,
  "combo_each": false,
  "cooldown_ms": 5000,
  "actions": [{ "action": "command", "target": "multiply_enemies", "amount": 2 }]
}
```

**Every gift tick during the combo → individual spawn ("gift by gift" mode):**

```json
{
  "name": "Each gift spawns a slime",
  "trigger": "gift",
  "filter": "Rose",
  "min_quantity": 1,
  "combo_each": true,
  "cooldown_ms": 0,
  "actions": [{ "action": "spawn", "target": "slime", "amount": 1 }]
}
```

**Boss damage every 100 likes, with cooldown:**

```json
{
  "name": "Likes hurt the boss",
  "trigger": "like",
  "min_quantity": 100,
  "cooldown_ms": 1000,
  "actions": [{ "action": "damage", "target": "boss", "amount": 50 }]
}
```

**Chat command with prefix and multiple actions:**

```json
{
  "name": "!party → party",
  "trigger": "chat",
  "filter": "!party",
  "cooldown_ms": 3000,
  "actions": [
    { "action": "overlay", "target": "party", "text": "Party time!" },
    { "action": "sound", "target": "party_horn", "amount": 80 },
    { "action": "spawn", "target": "confetti", "amount": 20 }
  ]
}
```

## Debugging

- Use the **Simulator** tab or `POST /api/v1/events/simulate`; the response brings the `actions` fired.
- The event monitor shows the incoming event followed by the actions (`⚡`).
- `GET /api/v1/events?limit=50` brings the recent in-memory history.
- To isolate a rule, disable the others in the panel and watch the simulation log.
- Invalid rules are not loaded on startup (they are discarded); fix them via `rules.json` or recreate them in the panel.

## Notes

- The engine does not execute code coming from chat. Chat only compares text against filters and emits typed actions.
- The web editor covers all fields and follows the UI language; the native studio allows enabling/disabling and deleting rules and points to the web panel for full editing. Rule names and action texts are user data and are not translated.
- The visual graph editor (Blueprints style) is on the roadmap; the current model is a list of rules with trigger → filter → actions.
