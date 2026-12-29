# Plugins: Godot 4, Unity and Unreal Engine 5

The three plugins are thin clients of OpenTik's local WebSocket. They **do not** access TikTok directly, **do not** execute rules and **do not** need Rust in the game project. Only the OpenTik server running (`cargo run`) on the same machine is required.

```text
Game (Godot/Unity/Unreal) ──WebSocket──► ws://127.0.0.1:21213/ws ──► OpenTik (Rust)
```

> **Important:** the Rust core was compiled and tested in this repository. The plugins were written against the stable APIs of each engine, but **were not compiled/run in the editors** in this environment (Godot, Unity and Unreal were not installed). Treat them as reference integration ready to use, subject to minor engine version adjustments.

## Common contract

| WS message | Effect in the plugin |
| --- | --- |
| `hello` | Syncs connection status (and rules/music in Godot). |
| `event` (`gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join`, `viewer_count`, `action`, `system`) | Fires the corresponding signal/event/delegate. |
| `status` | Updates the live connection state (provider, channel, error). |
| `ack` with `ok: false` | Reports an error (e.g. invalid command). |

The `combo_completed` field only exists on `gift`; on other events it has the default value (`false`). Always check `type` before reading specific fields.

---

## Godot 4

### Installation

1. Copy `plugins/godot/addons/opentik/` to your project's `res://addons/opentik/`.
2. Open **Project → Project Settings → Plugins**, enable **OpenTik LiveBridge**.
3. The plugin registers the `OpenTik` autoload (`res://addons/opentik/livebridge.gd`). If you prefer to configure it manually, add the script as an autoload named `OpenTik` in **Project Settings → Globals → Autoload**.
4. Run the OpenTik server (`cargo run`) and run the scene. The autoload connects to `ws://127.0.0.1:21213/ws` and reconnects by itself.

### API — `OpenTik` autoload

```gdscript
# Exported properties (on the autoload, adjust in the script or via code)
OpenTik.server_url = "ws://127.0.0.1:21213/ws"
OpenTik.auto_reconnect = true
OpenTik.reconnect_interval = 2.0
OpenTik.log_events = false

# Methods
OpenTik.connect_channel("tiktok", "@yourchannel")          # provider: tiktok | simulator | relay
OpenTik.connect_channel("tiktok", "@yourchannel", "1234")  # optional room_id
OpenTik.connect_channel("simulator", "godot-demo")
OpenTik.connect_channel("relay", "ws://127.0.0.1:9000")
OpenTik.disconnect_channel()
OpenTik.simulate({"type": "gift", "username": "dev", "gift_name": "Rose", "quantity": 1})
OpenTik.is_server_connected()   # local WebSocket open?
OpenTik.get_connection()        # Dictionary with state, provider, channel, room_id...
```

### Signals

| Signal | When |
| --- | --- |
| `bridge_connected` / `bridge_disconnected` | Local WebSocket opened/closed (with automatic reconnection). |
| `connection_status_changed(connection: Dictionary)` | Live session state changed. |
| `event_received(event: Dictionary)` | Any normalized event. |
| `gift_received`, `chat_received`, `like_received`, `follow_received`, `share_received`, `subscribe_received`, `join_received`, `viewer_count_received` | Event of the corresponding type. |
| `action_received(event: Dictionary)` | Action triggered by a rule (`spawn`, `heal`, `command`...). |
| `system_received(event: Dictionary)` | System messages (connection, errors, end of live). |
| `rules_updated(rules: Array)` / `music_updated(music: Dictionary)` | Received in `hello` and on updates. |
| `server_error(message: String)` | Command invalid or rejected by the server. |

### Example

```gdscript
extends Node3D

func _ready() -> void:
    OpenTik.gift_received.connect(_on_gift)
    OpenTik.chat_received.connect(_on_chat)
    OpenTik.follow_received.connect(_on_follow)
    OpenTik.action_received.connect(_on_action)
    OpenTik.connect_channel("tiktok", "@yourchannel")

func _on_gift(event: Dictionary) -> void:
    if event.get("gift_name", "") == "Lion":
        spawn_boss("void_dragon")
    elif event.get("gift_name", "") == "Rose" and event.get("combo_completed", false):
        spawn_enemy("slime", int(event.get("quantity", 1)))

func _on_chat(event: Dictionary) -> void:
    if str(event.get("message", "")).to_lower() == "!heal":
        heal_player(10)

func _on_follow(event: Dictionary) -> void:
    spawn_npc(str(event.get("username", "viewer")))

func _on_action(event: Dictionary) -> void:
    match event.get("action", ""):
        "spawn":   spawn_enemy(str(event.get("target", "slime")), int(event.get("amount", 1)))
        "heal":    heal_player(int(event.get("amount", 10)))
        "damage":  damage_player(int(event.get("amount", 10)))
        "command":
            if event.get("target", "") == "fireball":
                cast_fireball(str(event.get("username", "")))
```

