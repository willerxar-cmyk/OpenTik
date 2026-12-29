# OpenTik LiveBridge — Unity

**Idiomas:** [English](README.md) · Português (Brasil)

Pacote UPM (`com.opentik.livebridge`) que conecta jogos Unity ao servidor local OpenTik em tempo real, sem dependências externas.

- Requer **Unity 2021.3+** (C# 9).
- Plataformas: Windows, macOS, Linux, Android e iOS. **WebGL não é suportado** (`ClientWebSocket`).
- Núcleo: `Runtime/LiveBridgeClient.cs`, `Runtime/LiveEvent.cs`, `Runtime/JsonEnvelope.cs`.

## Instalação

**Package Manager → + → Add package from disk…** e selecione `package.json` desta pasta.

Alternativas:

- Copie a pasta `com.opentik.livebridge` para `Packages/com.opentik.livebridge` no seu projeto.
- Git URL (UPM): aponte para o repositório com `?path=/plugins/unity/com.opentik.livebridge`.

Importe a amostra **Básico** pelo Package Manager (ou copie `Samples~/Basic/LiveBridgeSample.cs` para `Assets/`).

## Uso rápido

1. Crie um GameObject `OpenTik` e adicione **Live Bridge Client** (`OpenTik.LiveBridge.LiveBridgeClient`).
2. Deixe `Server Url` como `ws://127.0.0.1:21213/ws`, `Connect On Start` e `Auto Reconnect` marcados.
3. Rode o servidor OpenTik (`cargo run` na raiz do repositório) e pressione Play.
4. Assine os eventos em qualquer script:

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
        client.ConnectChannel("tiktok", "@daybelow_live"); // ou "simulator", "unity-demo"
    }
}
```

### Inspector (UnityEvents)

Além dos eventos C#, o componente expõe `onAnyEvent`, `onGift`, `onChat`, `onAction` (`UnityEvent<LiveEvent>`) e `onConnectionState` (`UnityEvent<string>`) para ligar direto no Inspector, sem código.

### API do `LiveBridgeClient`

| Membro | Descrição |
| --- | --- |
| `Connect()` / `Disconnect()` | Abre/fecha o WebSocket local. |
| `ConnectChannel(provider, channel, roomId = null)` | Conecta o servidor à live (`tiktok`, `simulator` ou `relay`). |
| `DisconnectChannel()` | Encerra a sessão ativa. |
| `SimulateGift(username, giftName, quantity = 1, comboCompleted = true)` | Envia presente de teste. |
| `SimulateChat(username, message)` | Envia chat de teste. |
| `SimulateLike(username, count = 100)` | Envia curtidas de teste. |
| `SimulateFollow(username)` | Envia seguidor de teste. |
| `SendSimulate(eventJson)` | Envia um evento JSON completo ao simulador. |
| `SendCommand(type, dataJson)` | Comando WS bruto. |
| `IsServerConnected` / `LastConnection` | Estado do WebSocket local / última sessão. |
| Eventos | `EventReceived`, `GiftReceived`, `ChatReceived`, `LikeReceived`, `FollowReceived`, `ShareReceived`, `SubscribeReceived`, `JoinReceived`, `ViewerCountReceived`, `ActionReceived`, `SystemReceived`, `ConnectionChanged`, `ServerConnectionChanged`, `ErrorReceived`. |

### Tipos

`LiveEvent` espelha o JSON do OpenTik em snake_case: `type`, `source`, `timestamp`, `username`, `display_name`, `user_id`, `avatar`, `gift_id`, `gift_name`, `diamonds`, `quantity`, `repeat_count`, `combo_completed`, `group_id`, `message`, `count`, `total_likes`, `viewers`, `total_viewers`, `sub_month`, `action`, `target`, `amount`, `text`, `rule_id`, `rule_name`, `detail`.

`ConnectionStatus`: `state`, `provider`, `channel`, `room_id`, `since`, `error`, `reconnects`.

## Editor — menu `OpenTik → Studio`

Janela `Window → OpenTik → Studio` (ou menu superior **OpenTik → Studio**):

- Abrir o painel web completo no navegador.
- Verificar saúde/estatísticas do servidor local.
- Conectar/desconectar o simulador.
- Simular presente (`Rose` etc.), chat `!fire` e +100 curtidas.

## Estrutura do pacote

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

## Observações e limitações

- O código-fonte foi escrito para Unity 2021.3+ e não foi compilado neste ambiente (Unity não instalado); se o seu projeto usar uma versão mais antiga, ajuste `UnityWebRequest.result`/recursos de C#.
- O tráfego WebSocket é local (`ws://`); não há TLS no servidor local.
- Eventos chegam na thread principal (fila drenada no `Update`), seguros para a API do Unity.
- O Unity não envia `combo_each` nem criação de regras pelo plugin; use o painel web/API para configurar regras.
- `Samples~/Basic/LiveBridgeSample.cs` usa teclas (`Espaço`, `1`–`5`) para conectar o simulador e disparar eventos.
