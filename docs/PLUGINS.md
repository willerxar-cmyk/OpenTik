# Plugins: Godot 4, Unity e Unreal Engine 5

Os três plugins são clientes finos do WebSocket local do OpenTik. Eles **não** acessam o TikTok diretamente, **não** executam regras e **não** precisam de Rust no projeto do jogo. Basta o servidor OpenTik rodando (`cargo run`) na mesma máquina.

```text
Jogo (Godot/Unity/Unreal) ──WebSocket──► ws://127.0.0.1:21213/ws ──► OpenTik (Rust)
```

> **Importante:** o núcleo Rust foi compilado e testado neste repositório. Os plugins foram escritos para as APIs estáveis de cada engine, mas **não foram compilados/executados nos editores** neste ambiente (Godot, Unity e Unreal não estavam instalados). Trate-os como integração de referência pronta para uso, sujeita a ajustes menores de versão da engine.

## Contrato comum

| Mensagem WS | Efeito no plugin |
| --- | --- |
| `hello` | Sincroniza status de conexão (e regras/música no Godot). |
| `event` (`gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join`, `viewer_count`, `action`, `system`) | Dispara o signal/evento/delegate correspondente. |
| `status` | Atualiza o estado da conexão da live (provider, canal, erro). |
| `ack` com `ok: false` | Reporta erro (ex.: comando inválido). |

O campo `combo_completed` só existe em `gift`; nos demais eventos ele fica no valor padrão (`false`). Sempre verifique o `type` antes de ler campos específicos.

---

## Godot 4

### Instalação

1. Copie `plugins/godot/addons/opentik/` para `res://addons/opentik/` do seu projeto.
2. Abra **Project → Project Settings → Plugins**, ative **OpenTik LiveBridge**.
3. O plugin registra o autoload `OpenTik` (`res://addons/opentik/livebridge.gd`). Se preferir configurar manualmente, adicione o script como autoload com o nome `OpenTik` em **Project Settings → Globals → Autoload**.
4. Rode o servidor OpenTik (`cargo run`) e execute a cena. O autoload conecta em `ws://127.0.0.1:21213/ws` e reconecta sozinho.

### API — autoload `OpenTik`

```gdscript
# Propriedades exportadas (no autoload, ajuste no script ou pelo código)
OpenTik.server_url = "ws://127.0.0.1:21213/ws"
OpenTik.auto_reconnect = true
OpenTik.reconnect_interval = 2.0
OpenTik.log_events = false

# Métodos
OpenTik.connect_channel("tiktok", "@daybelow_live")          # provider: tiktok | simulator | relay
OpenTik.connect_channel("tiktok", "@daybelow_live", "1234")  # room_id opcional
OpenTik.connect_channel("simulator", "godot-teste")
OpenTik.connect_channel("relay", "ws://127.0.0.1:9000")
OpenTik.disconnect_channel()
OpenTik.simulate({"type": "gift", "username": "dev", "gift_name": "Rose", "quantity": 1})
OpenTik.is_server_connected()   # WebSocket local aberto?
OpenTik.get_connection()        # Dictionary com state, provider, channel, room_id...
```

### Signals

| Signal | Quando |
| --- | --- |
| `bridge_connected` / `bridge_disconnected` | WebSocket local abriu/fechou (com reconexão automática). |
| `connection_status_changed(connection: Dictionary)` | Estado da sessão da live mudou. |
| `event_received(event: Dictionary)` | Qualquer evento normalizado. |
| `gift_received`, `chat_received`, `like_received`, `follow_received`, `share_received`, `subscribe_received`, `join_received`, `viewer_count_received` | Evento do tipo correspondente. |
| `action_received(event: Dictionary)` | Ação disparada por regra (`spawn`, `heal`, `command`...). |
| `system_received(event: Dictionary)` | Mensagens de sistema (conexão, erros, fim de live). |
| `rules_updated(rules: Array)` / `music_updated(music: Dictionary)` | Recebidos no `hello` e em atualizações. |
| `server_error(message: String)` | Comando inválido ou rejeitado pelo servidor. |

### Exemplo

