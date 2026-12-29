# Godot 4 example — OpenTik

**Languages:** English · [Português (Brasil)](README.pt-BR.md)

Minimal project that uses the `OpenTik` autoload and the plugin's WebSocket client.

## Run

1. At the repository root, start the server:

   ```bash
   cargo run
   ```

2. Open the `examples/godot` folder in **Godot 4.3+** and press **F5** (Play).
3. In the example game:
   - `Space` connects the server to the `simulator` provider (label `godot-example`).
   - `1` simulates a **Rose** gift → the default rule fires `spawn slime`.
   - `2` simulates a **Lion** gift → `spawn void_dragon`.
   - `3` simulates the comment **!fire** → `command fireball`.
   - `4` simulates **100 likes** → `heal player 10` (every 100).
   - `5` simulates a **new follower** → `spawn npc`.

The `main.gd` script listens to `gift_received`, `chat_received`, `follow_received` and `action_received`; the game state (HP, slimes, bosses, coins) is changed by OpenTik's **rule actions**.

## Structure

- `addons/opentik/` — copy of the plugin (`../plugins/godot/addons/opentik`). When updating the plugin, copy the folder again.
- `project.godot` — registers the `OpenTik` autoload pointing to `res://addons/opentik/livebridge.gd`.
- `main.gd` — example of API usage.

## No-code nodes

In addition to the signal API, the plugin includes nodes ready to drag into the scene:

- `OpenTikGiftTrigger` (`triggers/gift_trigger.gd`)
- `OpenTikChatTrigger` (`triggers/chat_trigger.gd`)
- `OpenTikLikeTrigger` (`triggers/like_trigger.gd`)
- `OpenTikFollowTrigger` (`triggers/follow_trigger.gd`)
- `OpenTikActionTrigger` (`triggers/action_trigger.gd`)
- `OpenTikActionManager` (`live_action_manager.gd`) — forwards actions to `on_live_action(event)` on any node.

More details in [`../../docs/en/PLUGINS.md`](../../docs/en/PLUGINS.md).
