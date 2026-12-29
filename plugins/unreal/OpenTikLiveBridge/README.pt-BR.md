# OpenTik LiveBridge — Unreal Engine 5

**Idiomas:** [English](README.md) · Português (Brasil)

Plugin C++ (`OpenTikLiveBridge`) que expõe o servidor local OpenTik como um `UGameInstanceSubsystem` com eventos e comandos para Blueprint e C++.

- Módulo: `OpenTikLiveBridge` (Runtime, LoadingPhase `Default`).
- Dependências: `Core`, `CoreUObject`, `Engine`, `WebSockets`, `Json`.
- Arquivos principais:
  - `Source/OpenTikLiveBridge/Public/OpenTikTypes.h` — `FOpenTikEvent`, `FOpenTikConnectionStatus`.
  - `Source/OpenTikLiveBridge/Public/OpenTikLiveBridgeSubsystem.h` — subsystem, delegates e funções.
  - `Source/OpenTikLiveBridge/Private/OpenTikLiveBridgeSubsystem.cpp` — WebSocket, parser JSON e roteamento.
  - `Source/OpenTikLiveBridge/Private/OpenTikLiveBridgeModule.cpp` — módulo e categoria `LogOpenTik`.

## Instalação

1. Copie `OpenTikLiveBridge/` para `Plugins/OpenTikLiveBridge/` no seu projeto UE 5.
2. Gere os arquivos de projeto (clique direito no `.uproject` → *Generate Visual Studio project files*) e compile.
3. Confirme o módulo em **Edit → Plugins** (categoria Streaming) se necessário.
4. Rode o servidor OpenTik (`cargo run` na raiz do repositório).

## Blueprint

1. No `GameMode` (ou ator com acesso ao Game Instance), use **Get Game Instance → Get Subsystem (OpenTik LiveBridge)**.
2. `BeginPlay`: chame **Connect** (abre `ws://127.0.0.1:21213/ws`; a propriedade `ServerUrl` é editável).
3. Ligue os eventos com **Bind Event**:
   - `OnEvent` (qualquer evento), `OnGift`, `OnChat`, `OnLike`, `OnFollow`, `OnShare`, `OnSubscribe`, `OnJoin`, `OnViewerCount`, `OnAction`, `OnSystem`;
   - `OnConnectionChanged` (estado da sessão da live), `OnServerConnectionChanged` (WebSocket local), `OnError`.
4. Chame **Connect Channel**:
   - `Provider`: `tiktok`, `simulator` ou `relay`;
   - `Channel`: `@usuario` (ou link), `simulator` ou `ws://...` para relay;
   - `RoomId`: vazio para detecção automática.
5. Teste com **Simulate Gift**, **Simulate Chat**, **Simulate Like**, **Simulate Follow** ou **Send Command** (`disconnect`). Ex.: `Simulate Gift("dev_ue", "Rose", 1, true)`.

O `FOpenTikEvent` chega preenchido com os campos disponíveis no tipo do evento (`GiftName`, `Quantity`, `bComboCompleted`, `Diamonds`, `Message`, `Action`, `Target`, `Amount`, `Text`, `RuleName`...). Campos ausentes ficam vazios/zero/false.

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
        // invocar (int32)Event.Amount slimes
    }
    else if (Event.Action == TEXT("heal"))
    {
        // curar Event.Amount
    }
}
```

> Os handlers ligados com `AddDynamic` precisam ser `UFUNCTION()`.

### Referência do subsystem

| Membro | Descrição |
| --- | --- |
| `ServerUrl` | URL do WebSocket local (padrão `ws://127.0.0.1:21213/ws`). |
| `Connect()` / `Disconnect()` | Abre/fecha o WebSocket local. |
| `ConnectChannel(Provider, Channel, RoomId)` | Envia `connect` ao servidor. |
| `DisconnectChannel()` | Envia `disconnect`. |
| `SendCommand(CommandType, DataJson)` | Comando WS bruto. |
| `SimulateEvent(EventJson)` | Envia evento JSON completo ao simulador. |
| `SimulateGift(Username, GiftName, Quantity, bComboCompleted)` | Presente de teste. |
| `SimulateChat(Username, Message)` | Chat de teste. |
| `SimulateLike(Username, Count)` | Curtidas de teste. |
| `SimulateFollow(Username)` | Seguidor de teste. |
| `IsServerConnected()` | WebSocket local aberto? |
| `GetConnectionStatus()` | Último `FOpenTikConnectionStatus`. |
| Delegates | `OnEvent`, `OnGift`, `OnChat`, `OnLike`, `OnFollow`, `OnShare`, `OnSubscribe`, `OnJoin`, `OnViewerCount`, `OnAction`, `OnSystem`, `OnConnectionChanged`, `OnServerConnectionChanged`, `OnError`. |

## Observações e limitações

- **Reconexão automática não incluída:** chame `Connect()` de novo se o servidor subir após o jogo (trate `OnServerConnectionChanged`/`OnError`).
- O plugin foi escrito para UE 5.x e **não foi compilado neste ambiente** (Unreal não instalado). Se o seu engine reportar divergência de assinatura em `OnConnectionError`/`OnClosed`, ajuste os métodos `HandleConnectionError`/`HandleClosed` no `.cpp` conforme a versão.
- Eventos e ações são entregues na thread de jogo (callbacks do módulo WebSockets).
- Configuração de regras, ranking e player de música ficam no painel web/API; o plugin foca em consumir eventos e enviar comandos/simulações.
- O WebSocket local não usa TLS (`ws://`).