```gdscript
extends Node3D

func _ready() -> void:
    OpenTik.gift_received.connect(_on_gift)
    OpenTik.chat_received.connect(_on_chat)
    OpenTik.follow_received.connect(_on_follow)
    OpenTik.action_received.connect(_on_action)
    OpenTik.connect_channel("tiktok", "@daybelow_live")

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

### Nós sem código

Adicione os scripts como nós na cena (todos em `addons/opentik/triggers/` e `live_action_manager.gd`):

| Nó (`class_name`) | Exportados | Sinal |
| --- | --- | --- |
| `OpenTikGiftTrigger` | `enabled`, `gift_name` (`|` alternativas), `min_quantity`, `combo_completed_only`, `username_filter` | `triggered(event)` |
| `OpenTikChatTrigger` | `enabled`, `command` (`!fire`, `!fire*`, `!a|!b`), `username_filter` | `triggered(event)` |
| `OpenTikLikeTrigger` | `enabled`, `milestone` (padrão 100) | `triggered(event)` |
| `OpenTikFollowTrigger` | `enabled` | `triggered(event)` |
| `OpenTikActionTrigger` | `enabled`, `action_filter` (`spawn|heal`), `target_filter` (`slime|void_dragon`) | `triggered(event)` |
| `OpenTikActionManager` | `target_path`, `method_name` (padrão `on_live_action`), `action_filter` | `forwarded(event)` + chama o método no alvo |

Exemplo: arraste `OpenTikActionTrigger` para a cena, configure `action_filter = "spawn"` e `target_filter = "slime"`, conecte `triggered` a um método do seu script que instancia a cena do slime. O `OpenTikActionManager` chama automaticamente `func on_live_action(event: Dictionary)` no nó de `target_path` para todas as ações (ou filtradas).

### Observações

- Requer Godot 4.x com WebSocketPeer nativo (desktop e mobile; web export depende de WebSocket do navegador).
- `@tool` é usado apenas no `plugin.gd`; os triggers não executam no editor.
- Exemplo executável em `examples/godot/` (inclui cópia do addon).

---

## Unity

### Instalação

1. Abra **Window → Package Manager → + → Add package from disk…** e selecione `plugins/unity/com.opentik.livebridge/package.json`.
   - Alternativa: copie a pasta para `Packages/com.opentik.livebridge` (embedded) ou instale via git URL apontando para `?path=/plugins/unity/com.opentik.livebridge`.
2. O pacote contém:
   - `Runtime/OpenTik.LiveBridge.Runtime.asmdef` — `LiveBridgeClient`, `LiveEvent`, `JsonEnvelope`, modelos.
   - `Editor/OpenTik.LiveBridge.Editor.asmdef` — janela **OpenTik → Studio**.
   - `Samples~/Basic` — `LiveBridgeSample.cs` (importe pelo Package Manager ou copie para `Assets/`).
3. Compatível com Unity 2021.3+ (C# 9), desktop e mobile. Não usa pacotes externos nem Newtonsoft.

### `LiveBridgeClient` (MonoBehaviour)

Adicione o componente a um GameObject. Campos no Inspector:

| Campo | Padrão | Descrição |
| --- | --- | --- |
| `Server Url` | `ws://127.0.0.1:21213/ws` | WebSocket local do OpenTik. |
| `Connect On Start` | `true` | Conecta ao iniciar. |
| `Auto Reconnect` | `true` | Reconecta após queda (com `Reconnect Delay`). |
| `Reconnect Delay` | `2` | Segundos entre tentativas. |
| `onAnyEvent`, `onGift`, `onChat`, `onAction` | vazio | `UnityEvent<LiveEvent>` para ligar no Inspector. |
| `onConnectionState` | vazio | `UnityEvent<string>` com o estado (`connected`, `error`...). |

Eventos C#:

```csharp
client.EventReceived += (LiveEvent e) => { }; // tudo
client.GiftReceived += ...; client.ChatReceived += ...; client.LikeReceived += ...;
client.FollowReceived += ...; client.ShareReceived += ...; client.SubscribeReceived += ...;
client.JoinReceived += ...; client.ViewerCountReceived += ...;
client.ActionReceived += ...; client.SystemReceived += ...;
client.ConnectionChanged += (ConnectionStatus s) => { }; // estado da sessão
client.ServerConnectionChanged += (bool connected) => { }; // WebSocket local
client.ErrorReceived += (string message) => { };
```