### No-code nodes

Add the scripts as nodes in the scene (all in `addons/opentik/triggers/` and `live_action_manager.gd`):

| Node (`class_name`) | Exported | Signal |
| --- | --- | --- |
| `OpenTikGiftTrigger` | `enabled`, `gift_name` (`|` alternatives), `min_quantity`, `combo_completed_only`, `username_filter` | `triggered(event)` |
| `OpenTikChatTrigger` | `enabled`, `command` (`!fire`, `!fire*`, `!a|!b`), `username_filter` | `triggered(event)` |
| `OpenTikLikeTrigger` | `enabled`, `milestone` (default 100) | `triggered(event)` |
| `OpenTikFollowTrigger` | `enabled` | `triggered(event)` |
| `OpenTikActionTrigger` | `enabled`, `action_filter` (`spawn|heal`), `target_filter` (`slime|void_dragon`) | `triggered(event)` |
| `OpenTikActionManager` | `target_path`, `method_name` (default `on_live_action`), `action_filter` | `forwarded(event)` + calls the method on the target |

Example: drag `OpenTikActionTrigger` into the scene, set `action_filter = "spawn"` and `target_filter = "slime"`, connect `triggered` to a method in your script that instantiates the slime scene. `OpenTikActionManager` automatically calls `func on_live_action(event: Dictionary)` on the `target_path` node for all actions (or filtered ones).

### Notes

