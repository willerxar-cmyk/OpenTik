# OpenTik

**OpenTik é um motor open source de interação em tempo real entre lives e jogos.**  
Um único binário Rust abre uma API local (REST + WebSocket + SSE), um painel de controle completo e um player de música nativo. Plugins para **Godot 4**, **Unity** e **Unreal Engine 5** conectam-se direto ao WebSocket local e transformam presentes, comentários, curtidas, seguidores, compartilhamentos e inscrições em eventos e ações dentro do jogo — sem Electron, sem TikFinity, sem navegador obrigatório.

> **Licença:** uso, cópia, estudo, clonagem e distribuição gratuitos; **venda do software e réplicas para venda são proibidas**. Leia [`LICENSE`](LICENSE).

---

## Sumário

- [O que é](#o-que-é)
- [Comparação com TikFinity](#comparação-com-tikfinity)
- [Arquitetura](#arquitetura)
- [Funcionalidades](#funcionalidades)
- [Começando](#começando)
- [Integração em poucas linhas](#integração-em-poucas-linhas)
- [Eventos e ações](#eventos-e-ações)
- [Player de música](#player-de-música)
- [Conexão com o TikTok LIVE](#conexão-com-o-tiktok-live)
- [Segurança, desempenho e privacidade](#segurança-desempenho-e-privacidade)
- [Estado de verificação](#estado-de-verificação)
- [Estrutura do repositório](#estrutura-do-repositório)
- [Documentação](#documentação)
- [Licença e contribuição](#licença-e-contribuição)

---

## O que é

O OpenTik recebe interações de uma live, normaliza tudo em um único formato JSON e distribui os eventos em tempo real para qualquer cliente local. Regras configuráveis transformam esses eventos em **ações** (`spawn`, `heal`, `damage`, `give_coins`, `command`, `overlay`, `sound`, `chat_reply`, `custom`) que os plugins dos engines executam no jogo.

O projeto nasce como uma alternativa integrada ao TikFinity:

- **Núcleo em Rust** (`opentik`): transporte, provedores, motor de regras, catálogo de presentes, plateia, estatísticas, persistência, API e player de música.
- **API local em tempo real**: `http://127.0.0.1:21213/api/v1`, `ws://127.0.0.1:21213/ws` e SSE em `/api/v1/stream`.
- **OpenTik Studio (web)**: painel embutido no binário, sem build de front-end, com dashboard, monitor de eventos, editor de regras, simulador, presentes, ranking de espectadores, música e configurações.
- **OpenTik Studio (nativo, opcional)**: janela em Rust puro com `eframe/egui` + player `rodio`, ativada com `--features desktop -- --studio`.
- **Plugins oficiais**: addon Godot 4 (autoload + nós de gatilho), pacote Unity (UPM, C# sem dependências) e plugin Unreal (subsystem C++ com delegates para Blueprint).
- **Simulador integrado**: testa presentes, combos, chat, curtidas, seguidores e plateia sem abrir uma live nem gastar moedas.
- **Player de música local**: toca MP3/WAV/FLAC/OGG na máquina do streamer, com playlist, volume, pausa e avanço automático — visível para o streamer e invisível no TikTok.

O nome **LiveBridge** aparece na documentação e nos plugins como o subsistema de ponte entre a live e o jogo; o projeto e o binário chamam-se **OpenTik**.

---

## Comparação com TikFinity

| Funcionalidade | TikFinity | OpenTik |
| --- | --- | --- |
| Eventos TikTok LIVE | Sim | Sim (protocolo Webcast direto com assinante configurável ou relay) |
| Presentes, chat, curtidas, seguidores, shares, inscrições | Sim | Sim |
| Simulador de eventos | Sim | Sim, com combo, cooldown e milestones de curtidas |
| Alertas / TTS / overlays OBS | Sim | Overlays e OBS no roadmap; ações `overlay`/`sound` já saem no barramento |
| Integração nativa com engines | Via integração externa | Sim: Godot 4, Unity e Unreal |
| Núcleo em Rust com API local própria | Não | Sim (REST + WebSocket + SSE) |
| Editor de regras visual | Não | Editor de regras no painel web (cards/modal); grafo visual no roadmap |
| Player de música local invisível na live | Não verificado | Sim, nativo em Rust (`rodio`) |
| Código-fonte sob seu controle | Não | Sim |
| Dependência de Electron / TikFinity | Sim | Não |
| Preço | Freemium | Gratuito; venda e réplicas para venda proibidas |

---

## Arquitetura

```mermaid
flowchart LR
    subgraph Fontes["Fontes de eventos"]
        TK["TikTok LIVE\nWebcast / Protobuf"]
        RL["Relay WebSocket\n(OpenTik ou TikFinity JSON)"]
        SM["Simulador\n(painel / API / CLI)"]
    end

    subgraph Core["OpenTik Core — Rust"]
        PR["Provedores\n(TikTok · Relay · Simulator)"]
        EV["Normalizador de eventos\n+ deduplicação + combos"]
        RE["Motor de regras\nfiltros · cooldown · likes"]
        ST["Estado\nstats · plateia · presentes"]
        MU["Player de música\nrodio"]
        API["API local\nREST · WebSocket · SSE"]
        WEB["Painel web embutido"]
    end

    subgraph Engines["Engines e aplicações"]
        GD["Godot 4\naddon OpenTik"]
        UN["Unity\nUPM package"]
        UE["Unreal Engine 5\nsubsystem C++/Blueprint"]
        OUT["Overlays / OBS / bots\n(qualquer cliente WS)"]
    end

    TK --> PR
    RL --> PR
    SM --> EV
    PR --> EV
    EV --> ST
    EV --> RE
    RE -- "eventos action" --> API
    EV -- "eventos normalizados" --> API
    ST --> API
    MU --> API
    WEB <--> API
    API <--> GD
    API <--> UN
    API <--> UE
    API <--> OUT
```

**Fluxo de um presente:**

1. O provedor recebe a mensagem (Webcast decodificado com Protobuf/gzip, relay JSON ou simulador).
2. O evento é normalizado (`type: "gift"`, usuário, presente, diamantes, quantidade, `combo_completed`).
3. O motor atualiza estatísticas, catálogo de presentes e plateia; eventos duplicados são descartados.
4. As regras habilitadas são avaliadas (filtro de presente, quantidade mínima, combo, cooldown, marco de curtidas).
5. Cada ação casada vira um evento `type: "action"` e é transmitida pelo WebSocket/SSE para todos os clientes.
6. O plugin do engine recebe `gift_received` e/ou `action_received` e altera o mundo do jogo.

### Stack

| Camada | Tecnologia |
| --- | --- |
| Servidor e regras | Rust, Tokio, Axum 0.8 |
| Transporte em tempo real | WebSocket (`tokio-tungstenite`), SSE, REST |
| Cliente TikTok | WebSocket + Protobuf (`prost`) + gzip (`flate2`) + HTTP (`reqwest`) |
| Player de música | `rodio` (MP3, WAV, FLAC, OGG) |
| Estúdio nativo (opcional) | `eframe` / `egui`, `rfd` |
| Painel web | HTML/CSS/JS sem dependências, embutido no binário |
| Persistência | JSON atômico em `opentik-data/` |
| Plugins | GDScript (Godot 4), C# (Unity 2021.3+), C++ (Unreal Engine 5) |

---

## Funcionalidades

| Módulo | O que já está implementado |
| --- | --- |
| **Conexões** | Provedores `tiktok`, `relay` e `simulator`; reconexão com backoff exponencial; status em tempo real. |
| **Eventos** | Normalização de `gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join`, `viewer_count`, `action` e `system`. |
| **Presentes** | Catálogo dinâmico (presets + descobertos), ID, diamantes, contagem de unidades recebidas. |
| **Combos** | Agrupamento por `repeatEnd`/`repeatCount`; regras disparam ao completar ou a cada tick (`combo_each`). |
| **Regras** | Gatilho, filtro (`Rose | Doughnut`, `!fire*`), quantidade mínima, cooldown por regra, múltiplas ações, ativação/desativação. |
| **Curtidas** | Acúmulo em `total_likes`; regras disparam por marco (ex.: a cada 100) sem retroagir. |
| **Plateia** | Ranking em memória, pontos virtuais (LivePoints), presentes, diamantes, curtidas, comentários, follows. |
| **Simulador** | Presentes com combo, chat, curtidas em lote, seguidor, share, inscrição, entrada e plateia; também via WebSocket. |
| **API** | REST `/api/v1/*`, WebSocket `/ws`, SSE `/api/v1/stream`; comandos `ping`, `simulate`, `connect`, `disconnect` pelo WS. |
| **Painel web** | Dashboard, eventos, regras (criar/editar/excluir/ativar), simulador, presentes, espectadores, música e configurações. |
| **Música** | Playlist persistente, upload multipart (até 200 MB), caminho local, play/pause/próxima/anterior/parar, volume, ativar/desativar, avanço automático. |
| **Estúdio nativo** | Janela `egui` com dashboard, simulador, regras (ativar/excluir), player de música e configurações. Recurso opcional `desktop`. |
| **Persistência** | `config.json`, `rules.json`, `music.json` e uploads em `opentik-data/`. Eventos/chat ficam só em memória (500). |
| **Resiliência** | Fila de broadcast limitada (2.048 mensagens), histórico limitado, deduplicação (4.096 chaves), timeout de handshake, heartbeat Webcast. |

### Roadmap (não implementado)

- Overlays OBS, alertas e TTS integrados.
- Editor visual de regras em grafo (o editor atual é por cards/modal).
- Provedores Twitch e YouTube LIVE.
- Replay determinístico de sessões gravadas.
- Servidor autoritativo multiplayer e economia persistente em banco de dados.
- Benchmarks formais de latência/CPU sob milhares de eventos por segundo.

---

## Começando

### Pré-requisitos

- **Rust 1.85+** (edição 2021). O projeto foi verificado com Rust 1.96.
- Nenhum Node.js, Python ou banco de dados é necessário para rodar.

### Executar

```bash
git clone <url-do-seu-fork> opentik
cd opentik
cargo run --release
```

Saída esperada:

```text
OpenTik 0.1.0
Painel:    http://127.0.0.1:21213
API REST:  http://127.0.0.1:21213/api/v1
WebSocket: ws://127.0.0.1:21213/ws
SSE:       http://127.0.0.1:21213/api/v1/stream
```

Abra **http://127.0.0.1:21213** no navegador. O painel já está conectado ao WebSocket local.

Opções de linha de comando:

```text
opentik [--host 127.0.0.1] [--port 21213] [--data-dir ./opentik-data] [--headless] [--studio]
```

| Opção | Descrição |
| --- | --- |
| `--host <addr>` | Endereço de escuta (padrão `127.0.0.1`; use `0.0.0.0` só em rede confiável). |
| `--port <porta>` | Porta da API/painel (padrão `21213`; `0` escolhe uma porta livre). |
| `--data-dir <pasta>` | Onde ficam configurações, regras, playlist e uploads (padrão `./opentik-data`). |
| `--headless` | Não abre janela nativa (o painel web continua disponível). |
| `--studio` | Abre o estúdio nativo (exige build com `--features desktop`). |
| `--version` / `--help` | Versão e ajuda. |

### Primeiro teste em 30 segundos

1. No painel, escolha o provedor **Simulador** e clique em **Conectar** (ou use o simulador rápido no Dashboard).
2. Clique em **Rose** no simulador rápido. O evento `gift` aparece no monitor e a regra padrão “Rosa → Slime” emite uma ação `spawn slime`.
3. Abra **Regras** e edite ou crie novas automações.
4. Abra **Música**, envie um MP3 e clique em tocar.

Ou direto pela API:

```bash
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate \
  -H "Content-Type: application/json" \
  -d '{"type":"gift","username":"player123","gift_name":"Rose","quantity":5,"combo_completed":true}'
```

Resposta (resumida):

```json
{
  "event": { "type": "gift", "username": "player123", "gift_name": "Rose", "quantity": 5, "combo_completed": true, "diamonds": 1 },
  "actions": [
    { "type": "action", "action": "spawn", "target": "slime", "amount": 1, "rule_name": "Rosa → Slime" },
    { "type": "action", "action": "command", "target": "multiply_enemies", "amount": 2, "rule_name": "Combo 5+ → Multiplicar inimigos" }
  ]
}
```

### Estúdio nativo (opcional)

```bash
cargo run --release --features desktop -- --studio
```

O estúdio nativo sobe o mesmo servidor local em segundo plano e abre uma janela Rust (`eframe/egui`) com dashboard, simulador, regras, player de música (`rodio`) e configurações. O painel web continua acessível na mesma porta para o editor completo de regras e uploads.

### Build de produção

```bash
cargo build --release                       # servidor + painel web
cargo build --release --features desktop    # inclui estúdio nativo
cargo test                                  # 23 testes unitários + 8 de integração
```

O binário fica em `target/release/opentik.exe` (Windows) ou `target/release/opentik` (Linux/macOS).

---

## Integração em poucas linhas

### Godot 4

Copie `plugins/godot/addons/opentik` para `res://addons/opentik`, ative o plugin **OpenTik LiveBridge** em *Project Settings → Plugins* (o autoload `OpenTik` é registrado) e use:

```gdscript
extends Node3D

func _ready() -> void:
    OpenTik.gift_received.connect(_on_gift)
    OpenTik.chat_received.connect(_on_chat)
    OpenTik.follow_received.connect(_on_follow)
    OpenTik.action_received.connect(_on_action)
    OpenTik.connect_channel("tiktok", "@daybelow_live") # ou "simulator", "simulator"

func _on_gift(event: Dictionary) -> void:
    if event.get("gift_name", "") == "Rose" and event.get("combo_completed", false):
        print("Rose x", event.get("quantity", 1), "de @", event.get("username", "?"))

func _on_chat(event: Dictionary) -> void:
    print(event.get("username", "?"), ": ", event.get("message", ""))

func _on_follow(event: Dictionary) -> void:
    print("Novo seguidor: @", event.get("username", "?"))

func _on_action(event: Dictionary) -> void:
    match event.get("action", ""):
        "spawn": spawn_enemy(event.get("target", "slime"), int(event.get("amount", 1)))
        "heal":  heal_player(int(event.get("amount", 10)))
        "command": run_command(event.get("target", ""))
```

O addon inclui ainda os nós sem código `OpenTikGiftTrigger`, `OpenTikChatTrigger`, `OpenTikLikeTrigger`, `OpenTikFollowTrigger`, `OpenTikActionTrigger` e `OpenTikActionManager`. Exemplo executável em [`examples/godot`](examples/godot/README.md).

### Unity

Instale o pacote `plugins/unity/com.opentik.livebridge` pelo Package Manager (disco ou git URL), adicione `LiveBridgeClient` a um GameObject e escute os eventos:

```csharp
using OpenTik.LiveBridge;
using UnityEngine;

public class MinhaLive : MonoBehaviour
{
    public LiveBridgeClient client;

    void Start()
    {
        client.GiftReceived += e => Debug.Log($"{e.username} enviou {e.gift_name} x{e.quantity}");
        client.ChatReceived += e => Debug.Log($"{e.username}: {e.message}");
        client.ActionReceived += e => Debug.Log($"Ação {e.action} {e.target} {e.amount}");
        client.ConnectChannel("tiktok", "@daybelow_live");
    }
}
```

O pacote traz `Samples~/Basic/LiveBridgeSample.cs` e o menu **OpenTik → Studio** no editor.

### Unreal Engine 5

Copie `plugins/unreal/OpenTikLiveBridge` para `Plugins/OpenTikLiveBridge` do seu projeto, compile e use o subsystem no seu `GameMode`/`Actor`:

```cpp
#include "OpenTikLiveBridgeSubsystem.h"

void AMyGameMode::BeginPlay()
{
    Super::BeginPlay();
    if (UGameInstance* GI = GetGameInstance())
    {
        if (UOpenTikLiveBridgeSubsystem* OpenTik = GI->GetSubsystem<UOpenTikLiveBridgeSubsystem>())
        {
            OpenTik->OnGift.AddDynamic(this, &AMyGameMode::HandleGift);
            OpenTik->OnAction.AddDynamic(this, &AMyGameMode::HandleAction);
            OpenTik->Connect();
            OpenTik->ConnectChannel(TEXT("tiktok"), TEXT("@daybelow_live"), TEXT(""));
        }
    }
}
```

Em Blueprint: `Get Game Instance → Get Subsystem (OpenTik LiveBridge)` e conecte `Connect`, `ConnectChannel`, `SimulateGift` e os eventos `OnGift`, `OnChat`, `OnAction`, `OnConnectionChanged`. Detalhes em [`docs/PLUGINS.md`](docs/PLUGINS.md).

### Qualquer linguagem (WebSocket)

```javascript
const ws = new WebSocket("ws://127.0.0.1:21213/ws");
ws.onmessage = (ev) => {
  const msg = JSON.parse(ev.data);
  if (msg.type === "event") console.log(msg.data.type, msg.data);
  if (msg.type === "event" && msg.data.type === "action") game.applyAction(msg.data);
};
ws.onopen = () => ws.send(JSON.stringify({
  type: "connect",
  data: { provider: "simulator", channel: "browser-demo" }
}));
```

---

## Eventos e ações

Todo evento normalizado usa campos planos (campos vazios são omitidos):

```json
{
  "id": "uuid",
  "type": "gift",
  "source": "tiktok",
  "timestamp": 1798543947133,
  "username": "player123",
  "display_name": "Player 123",
  "user_id": "123456",
  "avatar": "https://...",
  "gift_id": 5655,
  "gift_name": "Rose",
  "diamonds": 1,
  "quantity": 5,
  "repeat_count": 5,
  "combo_completed": true,
  "group_id": "0"
}
```

| Tipo | Campos principais |
| --- | --- |
| `gift` | `gift_id`, `gift_name`, `diamonds`, `quantity`, `repeat_count`, `combo_completed`, `group_id` |
| `chat` | `message` |
| `like` | `count` (delta), `total_likes` (acumulado) |
| `follow`, `share`, `join` | dados do usuário |
| `subscribe` | `sub_month` |
| `viewer_count` | `viewers`, `total_viewers` |
| `action` | `action`, `target`, `amount`, `text`, `rule_id`, `rule_name` (+ contexto do evento de origem) |
| `system` | `detail`, `source` |

### Ações

| `action` | Significado | Campos usados |
| --- | --- | --- |
| `spawn` | Invocar entidade/ator | `target` (ex.: `slime`, `void_dragon`, `npc`, `chest`, `ally`), `amount` |
| `heal` | Curar alvo | `target`, `amount` |
| `damage` | Causar dano | `target`, `amount` |
| `give_coins` | Dar moeda virtual | `target`, `amount` |
| `command` | Comando genérico para o jogo | `target` (ex.: `fireball`, `multiply_enemies`), `amount`, `text` |
| `overlay` | Exibir alerta/overlay | `target`, `text` |
| `sound` | Tocar som | `target` (nome/URL), `amount` (volume) |
| `chat_reply` | Responder no chat | `text` |
| `custom` | Uso livre pelo jogo | `target`, `amount`, `text` |

### Regras padrão

| Regra | Gatilho | Ação |
| --- | --- | --- |
| Rosa → Slime | `gift` `Rose` (combo completo) | `spawn slime ×1` |
| Doughnut → Cura | `gift` `Doughnut` | `heal player ×20` |
| Leão → Chefe | `gift` `Lion` | `spawn void_dragon ×1` |
| 100 curtidas → Cura | `like` a cada 100 | `heal player ×10` |
| Novo seguidor → NPC | `follow` | `spawn npc ×1` |
| `!fire` → Bola de fogo | `chat` `!fire` (cooldown 1500 ms) | `command fireball ×1` |
| Compartilhar → Baú | `share` | `spawn chest ×1` |
| Inscrição → Aliado | `subscribe` | `spawn ally ×1` |
| Combo 5+ → Multiplicar inimigos | `gift` quantidade ≥ 5 (cooldown 5000 ms) | `command multiply_enemies ×2` |

Regras ficam em `opentik-data/rules.json` (versionável no Git) e podem ser editadas pelo painel, pela API ou pelo estúdio nativo. Especificação completa em [`docs/REGRAS.md`](docs/REGRAS.md).

---

## Player de música

O OpenTik inclui um player de música **local e nativo em Rust** (`rodio`), controlado pela aba **Música** do painel web ou pela aba **Música** do estúdio nativo.

- **Visível para o streamer, invisível no TikTok:** o áudio toca na saída de áudio padrão da máquina do streamer. Nada é enviado para o TikTok, para o servidor remoto ou para os plugins. Mantenha a janela do Studio fora da captura do OBS.
- **Ativar/desativar:** a chave “Player ativo” liga ou desliga o player; desligar interrompe a reprodução.
- **Playlist:** upload de arquivos MP3, WAV, FLAC e OGG (até 200 MB) ou adição por caminho local; reprodução automática da próxima faixa; remoção de faixas.
- **Controles:** play/pause, anterior, próxima, parar e volume (0–100%).
- **Persistência:** playlist e preferências ficam em `opentik-data/music.json`; uploads em `opentik-data/music/`.
- **Sem dispositivo de áudio:** o servidor continua funcionando; a playlist é preservada e o erro aparece no painel.

Detalhes e API em [`docs/MUSICA.md`](docs/MUSICA.md).

---

## Conexão com o TikTok LIVE

O OpenTik **não depende do TikFinity**. O acesso ao TikTok aparece em três provedores:

1. **`simulator`** — recomendado para desenvolvimento e testes. Nenhuma conexão externa é feita.
2. **`relay`** — conecta a qualquer WebSocket que envie JSON. Aceita três formatos:
   - evento normalizado do OpenTik: `{"type":"gift","username":"player123","gift_name":"Rose","quantity":5}`;
   - envelope do OpenTik: `{"type":"event","data":{...}}`;
   - envelope compatível com TikFinity: `{"event":"gift","data":{"uniqueId":"player123","giftName":"Rose","repeatCount":5,"repeatEnd":true,"diamondCount":1}}`.
3. **`tiktok`** — cliente Webcast direto: resolve o `room_id` pela API pública/HTML do TikTok, abre o WebSocket do Webcast, envia `im_enter_room` e heartbeats, faz ACK, descompacta gzip e decodifica Protobuf (`PushFrame`, `ProtoMessageFetchResult`, `WebcastChatMessage`, `WebcastGiftMessage`, `WebcastLikeMessage`, `WebcastMemberMessage`, `WebcastSocialMessage`, `WebcastRoomUserSeqMessage`, `WebcastSubNotifyMessage`, `WebcastControlMessage`).

O TikTok exige assinatura anti-bot no handshake do WebSocket. O OpenTik não embute bypass nem serviço de terceiros: em **Configurações**, informe a URL de um **assinante compatível** que devolva:

```json
{ "ws_url": "wss://...", "cookies": "opcional", "headers": { "opcional": "..." } }
```

Sem assinante, o OpenTik tenta o handshake direto e reporta o erro com orientação. O contrato do assinante, limitações e conformidade estão em [`docs/TIKTOK.md`](docs/TIKTOK.md).

---

## Segurança, desempenho e privacidade

- **Local por padrão:** escuta em `127.0.0.1:21213`. Não há autenticação; não exponha a porta na internet sem proxy autenticado. Veja [`docs/SEGURANCA_PRIVACIDADE.md`](docs/SEGURANCA_PRIVACIDADE.md).
- **Runtime assíncrono independente:** Tokio multi-thread; a renderização do jogo nunca é bloqueada pelo servidor.
- **Backpressure:** `broadcast` limitado a 2.048 mensagens; clientes lentos recebem aviso `lagged` em vez de travar o motor.
- **Deduplicação:** chaves de evento recentes (4.096) evitam processar presentes/mensagens duplicados.
- **Combos:** regras de presente ignoram ticks intermediários por padrão (`combo_completed == true`).
- **Curtidas agrupadas:** o TikTok envia lotes; regras de marco disparam uma vez por centena cruzada.
- **Cooldown por regra:** evita spam de comandos como `!fire`.
- **Limites:** corpo JSON padrão de 2 MB; upload de música até 200 MB; histórico de 500 eventos; nome de regra/ação com limites de tamanho e validação de gatilhos/ações.
- **Privacidade:** eventos e chat ficam apenas em memória (últimos 500) e **não são gravados em disco**. Apenas configurações, regras, playlist e uploads de música são persistidos em `opentik-data/`.
- **Sem execução de código do chat:** o chat só casa filtros e gera ações tipadas; nada é interpretado como código, comando de shell ou SQL.
- **Dados de menores/credionais:** o OpenTik não armazena senhas, cookies do TikTok ou tokens; cookies de assinante retornados pelo assinante ficam apenas em memória durante a conexão.

---

## Estado de verificação

Verificado neste repositório (ambiente Windows, Rust 1.96):

- `cargo test`: **23 testes unitários + 8 testes de integração** passando — inclui API REST, WebSocket, SSE, relay WebSocket com formato TikFinity, CRUD de regras, música (upload/volume/remoção), combos, curtidas, cooldown, dedup e codec Protobuf do TikTok com frames sintéticos.
- `cargo check --features desktop` e `cargo build --features desktop`: compilam sem erros; o estúdio nativo abriu e renderizou o dashboard.
- Player de música: reprodução real de um WAV de teste confirmada (play, pausa, retomada, posição, volume e parada).
- Painel web: navegação, simulador, criação/edição/exclusão/ativação de regras, dashboard, ranking e música testados em Chrome headless sem erros de console.

Não verificado neste ambiente (documentado com honestidade):

- **Handshake real com uma live do TikTok** e uso de um assinante externo: o codec e o cliente WebSocket estão implementados e testados com frames sintéticos, mas depende de assinatura/anti-bot e de uma sala ao vivo.
- **Compilação dos plugins Unity e Unreal**: o código-fonte está incluído, mas os engines não estavam instalados neste ambiente. O Godot 4 também não estava instalado; o addon foi escrito para a API 4.x e não foi executado no editor.
- **Cliques em todas as abas do estúdio nativo**: o dashboard foi renderizado e capturado; as demais abas compilam e usam os mesmos componentes, mas não foram exercitadas por automação.
- **Benchmarks formais** de milhares de eventos por segundo: o desenho de filas/backpressure está implementado, mas números de desempenho não foram medidos.

---

## Estrutura do repositório

```text
OpenTik/
├── Cargo.toml                  # crate Rust (servidor + painel + estúdio opcional)
├── LICENSE                     # OpenTik Community 1.0 (uso livre, venda proibida)
├── README.md
├── src/
│   ├── main.rs                 # CLI e boot do servidor/estúdio
│   ├── lib.rs
│   ├── model.rs                # eventos, regras, config, mensagens
│   ├── state.rs                # núcleo: ingestão, regras, estatísticas, provedores
│   ├── rules.rs                # validação, presets, filtros e ações
│   ├── api.rs                  # REST + WebSocket + SSE + assets embutidos
│   ├── music.rs                # player rodio, playlist, upload, persistência
│   ├── storage.rs              # JSON atômico
│   ├── studio.rs               # estúdio nativo eframe/egui (feature desktop)
│   ├── providers/
│   │   ├── tiktok.rs           # cliente Webcast (sala, assinante, WS, heartbeat)
│   │   ├── tiktok_proto.rs     # mensagens Protobuf e codec de frames
│   │   └── relay.rs            # relay WebSocket (OpenTik/TikFinity JSON)
│   └── web/                    # index.html, style.css, app.js, favicon.svg
├── plugins/
│   ├── godot/addons/opentik/   # autoload, triggers e action manager
│   ├── unity/com.opentik.livebridge/  # pacote UPM + editor + sample
│   └── unreal/OpenTikLiveBridge/      # plugin C++ (subsystem + tipos)
├── examples/
│   ├── godot/                  # projeto Godot 4 executável
│   └── README.md
├── tests/
│   └── api.rs                  # testes de integração
├── docs/                       # documentação detalhada
└── .github/workflows/ci.yml    # CI (fmt, testes, build)
```

---

## Documentação

| Documento | Conteúdo |
| --- | --- |
| [`docs/API.md`](docs/API.md) | Todos os endpoints REST, protocolo WebSocket/SSE, formatos de evento, erros e exemplos. |
| [`docs/ARQUITETURA.md`](docs/ARQUITETURA.md) | Decisões de arquitetura, concorrência, limites, persistência e fluxo de dados. |
| [`docs/REGRAS.md`](docs/REGRAS.md) | Motor de regras, filtros, combos, marcos de curtidas, cooldown e receitas. |
| [`docs/PLUGINS.md`](docs/PLUGINS.md) | Instalação e uso nos plugins Godot, Unity e Unreal, mapeamento de eventos e ações. |
| [`docs/TIKTOK.md`](docs/TIKTOK.md) | Provedor TikTok, assinante, relay, codec Protobuf, limitações e conformidade. |
| [`docs/MUSICA.md`](docs/MUSICA.md) | Player de música, formatos, API, OBS e invisibilidade na live. |
| [`docs/SEGURANCA_PRIVACIDADE.md`](docs/SEGURANCA_PRIVACIDADE.md) | Modelo de ameaças, privacidade, retenção de dados e boas práticas. |
| [`plugins/godot/addons/opentik/README.md`](plugins/godot/addons/opentik/README.md) | Referência do addon Godot. |
| [`plugins/unity/com.opentik.livebridge/README.md`](plugins/unity/com.opentik.livebridge/README.md) | Referência do pacote Unity. |
| [`plugins/unreal/OpenTikLiveBridge/README.md`](plugins/unreal/OpenTikLiveBridge/README.md) | Referência do plugin Unreal. |

---

## Licença e contribuição

O OpenTik é distribuído sob a **OpenTik Community License 1.0** ([`LICENSE`](LICENSE)):

- **Permitido gratuitamente:** usar, executar, estudar, copiar, clonar, modificar, redistribuir e reutilizar o projeto, inclusive em jogos, lives e produtos comerciais seus.
- **Proibido:** vender o software, cobrar por cópias/acesso, criar réplicas ou rebrands para venda, colocar atrás de paywall ou remover a licença e os créditos.
- **Distribuição:** livre e gratuita, mantendo a mesma licença e o código-fonte das modificações.
- **Contribuições:** bem-vindas sob a mesma licença. Abra uma issue ou pull request descrevendo o caso de uso.

Essa licença é **source-available / open community**, não aprovada pela OSI, porque veda a venda do próprio software. O objetivo é manter o projeto gratuito, aberto e reutilizável para a comunidade, impedindo revenda e clones comerciais.

### Créditos e referências de protocolo

O codec Webcast foi escrito a partir de números de campo públicos documentados por projetos da comunidade, entre eles `zerodytrash/TikTok-Live-Connector`, `isaackogan/TikTokLive`, `isaackogan/TikTok-Webcast-Protobuf` e `tiktok-live-proto`. Nenhum código desses projetos é empacotado como dependência de runtime, e o OpenTik não é afiliado ao TikTok, à ByteDance, ao TikFinity ou a esses autores.

**OpenTik é gratuito, aberto e feito para a comunidade. Use, clone, modifique, compartilhe — não venda.**
