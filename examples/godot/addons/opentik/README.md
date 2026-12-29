# OpenTik LiveBridge — Godot 4

**Languages:** English · [Português (Brasil)](README.pt-BR.md)

Addon that connects any Godot 4 project to the local OpenTik server in real time over WebSocket.

## Installation

1. Copy the `opentik/` folder to `res://addons/opentik/` in your project.
2. Enable **OpenTik LiveBridge** in **Project → Project Settings → Plugins**.
   - This registers the global autoload **`OpenTik`** (`res://addons/opentik/livebridge.gd`).
   - If you prefer to configure it manually: **Project Settings → Globals → Autoload**, path `res://addons/opentik/livebridge.gd`, name `OpenTik`.
3. Run the OpenTik server at the repository root: `cargo run`.
4. Run your game: the autoload connects to `ws://127.0.0.1:21213/ws` and reconnects on its own.

Requires Godot 4.x (native WebSocketPeer). The example project in `examples/godot` already ships with the addon copied in.

## Usage via signals

```gdscript
extends Node3D

func _ready() -> void:
    OpenTik.gift_received.connect(_on_gift)
    OpenTik.chat_received.connect(_on_chat)
    OpenTik.follow_received.connect(_on_follow)
    OpenTik.action_received.connect(_on_action)
    OpenTik.connect_channel("tiktok", "@daybelow_live") # or "simulator", "simulator"

func _on_gift(event: Dictionary) -> void:
    if event.get("gift_name", "") == "Rose" and event.get("combo_completed", false):
        spawn_enemy("slime", int(event.get("quantity", 1)))

func _on_chat(event: Dictionary) -> void:
    if event.get("message", "") == "!heal":
        heal_player(10)

func _on_follow(event: Dictionary) -> void:
    spawn_npc(str(event.get("username", "viewer")))

func _on_action(event: Dictionary) -> void:
    match event.get("action", ""):
        "spawn": spawn_enemy(event.get("target", "slime"), int(event.get("amount", 1)))
        "heal": heal_player(int(event.get("amount", 10)))
        "command":
            if event.get("target", "") == "fireball":
                cast_fireball()
```

### Autoload properties

| Property | Default | Description |
| --- | --- | --- |
| `server_url` | `ws://127.0.0.1:21213/ws` | Local OpenTik WebSocket. |
| `auto_reconnect` | `true` | Reconnects when the server stops/restarts. |
| `reconnect_interval` | `2.0` | Interval between attempts (seconds). |
| `log_events` | `false` | Prints received events to the console. |

### Methods

- `connect_channel(provider, channel, room_id = "")` — `provider`: `"tiktok"`, `"simulator"` or `"relay"`.
- `disconnect_channel()`
- `simulate(event: Dictionary) -> bool` — sends a test event to the server.
- `send_command(command: String, data: Dictionary = {}) -> bool`
- `is_server_connected() -> bool`
- `get_connection() -> Dictionary` — session state (`state`, `provider`, `channel`, `room_id`...).

### Signals

`bridge_connected`, `bridge_disconnected`, `connection_status_changed(connection)`, `event_received(event)`, `gift_received(event)`, `chat_received(event)`, `like_received(event)`, `follow_received(event)`, `share_received(event)`, `subscribe_received(event)`, `join_received(event)`, `viewer_count_received(event)`, `action_received(event)`, `system_received(event)`, `rules_updated(rules)`, `music_updated(music)`, `server_error(message)`.

## No-code nodes

| Script | `class_name` | Usage |
| --- | --- | --- |
| `triggers/gift_trigger.gd` | `OpenTikGiftTrigger` | Emits `triggered(event)` for gifts (name list with `|`, minimum quantity, full combo only, user filter). |
| `triggers/chat_trigger.gd` | `OpenTikChatTrigger` | Emits for commands (`!fire`, `!fire*`, `!a|!b`). |
| `triggers/like_trigger.gd` | `OpenTikLikeTrigger` | Emits at every like milestone (default 100). |
| `triggers/follow_trigger.gd` | `OpenTikFollowTrigger` | Emits on a new follower. |
| `triggers/action_trigger.gd` | `OpenTikActionTrigger` | Emits per action (`spawn|heal`) and target (`slime|void_dragon`). |
| `live_action_manager.gd` | `OpenTikActionManager` | Forwards actions to `on_live_action(event)` on the node at `target_path`. |

To use: add the script as a child node of any scene, configure the properties in the Inspector and connect the `triggered` signal to your method (or use an `OpenTikActionManager` pointing at your main script).

## Notes

- Triggers skip execution in the editor (`Engine.is_editor_hint()`).
- The autoload uses native `WebSocketPeer` and `JSON.parse_string`; there are no external dependencies.
- `action_received` is the recommended way to connect OpenTik rules to the game: rules live on the server and the game only executes actions.
- Runnable example and further details: `examples/godot/` and `docs/en/PLUGINS.md` at the repository root.