- Requires Godot 4.x with native WebSocketPeer (desktop and mobile; web export depends on the browser's WebSocket).
- `@tool` is used only in `plugin.gd`; the triggers do not run in the editor.
- Runnable example in `examples/godot/` (includes a copy of the addon).

---

## Unity

### Installation

1. Open **Window → Package Manager → + → Add package from disk…** and select `plugins/unity/com.opentik.livebridge/package.json`.
   - Alternative: copy the folder to `Packages/com.opentik.livebridge` (embedded) or install via a git URL pointing to `?path=/plugins/unity/com.opentik.livebridge`.
2. The package contains:
   - `Runtime/OpenTik.LiveBridge.Runtime.asmdef` — `LiveBridgeClient`, `LiveEvent`, `JsonEnvelope`, models.
   - `Editor/OpenTik.LiveBridge.Editor.asmdef` — **OpenTik → Studio** window.
   - `Samples~/Basic` — `LiveBridgeSample.cs` (import via Package Manager or copy to `Assets/`).
3. Compatible with Unity 2021.3+ (C# 9), desktop and mobile. Uses no external packages or Newtonsoft.

### `LiveBridgeClient` (MonoBehaviour)

Add the component to a GameObject. Fields in the Inspector:

| Field | Default | Description |
| --- | --- | --- |
| `Server Url` | `ws://127.0.0.1:21213/ws` | OpenTik local WebSocket. |
| `Connect On Start` | `true` | Connects on start. |
| `Auto Reconnect` | `true` | Reconnects after a drop (with `Reconnect Delay`). |
| `Reconnect Delay` | `2` | Seconds between attempts. |
| `onAnyEvent`, `onGift`, `onChat`, `onAction` | empty | `UnityEvent<LiveEvent>` to wire in the Inspector. |
| `onConnectionState` | empty | `UnityEvent<string>` with the state (`connected`, `error`...). |

C# events:

```csharp
client.EventReceived += (LiveEvent e) => { }; // everything
client.GiftReceived += ...; client.ChatReceived += ...; client.LikeReceived += ...;
client.FollowReceived += ...; client.ShareReceived += ...; client.SubscribeReceived += ...;
client.JoinReceived += ...; client.ViewerCountReceived += ...;
client.ActionReceived += ...; client.SystemReceived += ...;
client.ConnectionChanged += (ConnectionStatus s) => { }; // session state
client.ServerConnectionChanged += (bool connected) => { }; // local WebSocket
client.ErrorReceived += (string message) => { };
```

Methods:

```csharp
client.Connect();
client.Disconnect();
client.ConnectChannel("tiktok", "@yourchannel");           // optional roomId: 3rd parameter
client.ConnectChannel("simulator", "unity-demo");
client.ConnectChannel("relay", "ws://127.0.0.1:9000");
client.DisconnectChannel();
client.SimulateGift("dev_unity", "Rose", 1, true);            // optional comboCompleted
client.SimulateChat("dev_unity", "!fire");
client.SimulateLike("dev_unity", 100);
client.SimulateFollow("dev_unity");
client.SendSimulate("{\"type\":\"viewer_count\",\"viewers\":1284,\"total_viewers\":5000}");
client.SendCommand("disconnect", "{}");
client.IsServerConnected; client.LastConnection;
```

Full example in `Samples~/Basic/LiveBridgeSample.cs`:

```csharp
using OpenTik.LiveBridge;
using UnityEngine;

public class MinhaLive : MonoBehaviour
{
    public LiveBridgeClient client;

    void Start()
    {
        client.GiftReceived += OnGift;
        client.ChatReceived += e => Debug.Log($"{e.username}: {e.message}");
        client.ActionReceived += OnAction;
    }

    void Update()
    {
        if (Input.GetKeyDown(KeyCode.Space)) client.ConnectChannel("simulator", "unity-demo");
        if (Input.GetKeyDown(KeyCode.Alpha1)) client.SimulateGift("dev_unity", "Rose");
    }

    void OnGift(LiveEvent e) => Debug.Log($"{e.username} sent {e.gift_name} x{e.quantity} (combo={e.combo_completed})");

    void OnAction(LiveEvent e)
    {
        switch (e.action)
        {
            case "spawn": Debug.Log($"Spawn {e.target} x{e.amount}"); break;
            case "heal":  Debug.Log($"Heal +{e.amount}"); break;
            case "command": Debug.Log($"Command {e.target}"); break;
        }
    }
}
```

### Editor window — **OpenTik → Studio**

- Open the web panel in the browser (`http://127.0.0.1:21213`).
- Check server status.
- Connect/disconnect the simulator.
- Send a gift, `!fire` and +100 likes without code.

### Notes

- `ClientWebSocket` works on Windows/macOS/Linux, Android and iOS with IL2CPP/Mono; **WebGL is not supported** (the browser does not expose `ClientWebSocket`).
- Messages are processed on the main thread via a concurrent queue drained in `Update`; events are only fired on the main thread, safe for `UnityEngine`.
- `LiveEvent` uses the JSON field names in snake_case; use `e.combo_completed`, `e.gift_name`, `e.total_likes`, etc.
- The `JsonEnvelope` parser separates `type` and `data` without dependencies and converts each payload with `JsonUtility`.

---

## Unreal Engine 5

### Installation

1. Copy `plugins/unreal/OpenTikLiveBridge/` to your project's `Plugins/OpenTikLiveBridge/` (or to the engine's `Plugins` folder).
2. Generate the project files (right-click the `.uproject` → *Generate Visual Studio project files*) and compile the `OpenTikLiveBridge` module.
3. Module dependencies (already in `OpenTikLiveBridge.Build.cs`): `Core`, `CoreUObject`, `Engine`, `WebSockets`, `Json`.
4. The plugin adds the `GameInstanceSubsystem` **`UOpenTikLiveBridgeSubsystem`**.

### Blueprint

1. In your `GameMode` Blueprint (or any actor with access to the Game Instance), call **Get Game Instance → Get Subsystem (OpenTik LiveBridge)**.
2. Call **Connect** in `BeginPlay` (the local WebSocket connects to `ws://127.0.0.1:21213/ws`; the `ServerUrl` property can be changed).
3. Use **Bind Event** on the delegates:
   - `OnEvent` (everything), `OnGift`, `OnChat`, `OnLike`, `OnFollow`, `OnShare`, `OnSubscribe`, `OnJoin`, `OnViewerCount`, `OnAction`, `OnSystem`;
   - `OnConnectionChanged` (session state), `OnServerConnectionChanged` (local WebSocket), `OnError`.
4. Call **Connect Channel** with `Provider` (`tiktok`, `simulator`, `relay`), `Channel` (`@user`, `simulator` or `ws://...`) and `RoomId` (can be empty).
5. To test: **Simulate Gift**, **Simulate Chat**, **Simulate Like**, **Simulate Follow** or **Send Command** (`disconnect`, `simulate`...).

### C++

```cpp
// MyGameMode.h
#include "GameFramework/GameModeBase.h"
#include "OpenTikTypes.h"
#include "MyGameMode.generated.h"

UCLASS()
class MYGAME_API AMyGameMode : public AGameModeBase
{
    GENERATED_BODY()
public:
    virtual void BeginPlay() override;

    UFUNCTION()
    void HandleGift(const FOpenTikEvent& Event);

    UFUNCTION()
    void HandleAction(const FOpenTikEvent& Event);
};

// MyGameMode.cpp
#include "MyGameMode.h"
#include "OpenTikLiveBridgeSubsystem.h"
#include "Engine/GameInstance.h"

void AMyGameMode::BeginPlay()
{
    Super::BeginPlay();
    if (UOpenTikLiveBridgeSubsystem* OpenTik = GetGameInstance()->GetSubsystem<UOpenTikLiveBridgeSubsystem>())
    {
        OpenTik->OnGift.AddDynamic(this, &AMyGameMode::HandleGift);
        OpenTik->OnAction.AddDynamic(this, &AMyGameMode::HandleAction);
        OpenTik->Connect();
        OpenTik->ConnectChannel(TEXT("simulator"), TEXT("unreal-demo"), TEXT(""));
    }
}

void AMyGameMode::HandleGift(const FOpenTikEvent& Event)
{
    UE_LOG(LogTemp, Log, TEXT("@%s sent %s x%d"), *Event.Username, *Event.GiftName, (int32)Event.Quantity);
}

void AMyGameMode::HandleAction(const FOpenTikEvent& Event)
{
    if (Event.Action == TEXT("spawn") && Event.Target == TEXT("slime"))
    {
        // spawn (int32)Event.Amount slimes
    }
}
```

### Exposed structs and functions

`FOpenTikEvent` (BlueprintType): `Id`, `Type`, `Source`, `Timestamp`, `Username`, `DisplayName`, `UserId`, `Avatar`, `GiftId`, `GiftName`, `Diamonds`, `Quantity`, `RepeatCount`, `bComboCompleted`, `GroupId`, `Message`, `Count`, `TotalLikes`, `Viewers`, `TotalViewers`, `SubMonth`, `Action`, `Target`, `Amount`, `Text`, `RuleId`, `RuleName`, `Detail`.

`FOpenTikConnectionStatus`: `State`, `Provider`, `Channel`, `RoomId`, `Since`, `Error`, `Reconnects`.

Subsystem functions:

| Function | Description |
| --- | --- |
| `Connect()` | Opens the local WebSocket at `ServerUrl`. |
| `Disconnect()` | Closes the WebSocket. |
| `ConnectChannel(Provider, Channel, RoomId)` | Sends `connect` to the server. |
| `DisconnectChannel()` | Sends `disconnect`. |
| `SendCommand(CommandType, DataJson)` | Raw WS command. |
| `SimulateEvent(EventJson)` | Sends `simulate` with the full event JSON. |
| `SimulateGift(Username, GiftName, Quantity, bComboCompleted)` | Simulates a gift. |
| `SimulateChat(Username, Message)` | Simulates a comment. |
| `SimulateLike(Username, Count)` | Simulates likes. |
| `SimulateFollow(Username)` | Simulates a follower. |
| `IsServerConnected()` | Local WebSocket open? |
| `GetConnectionStatus()` | Last session state. |

### Notes

- The plugin does not reconnect automatically: call `Connect()` again if the server comes up after the game (or handle `OnServerConnectionChanged`/`OnError` to try again).
- `OnGift` and the other events only fire after the local WebSocket is connected and `ConnectChannel` has been sent.
- The `OpenTikLiveBridgeSubsystem.cpp` file includes `WebSocketsModule.h`; if your engine has the WebSockets module disabled, enable it in the `.uproject`/Build.cs.
- The plugin was written for UE 5.x; older versions (UE 4.27) may require API adjustments for `FWebSocketsModule`/delegates.

---

## Differences between plugins

| Feature | Godot | Unity | Unreal |
| --- | --- | --- | --- |
| Auto-connect + automatic reconnect | Yes | Yes | Manual (`Connect()`) |
| Signals/C# events/delegates | Yes | Yes | Yes (BlueprintAssignable + `AddDynamic`) |
| No-code nodes/components | Triggers + ActionManager | `LiveBridgeClient` + UnityEvents | Blueprint subsystem |
| Sending simulations from the plugin | Yes | Yes | Yes |
| Editor window/panel | No (use the web panel) | **OpenTik → Studio** | No (use the web panel) |
| Typed event struct | `Dictionary` | `LiveEvent` | `FOpenTikEvent` |
| Web export | Depends on the browser | Not supported | Not applicable |

## Quick debugging

1. Confirm the server is up: `curl http://127.0.0.1:21213/api/v1/health`.
2. Check whether the local WebSocket connected (Godot: `bridge_connected` signal; Unity: `IsServerConnected`; Unreal: `IsServerConnected()`).
3. Enable simulator mode through the plugin itself or the panel.
4. If events reach the panel but not the game, check that the WS connection was accepted and that the event filter is correct.
5. If actions do not arrive, confirm the rules in the panel and the `combo_completed` field.