Métodos:

```csharp
client.Connect();
client.Disconnect();
client.ConnectChannel("tiktok", "@daybelow_live");           // roomId opcional: 3º parâmetro
client.ConnectChannel("simulator", "unity-demo");
client.ConnectChannel("relay", "ws://127.0.0.1:9000");
client.DisconnectChannel();
client.SimulateGift("dev_unity", "Rose", 1, true);            // comboCompleted opcional
client.SimulateChat("dev_unity", "!fire");
client.SimulateLike("dev_unity", 100);
client.SimulateFollow("dev_unity");
client.SendSimulate("{\"type\":\"viewer_count\",\"viewers\":1284,\"total_viewers\":5000}");
client.SendCommand("disconnect", "{}");
client.IsServerConnected; client.LastConnection;
```

Exemplo completo em `Samples~/Basic/LiveBridgeSample.cs`:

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

    void OnGift(LiveEvent e) => Debug.Log($"{e.username} enviou {e.gift_name} x{e.quantity} (combo={e.combo_completed})");

    void OnAction(LiveEvent e)
    {
        switch (e.action)
        {
            case "spawn": Debug.Log($"Spawn {e.target} x{e.amount}"); break;
            case "heal":  Debug.Log($"Cura +{e.amount}"); break;
            case "command": Debug.Log($"Comando {e.target}"); break;
        }
    }
}
```

### Janela do editor — **OpenTik → Studio**

- Abrir painel web no navegador (`http://127.0.0.1:21213`).
- Verificar status do servidor.
- Conectar/desconectar o simulador.
- Enviar presente, `!fire` e +100 curtidas sem código.

### Observações

- `ClientWebSocket` funciona em Windows/macOS/Linux, Android e iOS com IL2CPP/Mono; **WebGL não é suportado** (o navegador não expõe `ClientWebSocket`).
- As mensagens são processadas na thread principal via fila concorrente drenada no `Update`; os eventos só são disparados na thread principal, seguros para `UnityEngine`.
- `LiveEvent` usa os nomes de campo do JSON em snake_case; use `e.combo_completed`, `e.gift_name`, `e.total_likes`, etc.
- O parser `JsonEnvelope` separa `type` e `data` sem dependências e converte cada payload com `JsonUtility`.

---

## Unreal Engine 5

### Instalação

1. Copie `plugins/unreal/OpenTikLiveBridge/` para `Plugins/OpenTikLiveBridge/` do seu projeto (ou para a pasta `Plugins` do engine).
2. Gere os arquivos de projeto (clique direito no `.uproject` → *Generate Visual Studio project files*) e compile o módulo `OpenTikLiveBridge`.
3. Dependências do módulo (já em `OpenTikLiveBridge.Build.cs`): `Core`, `CoreUObject`, `Engine`, `WebSockets`, `Json`.
4. O plugin adiciona a `GameInstanceSubsystem` **`UOpenTikLiveBridgeSubsystem`**.

### Blueprint

1. No Blueprint do seu `GameMode` (ou qualquer ator com acesso ao Game Instance), chame **Get Game Instance → Get Subsystem (OpenTik LiveBridge)**.
2. Chame **Connect** no `BeginPlay` (o WebSocket local conecta em `ws://127.0.0.1:21213/ws`; a propriedade `ServerUrl` pode ser alterada).
3. Use **Bind Event** nos delegates:
   - `OnEvent` (tudo), `OnGift`, `OnChat`, `OnLike`, `OnFollow`, `OnShare`, `OnSubscribe`, `OnJoin`, `OnViewerCount`, `OnAction`, `OnSystem`;
   - `OnConnectionChanged` (estado da sessão), `OnServerConnectionChanged` (WebSocket local), `OnError`.
4. Chame **Connect Channel** com `Provider` (`tiktok`, `simulator`, `relay`), `Channel` (`@usuario`, `simulator` ou `ws://...`) e `RoomId` (pode ser vazio).
5. Para testar: **Simulate Gift**, **Simulate Chat**, **Simulate Like**, **Simulate Follow** ou **Send Command** (`disconnect`, `simulate`...).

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
    UE_LOG(LogTemp, Log, TEXT("@%s enviou %s x%d"), *Event.Username, *Event.GiftName, (int32)Event.Quantity);
}

