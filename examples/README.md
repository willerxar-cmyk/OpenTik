# Examples

**Languages:** English · [Português (Brasil)](README.pt-BR.md)

| Example | Status | How to run |
| --- | --- | --- |
| [`godot/`](godot/README.md) | Complete Godot 4.3+ project with the addon copied in and a commented `main.gd`. | `cargo run` at the root + open `examples/godot` in Godot and press F5. |
| Unity | `Samples~/Basic/LiveBridgeSample.cs` sample inside the `plugins/unity/com.opentik.livebridge` package (importable via Package Manager). | Install the package, import the sample, add `LiveBridgeClient` + `LiveBridgeSample` to the scene and run. |
| Unreal | C++ and Blueprint recipe in [`plugins/unreal/OpenTikLiveBridge/README.md`](../plugins/unreal/OpenTikLiveBridge/README.md). | Copy the plugin to `Plugins/`, compile and call `Connect`/`ConnectChannel` in `BeginPlay` (or Blueprint). |

## Common test script

1. Start OpenTik: `cargo run` (panel at `http://127.0.0.1:21213`).
2. In the example game, enable simulator mode (`Space` in Godot/Unity, or `ConnectChannel("simulator", ...)` in Unreal/Blueprint).
3. Fire gifts/chat/likes from the example itself or from the **Simulator** tab in the panel:
   - `Rose` → action `spawn slime ×1`
   - `Doughnut` → `heal player ×20`
   - `Lion` → `spawn void_dragon ×1`
   - `!fire` → `command fireball ×1`
   - `100 likes` → `heal player ×10`
   - `follow` → `spawn npc ×1`
   - `share` → `spawn chest ×1`
   - `subscribe` → `spawn ally ×1`
   - Combo of 5+ gifts (with `combo_completed: true`) → `command multiply_enemies ×2`
4. Edit the rules under **Rules** in the panel and watch the game react without recompiling anything.

The examples use OpenTik's default rules; if you changed/deleted rules in `opentik-data/rules.json`, delete the file (with the server stopped) to restore the presets.
