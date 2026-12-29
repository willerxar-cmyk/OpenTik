# OpenTik LiveBridge — Unity

**Languages:** English · [Português (Brasil)](README.pt-BR.md)

UPM package (`com.opentik.livebridge`) that connects Unity games to the local OpenTik server in real time, with no external dependencies.

- Requires **Unity 2021.3+** (C# 9).
- Platforms: Windows, macOS, Linux, Android and iOS. **WebGL is not supported** (`ClientWebSocket`).
- Core: `Runtime/LiveBridgeClient.cs`, `Runtime/LiveEvent.cs`, `Runtime/JsonEnvelope.cs`.

## Installation

**Package Manager → + → Add package from disk…** and select this folder's `package.json`.

Alternatives:

- Copy the `com.opentik.livebridge` folder to `Packages/com.opentik.livebridge` in your project.
- Git URL (UPM): point to the repository with `?path=/plugins/unity/com.opentik.livebridge`.

Import the **Basic** sample through the Package Manager (or copy `Samples~/Basic/LiveBridgeSample.cs` to `Assets/`).

## Quick start

1. Create a GameObject `OpenTik` and add **Live Bridge Client** (`OpenTik.LiveBridge.LiveBridgeClient`).
2. Leave `Server Url` as `ws://127.0.0.1:21213/ws`, with `Connect On Start` and `Auto Reconnect` checked.
3. Run the OpenTik server (`cargo run` at the repository root) and press Play.
4. Subscribe to events in any script:

```csharp
using OpenTik.LiveBridge;
using UnityEngine;

public class MinhaLive : MonoBehaviour
{
    public LiveBridgeClient client;

    void Start()
    {
        client.GiftReceived += e =>
        {
            if (e.gift_name == "Rose" && e.combo_completed)
                Debug.Log($"@{e.username} enviou {e.quantity} rosas");
        };
        client.ChatReceived += e => { if (e.message == "!fire") CastFireball(); };
        client.FollowReceived += e => SpawnNpc(e.username);
        client.ActionReceived += e =>
        {
            switch (e.action)
            {
                case "spawn": Debug.Log($"Spawn {e.target} x{e.amount}"); break;
                case "heal":  Debug.Log($"Cura +{e.amount}"); break;
                case "command": Debug.Log($"Comando {e.target}"); break;
            }
        };
        client.OnServerConnectionChanged += connected => Debug.Log("OpenTik WS: " + connected);
        client.ConnectChannel("tiktok", "@daybelow_live"); // or "simulator", "unity-demo"
    }
}
```

### Inspector (UnityEvents)

In addition to the C# events, the component exposes `onAnyEvent`, `onGift`, `onChat`, `onAction` (`UnityEvent<LiveEvent>`) and `onConnectionState` (`UnityEvent<string>`) for wiring directly in the Inspector, with no code.

### `LiveBridgeClient` API

| Member | Description |
| --- | --- |
| `Connect()` / `Disconnect()` | Opens/closes the local WebSocket. |
| `ConnectChannel(provider, channel, roomId = null)` | Connects the server to the live stream (`tiktok`, `simulator` or `relay`). |
| `DisconnectChannel()` | Ends the active session. |
| `SimulateGift(username, giftName, quantity = 1, comboCompleted = true)` | Sends a test gift. |
| `SimulateChat(username, message)` | Sends a test chat message. |
| `SimulateLike(username, count = 100)` | Sends test likes. |
| `SimulateFollow(username)` | Sends a test follower. |
| `SendSimulate(eventJson)` | Sends a full JSON event to the simulator. |
| `SendCommand(type, dataJson)` | Raw WS command. |
| `IsServerConnected` / `LastConnection` | Local WebSocket state / last session. |
| Events | `EventReceived`, `GiftReceived`, `ChatReceived`, `LikeReceived`, `FollowReceived`, `ShareReceived`, `SubscribeReceived`, `JoinReceived`, `ViewerCountReceived`, `ActionReceived`, `SystemReceived`, `ConnectionChanged`, `ServerConnectionChanged`, `ErrorReceived`. |

### Types

`LiveEvent` mirrors OpenTik's JSON in snake_case: `type`, `source`, `timestamp`, `username`, `display_name`, `user_id`, `avatar`, `gift_id`, `gift_name`, `diamonds`, `quantity`, `repeat_count`, `combo_completed`, `group_id`, `message`, `count`, `total_likes`, `viewers`, `total_viewers`, `sub_month`, `action`, `target`, `amount`, `text`, `rule_id`, `rule_name`, `detail`.

`ConnectionStatus`: `state`, `provider`, `channel`, `room_id`, `since`, `error`, `reconnects`.

## Editor — `OpenTik → Studio` menu

Window `Window → OpenTik → Studio` (or the top menu **OpenTik → Studio**):

- Open the full web panel in the browser.
- Check local server health/statistics.
- Connect/disconnect the simulator.
- Simulate a gift (`Rose` etc.), chat `!fire` and +100 likes.

## Package structure

```text
com.opentik.livebridge/
├── package.json
├── Runtime/
│   ├── OpenTik.LiveBridge.Runtime.asmdef
│   ├── LiveBridgeClient.cs
│   ├── LiveEvent.cs
│   └── JsonEnvelope.cs
├── Editor/
│   ├── OpenTik.LiveBridge.Editor.asmdef
│   └── OpenTikWindow.cs
└── Samples~/Basic/
    ├── LiveBridgeSample.cs
    └── README.md
```

## Notes and limitations

- The source code targets Unity 2021.3+ and was not compiled in this environment (Unity not installed); if your project uses an older version, adjust `UnityWebRequest.result`/C# features.
- WebSocket traffic is local (`ws://`); there is no TLS on the local server.
- Events arrive on the main thread (queue drained in `Update`), safe for the Unity API.
- Unity does not send `combo_each` or create rules through the plugin; use the web panel/API to configure rules.
- `Samples~/Basic/LiveBridgeSample.cs` uses keys (`Space`, `1`–`5`) to connect the simulator and fire events.
