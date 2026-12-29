# OpenTik LiveBridge — Unreal Engine 5

**Languages:** English · [Português (Brasil)](README.pt-BR.md)

C++ plugin (`OpenTikLiveBridge`) that exposes the local OpenTik server as a `UGameInstanceSubsystem` with events and commands for Blueprint and C++.

- Module: `OpenTikLiveBridge` (Runtime, LoadingPhase `Default`).
- Dependencies: `Core`, `CoreUObject`, `Engine`, `WebSockets`, `Json`.
- Main files:
  - `Source/OpenTikLiveBridge/Public/OpenTikTypes.h` — `FOpenTikEvent`, `FOpenTikConnectionStatus`.
  - `Source/OpenTikLiveBridge/Public/OpenTikLiveBridgeSubsystem.h` — subsystem, delegates and functions.
  - `Source/OpenTikLiveBridge/Private/OpenTikLiveBridgeSubsystem.cpp` — WebSocket, JSON parser and routing.
  - `Source/OpenTikLiveBridge/Private/OpenTikLiveBridgeModule.cpp` — module and `LogOpenTik` category.

## Installation

1. Copy `OpenTikLiveBridge/` to `Plugins/OpenTikLiveBridge/` in your UE 5 project.
2. Generate the project files (right-click the `.uproject` → *Generate Visual Studio project files*) and compile.
3. Confirm the module in **Edit → Plugins** (Streaming category) if needed.
4. Run the OpenTik server (`cargo run` at the repository root).

## Blueprint

1. In the `GameMode` (or an actor with access to the Game Instance), use **Get Game Instance → Get Subsystem (OpenTik LiveBridge)**.
2. `BeginPlay`: call **Connect** (opens `ws://127.0.0.1:21213/ws`; the `ServerUrl` property is editable).
3. Bind the events with **Bind Event**:
   - `OnEvent` (any event), `OnGift`, `OnChat`, `OnLike`, `OnFollow`, `OnShare`, `OnSubscribe`, `OnJoin`, `OnViewerCount`, `OnAction`, `OnSystem`;
   - `OnConnectionChanged` (live session state), `OnServerConnectionChanged` (local WebSocket), `OnError`.
4. Call **Connect Channel**:
   - `Provider`: `tiktok`, `simulator` or `relay`;
   - `Channel`: `@usuario` (or link), `simulator` or `ws://...` for relay;
   - `RoomId`: empty for auto-detection.
5. Test with **Simulate Gift**, **Simulate Chat**, **Simulate Like**, **Simulate Follow** or **Send Command** (`disconnect`). E.g.: `Simulate Gift("dev_ue", "Rose", 1, true)`.

`FOpenTikEvent` arrives populated with the fields available for the event type (`GiftName`, `Quantity`, `bComboCompleted`, `Diamonds`, `Message`, `Action`, `Target`, `Amount`, `Text`, `RuleName`...). Missing fields stay empty/zero/false.

## C++

```cpp
#include "OpenTikLiveBridgeSubsystem.h"
#include "OpenTikTypes.h"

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

UFUNCTION()
void AMyGameMode::HandleGift(const FOpenTikEvent& Event)
{
    UE_LOG(LogTemp, Log, TEXT("@%s enviou %s x%d"), *Event.Username, *Event.GiftName, (int32)Event.Quantity);
}

UFUNCTION()
void AMyGameMode::HandleAction(const FOpenTikEvent& Event)
{
    if (Event.Action == TEXT("spawn") && Event.Target == TEXT("slime"))
    {
        // spawn (int32)Event.Amount slimes
    }
    else if (Event.Action == TEXT("heal"))
    {
        // heal Event.Amount
    }
}
```

> Handlers bound with `AddDynamic` must be `UFUNCTION()`.

### Subsystem reference

| Member | Description |
| --- | --- |
| `ServerUrl` | Local WebSocket URL (default `ws://127.0.0.1:21213/ws`). |
| `Connect()` / `Disconnect()` | Opens/closes the local WebSocket. |
| `ConnectChannel(Provider, Channel, RoomId)` | Sends `connect` to the server. |
| `DisconnectChannel()` | Sends `disconnect`. |
| `SendCommand(CommandType, DataJson)` | Raw WS command. |
| `SimulateEvent(EventJson)` | Sends a full JSON event to the simulator. |
| `SimulateGift(Username, GiftName, Quantity, bComboCompleted)` | Test gift. |
| `SimulateChat(Username, Message)` | Test chat. |
| `SimulateLike(Username, Count)` | Test likes. |
| `SimulateFollow(Username)` | Test follower. |
| `IsServerConnected()` | Local WebSocket open? |
| `GetConnectionStatus()` | Last `FOpenTikConnectionStatus`. |
| Delegates | `OnEvent`, `OnGift`, `OnChat`, `OnLike`, `OnFollow`, `OnShare`, `OnSubscribe`, `OnJoin`, `OnViewerCount`, `OnAction`, `OnSystem`, `OnConnectionChanged`, `OnServerConnectionChanged`, `OnError`. |

## Notes and limitations

- **No automatic reconnect:** call `Connect()` again if the server starts after the game (handle `OnServerConnectionChanged`/`OnError`).
- The plugin targets UE 5.x and **was not compiled in this environment** (Unreal not installed). If your engine reports a signature mismatch in `OnConnectionError`/`OnClosed`, adjust the `HandleConnectionError`/`HandleClosed` methods in the `.cpp` for your version.
- Events and actions are delivered on the game thread (WebSockets module callbacks).
- Rule configuration, ranking and the music player live in the web panel/API; the plugin focuses on consuming events and sending commands/simulations.
- The local WebSocket does not use TLS (`ws://`).