void AMyGameMode::HandleAction(const FOpenTikEvent& Event)
{
    if (Event.Action == TEXT("spawn") && Event.Target == TEXT("slime"))
    {
        // spawnar (int32)Event.Amount slimes
    }
}
```

### Structs e funções expostas

`FOpenTikEvent` (BlueprintType): `Id`, `Type`, `Source`, `Timestamp`, `Username`, `DisplayName`, `UserId`, `Avatar`, `GiftId`, `GiftName`, `Diamonds`, `Quantity`, `RepeatCount`, `bComboCompleted`, `GroupId`, `Message`, `Count`, `TotalLikes`, `Viewers`, `TotalViewers`, `SubMonth`, `Action`, `Target`, `Amount`, `Text`, `RuleId`, `RuleName`, `Detail`.

`FOpenTikConnectionStatus`: `State`, `Provider`, `Channel`, `RoomId`, `Since`, `Error`, `Reconnects`.

Funções do subsystem:

| Função | Descrição |
| --- | --- |
| `Connect()` | Abre o WebSocket local em `ServerUrl`. |
| `Disconnect()` | Fecha o WebSocket. |
| `ConnectChannel(Provider, Channel, RoomId)` | Envia `connect` ao servidor. |
| `DisconnectChannel()` | Envia `disconnect`. |
| `SendCommand(CommandType, DataJson)` | Comando WS bruto. |
| `SimulateEvent(EventJson)` | Envia `simulate` com JSON completo do evento. |
| `SimulateGift(Username, GiftName, Quantity, bComboCompleted)` | Simula presente. |
| `SimulateChat(Username, Message)` | Simula comentário. |
| `SimulateLike(Username, Count)` | Simula curtidas. |
| `SimulateFollow(Username)` | Simula seguidor. |
| `IsServerConnected()` | WebSocket local aberto? |
| `GetConnectionStatus()` | Último estado da sessão. |

### Observações

- O plugin não reconecta automaticamente: chame `Connect()` novamente se o servidor subir depois do jogo (ou trate `OnServerConnectionChanged`/`OnError` para tentar de novo).
- `OnGift` e demais eventos só disparam depois que o WebSocket local estiver conectado e `ConnectChannel` tiver sido enviado.
- O arquivo `OpenTikLiveBridgeSubsystem.cpp` inclui `WebSocketsModule.h`; se o seu engine tiver o módulo WebSockets desabilitado, ative-o no `.uproject`/Build.cs.
- O plugin foi escrito para UE 5.x; versões antigas (UE 4.27) podem exigir ajustes de API de `FWebSocketsModule`/delegates.

---

## Diferenças entre plugins

| Recurso | Godot | Unity | Unreal |
| --- | --- | --- | --- |
| Autoconexão + reconexão automática | Sim | Sim | Manual (`Connect()`) |
| Signals/eventos C#/delegates | Sim | Sim | Sim (BlueprintAssignable + `AddDynamic`) |
| Nós/componentes sem código | Triggers + ActionManager | `LiveBridgeClient` + UnityEvents | Blueprint subsystem |
| Envio de simulação pelo plugin | Sim | Sim | Sim |
| Janela/painel no editor | Não (use o painel web) | **OpenTik → Studio** | Não (use o painel web) |
| Struct de evento tipada | `Dictionary` | `LiveEvent` | `FOpenTikEvent` |
| Web export | Depende do navegador | Não suportado | Não aplicável |

## Depuração rápida

1. Confirme que o servidor está de pé: `curl http://127.0.0.1:21213/api/v1/health`.
2. Veja se o WebSocket local conectou (no Godot: sinal `bridge_connected`; Unity: `IsServerConnected`; Unreal: `IsServerConnected()`).
3. Ative o modo simulador pelo próprio plugin ou pelo painel.
4. Se eventos chegarem ao painel mas não ao jogo, verifique se a conexão WS foi aceita e se o filtro de evento está correto.
5. Se ações não chegarem, confirme as regras no painel e o campo `combo_completed`.
