# OpenTik

**Idiomas:** [English](README.md) · Português (Brasil)

**OpenTik é um motor gratuito e open source (venda proibida) de interação em tempo real entre lives e jogos.**  
Um único binário Rust expõe uma API local em tempo real (REST + WebSocket + SSE), um painel de controle completo e um player de música nativo. Plugins para **Godot 4**, **Unity** e **Unreal Engine 5** conectam-se direto ao WebSocket local e transformam presentes, comentários, curtidas, seguidores e compartilhamentos em eventos e ações no jogo — sem Electron, sem TikFinity e sem navegador obrigatório para a integração.

> **Licença:** uso, cópia, estudo, clonagem e distribuição gratuitos; **venda do software e de réplicas/rebrands para venda é proibida**. Leia [`LICENSE`](LICENSE).

**Downloads:** builds prontos são publicados em [GitHub Releases](https://github.com/willerxar-cmyk/OpenTik/releases).  
**Documentação:** [English](docs/README.md) · [Português (Brasil)](docs/pt-BR/README.md) — o idioma padrão do projeto é **inglês**.

---

## Sumário

- [O que é](#o-que-é)
- [Comparação com o TikFinity](#comparação-com-o-tikfinity)
- [Arquitetura](#arquitetura)
- [Funcionalidades](#funcionalidades)
- [Começando](#começando)
- [Multi-idioma e personalização](#multi-idioma-e-personalização)
- [Integração rápida](#integração-rápida)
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

O OpenTik recebe interações de uma live, normaliza tudo em um único formato JSON e distribui em tempo real para qualquer cliente local. Regras configuráveis transformam esses eventos em **ações** (`spawn`, `heal`, `damage`, `give_coins`, `command`, `overlay`, `sound`, `chat_reply`, `custom`) que os plugins dos engines executam no jogo.

- **Núcleo em Rust** (`opentik`): transporte, provedores, motor de regras, catálogo de presentes, plateia/pontos, estatísticas, persistência, API e player de música.
- **API local em tempo real**: `http://127.0.0.1:21213/api/v1`, `ws://127.0.0.1:21213/ws`, um `ws://127.0.0.1:21213/tikfinity` somente leitura compatível com TikFinity para overlays/jogos, e SSE em `/api/v1/stream`. O transporte web em tempo real é WebSocket + SSE (WebTransport/HTTP-3 não é usado nesta versão).
- **OpenTik Studio (web)**: embutido no binário, sem build de front-end — dashboard, monitor de eventos, editor de regras, simulador, presentes, ranking, música e configurações. **Idioma padrão: inglês** (português incluído).
- **OpenTik Studio (nativo, opcional)**: janela Rust pura com `eframe/egui` + player `rodio` (`--features desktop -- --studio`). Segue o idioma e a identidade visual configurados.
- **Plugins oficiais**: addon Godot 4 (autoload + signals + nós de gatilho), pacote Unity (UPM, C# + janela de editor + amostra) e plugin Unreal Engine 5 (subsystem C++ com delegates para Blueprint).
- **Simulador integrado**: testa presentes, combos, chat, curtidas, seguidores, compartilhamentos, inscrições e plateia sem abrir uma live nem gastar moedas.
- **Player de música local**: toca MP3/WAV/FLAC/OGG na máquina do streamer, com playlist, volume, pausa e avanço automático — visível para o streamer e invisível no TikTok.
- **Genérico e personalizável**: idiomas, identidade visual, CSS, regras padrão e presets de presentes são dados/configuração, não lógica fixa de jogo.

O nome **LiveBridge** aparece na documentação e nos plugins como o subsistema de ponte entre a live e o jogo; o projeto e o binário chamam-se **OpenTik**.

---

## Comparação com o TikFinity

| Funcionalidade | TikFinity | OpenTik |
| --- | --- | --- |
| Eventos TikTok LIVE | Sim | Sim (cliente Webcast direto com assinante plugável ou relay) |
| Presentes, chat, curtidas, seguidores, shares, inscrições | Sim | Sim |
| Simulador de eventos | Sim | Sim, com combos, cooldown e marcos de curtidas |
| Alertas / TTS / overlays OBS | Sim | Overlays/OBS/TTS no roadmap; ações `overlay`/`sound` já saem no barramento |
| Integração nativa com engines | Via integração externa | Sim: Godot 4, Unity e Unreal |
| Núcleo Rust com API local própria | Não | Sim (REST + WebSocket + SSE) |
| Editor de regras visual | Não | Editor de regras por cards/modal no painel web; grafo visual no roadmap |
| Player de música local invisível na live | Não verificado | Sim, nativo em Rust (`rodio`) |
| Código-fonte sob seu controle | Não | Sim |
| Dependência de Electron / TikFinity | Sim | Não |
| Multi-idioma, marca própria e CSS | Não verificado | Inglês + Português (BR) embutidos, locales personalizados, branding e CSS próprio |
| Preço | Freemium | Gratuito; venda do software e réplicas para venda proibidas |

---

## Arquitetura

```mermaid
flowchart LR
    subgraph Fontes
        TK["TikTok LIVE\nWebcast / Protobuf"]
        RL["Relay WebSocket\n(JSON OpenTik ou TikFinity)"]
        SM["Simulador\n(painel / API / CLI)"]
    end

    subgraph Core["OpenTik Core — Rust"]
        PR["Provedores\n(TikTok · Relay · Simulator)"]
        EV["Normalizador de eventos\n+ dedup + combos"]
        RE["Motor de regras\nfiltros · cooldown · curtidas"]
        ST["Estado\nstats · plateia · presentes"]
        MU["Player de música\nrodio"]
        I18N["Catálogo i18n\nen · pt-BR · locales personalizados"]
        API["API local\nREST · WebSocket · SSE"]
        WEB["Painel web embutido / estúdio nativo"]
    end

    subgraph Engines["Engines e aplicações"]
        GD["Godot 4\naddon OpenTik"]
        UN["Unity\npacote UPM"]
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
    I18N --> WEB
    WEB <--> API
    API <--> GD
    API <--> UN
    API <--> UE
    API <--> OUT
```

**Fluxo de um presente:**

1. O provedor recebe a mensagem (Webcast decodificado com Protobuf/gzip, relay JSON ou simulador).
2. O evento é normalizado (`type: "gift"`, usuário, presente, diamantes, quantidade, `combo_completed`).
3. O motor atualiza estatísticas, catálogo de presentes e plateia; duplicados são descartados.
4. As regras habilitadas são avaliadas (filtro de presente, quantidade mínima, combo, cooldown, marco de curtidas).
5. Cada ação casada vira um evento `type: "action"` transmitido pelo WebSocket/SSE.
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
| Persistência | Arquivos JSON atômicos em `opentik-data/` |
| Plugins | GDScript (Godot 4), C# (Unity 2021.3+), C++ (Unreal Engine 5) |

---

## Funcionalidades

| Módulo | O que já está implementado |
| --- | --- |
| **Conexões** | Provedores `tiktok`, `relay`, `simulator`; reconexão com backoff exponencial; status em tempo real. |
| **Eventos** | Normalização de `gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join`, `viewer_count`, `action`, `system`. |
| **Presentes** | Catálogo dinâmico (presets + `gifts.json` + descobertos), ID, diamantes, unidades recebidas. |
| **Combos** | Tratamento de `repeatEnd`/`repeatCount`; regras disparam ao completar ou a cada tick (`combo_each`). |
| **Regras** | Gatilho, filtro (`Rose \| Doughnut`, `!fire*`), quantidade mínima, cooldown por regra, múltiplas ações, ativar/desativar. |
| **Curtidas** | `total_likes` acumulado; regras disparam uma vez por marco (ex.: a cada 100) sem retroagir. |
| **Plateia** | Ranking em memória, pontos virtuais (LivePoints), presentes, diamantes, curtidas, comentários, follows, shares. |
| **Simulador** | Presente com combo, chat, curtidas em lote, seguidor, share, inscrição, entrada e plateia; também via WebSocket. |
| **API** | REST `/api/v1/*`, WebSocket `/ws`, `/tikfinity` somente leitura compatível com TikFinity, SSE `/api/v1/stream`; comandos WS `ping`, `simulate`, `connect`, `disconnect`. |
| **i18n** | `en` (padrão) e `pt-BR` embutidos; locales/overrides em `opentik-data/locales/*.json`; mesclados sobre o inglês; painel web + estúdio nativo. |
| **Personalização** | `brand_name`, `brand_tagline`, `language` no config; `custom.css`; `rules.default.json`; `gifts.json`; pasta `templates/`. |
| **Painel web** | Dashboard, eventos, regras (criar/editar/excluir/ativar), simulador, presentes, espectadores, música e configurações. |
| **Música** | Playlist persistente, upload multipart (até 200 MB), caminho local, play/pause/próxima/anterior/parar, volume, ativar/desativar, avanço automático. |
| **Estúdio nativo** | Janela `egui` com dashboard, simulador, regras (ativar/excluir), player de música e configurações (marca/idioma). Feature opcional `desktop`. |
| **Persistência** | `config.json`, `rules.json`, `music.json`, uploads e arquivos opcionais do usuário em `opentik-data/`. Eventos/chat ficam em memória (500). |
| **Resiliência** | Canal de broadcast limitado (2.048), histórico limitado (500), deduplicação (4.096), timeout de handshake, heartbeat Webcast. |

### Roadmap (não implementado)

- Overlays OBS, alertas e TTS integrados.
- Editor visual de regras em grafo (o editor atual é por cards/modal).
- Provedores Twitch e YouTube LIVE.
- Replay determinístico de sessões.
- Servidor autoritativo multiplayer e economia em banco de dados.
- Benchmarks formais de latência/CPU sob milhares de eventos por segundo.

---

## Começando

### Pré-requisitos

- **Rust 1.95+** (edição 2021). Verificado com Rust 1.96; o estúdio nativo (`--features desktop`) usa `eframe 0.38`, que exige 1.95+.
- Nenhum Node.js, Python ou banco de dados é necessário para rodar.

### Executar a partir do código

```bash
git clone https://github.com/willerxar-cmyk/OpenTik.git
cd OpenTik
cargo run --release
```

Saída esperada:

```text
OpenTik 0.1.0
Panel:     http://127.0.0.1:21213
API REST:  http://127.0.0.1:21213/api/v1
WebSocket: ws://127.0.0.1:21213/ws
SSE:       http://127.0.0.1:21213/api/v1/stream
```

Abra **http://127.0.0.1:21213** no navegador. O painel já está conectado ao WebSocket local. Troque o idioma a qualquer momento no seletor da barra superior (salvo em `config.json`).

### Baixar um build pronto

Builds pré-compilados são anexados em [GitHub Releases](https://github.com/willerxar-cmyk/OpenTik/releases) pelo workflow `.github/workflows/release.yml` (disparado por tags `v*`): Windows x86_64, Linux x86_64 e macOS. Cada arquivo traz o binário, READMEs, licença, docs, templates, plugins e exemplos, além de um `.sha256` correspondente.

### Opções de linha de comando

```text
opentik [--host 127.0.0.1] [--port 21213] [--data-dir ./opentik-data] [--headless] [--studio]
```

| Opção | Descrição |
| --- | --- |
| `--host <addr>` | Endereço de escuta (padrão `127.0.0.1`; use `0.0.0.0` só em rede confiável). |
| `--port <porta>` | Porta da API/painel (padrão `21213`; `0` escolhe uma porta livre). |
| `--data-dir <pasta>` | Configurações, regras, playlist, uploads e personalizações (padrão `./opentik-data`). |
| `--headless` | Não abre janela nativa (o painel web continua disponível). |
| `--studio` | Abre o estúdio nativo Rust (requer build com `--features desktop`). |
| `--version` / `--help` | Versão e ajuda. |

### Primeiro teste em 30 segundos

1. No painel, escolha o provedor **Simulador** e clique em **Conectar** (ou use o Simulador rápido no Dashboard).
2. Clique em **Rose** no simulador rápido. O evento `gift` aparece no monitor e a regra padrão “Rose → Slime” emite uma ação `spawn slime`.
3. Abra **Regras** para editar/criar automações; abra **Configurações** para mudar idioma/identidade visual.
4. Abra **Música**, envie um MP3 e clique em tocar.

Ou direto pela API:

```bash
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate \
  -H "Content-Type: application/json" \
  -d '{"type":"gift","username":"player123","gift_name":"Rose","quantity":5,"combo_completed":true}'
```

### Estúdio nativo (opcional)

```bash
cargo run --release --features desktop -- --studio
```

O estúdio nativo sobe o mesmo servidor local em segundo plano e abre uma janela Rust (`eframe/egui`) com dashboard, simulador, regras, player de música (`rodio`) e configurações. O painel web continua na mesma porta para o editor completo de regras e demais páginas.

### Build de produção

```bash
cargo build --release                       # servidor + painel web
cargo build --release --features desktop    # inclui o estúdio nativo
cargo test                                  # 29 testes unitários + 10 de integração
```

O binário fica em `target/release/opentik.exe` (Windows) ou `target/release/opentik` (Linux/macOS).

---

## Multi-idioma e personalização

O OpenTik é **inglês por padrão** e **genérico/personalizável sem tocar no código Rust**.

- Documentação: inglês em [`docs/en/`](docs/en/) (padrão), português em [`docs/pt-BR/`](docs/pt-BR/).
- Interface: `en` e `pt-BR` embutidos; o idioma ativo é `language` em `config.json` (seletor na barra superior ou Configurações).
- Adicione um idioma ou sobrescreva textos: coloque um JSON em `opentik-data/locales/<code>.json` (plano ou aninhado; mesclado sobre o inglês; chaves faltantes caem para o inglês). Ele aparece no seletor de idiomas na hora.
- Marca própria: `brand_name` e `brand_tagline` em `config.json` (painel, estúdio nativo, título da página e `/api/v1/health`).
- Reestilize o painel: `opentik-data/custom.css` é servido em `/custom.css` depois do tema padrão.
- Troque as regras iniciais sem recompilar: `opentik-data/rules.default.json` (copie de `templates/rules.default.json` ou `templates/rules.pt-BR.json`).
- Estenda/sobrescreva presentes: `opentik-data/gifts.json`.
- Templates: [`templates/`](templates/) (`config.json`, `locale.es.json`, `rules.default.json`, `rules.pt-BR.json`, `gifts.json`).

Guia completo: [English](docs/en/CUSTOMIZATION.md) · [Português](docs/pt-BR/CUSTOMIZATION.md).

```json
{
  "language": "pt-BR",
  "brand_name": "MinhaLive Engine",
  "brand_tagline": "Interação em tempo real para a minha comunidade"
}
```

---

## Integração rápida

### Godot 4

Copie `plugins/godot/addons/opentik` para `res://addons/opentik`, ative **OpenTik LiveBridge** em *Project Settings → Plugins* (registra o autoload `OpenTik`) e use:

```gdscript
extends Node3D

func _ready() -> void:
    OpenTik.gift_received.connect(_on_gift)
    OpenTik.chat_received.connect(_on_chat)
    OpenTik.follow_received.connect(_on_follow)
    OpenTik.action_received.connect(_on_action)
    OpenTik.connect_channel("tiktok", "@seucanal") # ou "simulator", "simulator"

func _on_gift(event: Dictionary) -> void:
    if event.get("gift_name", "") == "Rose" and event.get("combo_completed", false):
        print("Rose x", event.get("quantity", 1), " de @", event.get("username", "?"))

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

O addon inclui os nós sem código `OpenTikGiftTrigger`, `OpenTikChatTrigger`, `OpenTikLikeTrigger`, `OpenTikFollowTrigger`, `OpenTikActionTrigger` e `OpenTikActionManager`. Exemplo executável em [`examples/godot`](examples/godot/README.pt-BR.md).

### Unity

Instale `plugins/unity/com.opentik.livebridge` pelo Package Manager (disco ou git URL), adicione `LiveBridgeClient` a um GameObject e escute os eventos:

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
        client.ConnectChannel("tiktok", "@seucanal");
    }
}
```

O pacote traz `Samples~/Basic/LiveBridgeSample.cs` e o menu **OpenTik → Studio** no editor.

### Unreal Engine 5

Copie `plugins/unreal/OpenTikLiveBridge` para `Plugins/OpenTikLiveBridge` do seu projeto, compile e use o subsystem no `GameMode`/`Actor`:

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
            OpenTik->ConnectChannel(TEXT("tiktok"), TEXT("@seucanal"), TEXT(""));
        }
    }
}
```

Em Blueprint: `Get Game Instance → Get Subsystem (OpenTik LiveBridge)` e use `Connect`, `ConnectChannel`, `SimulateGift` e os delegates `OnGift`, `OnChat`, `OnAction`, `OnConnectionChanged`. Detalhes em [docs/pt-BR/PLUGINS.md](docs/pt-BR/PLUGINS.md).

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

Os alvos das ações (como `slime` ou `void_dragon`) são **dados arbitrários** interpretados pelo seu jogo/plugin — não são lógica do engine.

### Regras padrão

Os presets embutidos ficam em `templates/rules.default.json` (nomes em inglês, editáveis):

| Regra | Gatilho | Ação |
| --- | --- | --- |
| Rose → Slime | `gift` `Rose` (combo completo) | `spawn slime ×1` |
| Doughnut → Heal | `gift` `Doughnut` | `heal player ×20` |
| Lion → Boss | `gift` `Lion` | `spawn void_dragon ×1` |
| 100 likes → Heal | `like` a cada 100 | `heal player ×10` |
| New follower → NPC | `follow` | `spawn npc ×1` |
| `!fire` → Fireball | `chat` `!fire` (cooldown 1500 ms) | `command fireball ×1` |
| Share → Chest | `share` | `spawn chest ×1` |
| Subscription → Ally | `subscribe` | `spawn ally ×1` |
| 5+ combo → Multiply enemies | `gift` quantidade ≥ 5 (cooldown 5000 ms) | `command multiply_enemies ×2` |

As regras ficam em `opentik-data/rules.json` (versionável no Git) e podem ser editadas pelo painel, API ou estúdio nativo. Use `templates/rules.pt-BR.json` como ponto de partida em português. Referência completa: [docs/pt-BR/RULES.md](docs/pt-BR/RULES.md).

---

## Player de música

O OpenTik inclui um **player de música local e nativo em Rust** (`rodio`), controlado pela aba **Música** do painel web ou do estúdio nativo.

- **Visível para o streamer, invisível no TikTok:** o áudio toca na saída padrão da máquina do streamer. Nada é enviado ao TikTok, a servidores remotos ou aos plugins. Mantenha a janela do Studio fora da captura do OBS.
- **Ativar/desativar:** a chave “Player ativo” liga/desliga o player; desligar interrompe a reprodução.
- **Playlist:** upload de MP3/WAV/FLAC/OGG (até 200 MB) ou adição por caminho local; avanço automático e remoção de faixas.
- **Controles:** play/pause, anterior, próxima, parar e volume (0–100%).
- **Persistência:** `opentik-data/music.json` e uploads em `opentik-data/music/`.
- **Sem dispositivo de áudio:** o servidor continua rodando; a playlist é preservada e o erro aparece no painel.

Detalhes e API: [docs/pt-BR/MUSIC.md](docs/pt-BR/MUSIC.md).

---

## Conexão com o TikTok LIVE

O OpenTik **não depende do TikFinity**. Três provedores estão disponíveis:

1. **`simulator`** — recomendado para desenvolvimento e testes; nenhuma conexão externa.
2. **`relay`** — conecta a qualquer WebSocket que envie JSON. Aceita:
   - eventos normalizados do OpenTik: `{"type":"gift","username":"player123","gift_name":"Rose","quantity":5}`;
   - envelope do OpenTik: `{"type":"event","data":{...}}`;
   - envelope compatível com TikFinity: `{"event":"gift","data":{"uniqueId":"player123","giftName":"Rose","repeatCount":5,"repeatEnd":true,"diamondCount":1}}`.
3. **`tiktok`** — cliente Webcast direto: resolve o `room_id` pela API pública/HTML do TikTok, abre o WebSocket do Webcast, envia `im_enter_room` e heartbeats, faz ACK dos lotes, descompacta gzip e decodifica Protobuf (`PushFrame`, `ProtoMessageFetchResult`, mensagens de chat/gift/like/member/social/room-user/sub-notify/control).

O TikTok exige assinatura anti-bot no handshake do WebSocket. O OpenTik **não embute bypass nem serviço de terceiros**: em **Configurações**, informe uma **URL de assinante** compatível que devolva:

```json
{ "ws_url": "wss://...", "cookies": "opcional", "headers": { "opcional": "..." } }
```

Sem assinante, o OpenTik tenta o handshake direto e reporta um erro com orientação. Contrato do assinante, limitações e conformidade: [docs/pt-BR/TIKTOK.md](docs/pt-BR/TIKTOK.md).

---

## Segurança, desempenho e privacidade

- **Local por padrão:** escuta em `127.0.0.1:21213`. Não há autenticação; não exponha a porta na internet sem um proxy TLS autenticado. Veja [docs/pt-BR/SECURITY_PRIVACY.md](docs/pt-BR/SECURITY_PRIVACY.md).
- **Runtime assíncrono independente:** Tokio multi-thread; a renderização do jogo nunca é bloqueada pelo servidor.
- **Backpressure:** canal de broadcast limitado (2.048 mensagens); clientes lentos recebem um aviso `lagged` em vez de travar o motor.
- **Deduplicação:** chaves recentes (4.096) evitam processar presentes/mensagens duplicados.
- **Combos:** regras de presente ignoram ticks intermediários por padrão (`combo_completed == true`).
- **Curtidas agrupadas:** regras disparam uma vez por marco cruzado.
- **Cooldown por regra:** evita spam de comandos como `!fire`.
- **Limites:** corpos JSON de 2 MB (padrão do Axum); upload de música até 200 MB; histórico de 500 eventos; validação de nome/filtro/ações.
- **Privacidade:** eventos e chat ficam só em memória (últimos 500) e **não são gravados em disco**. Apenas config, regras, playlist, uploads de música e arquivos opcionais de personalização são persistidos em `opentik-data/`.
- **Sem execução de código do chat:** o chat só casa filtros e emite ações tipadas; nada é interpretado como código, shell ou SQL.
- **Locales personalizados e `custom.css` são arquivos locais confiáveis** (servidos ao painel local); só instale arquivos em que você confia.
- **Sem segredos do TikTok armazenados:** a URL do assinante fica em `config.json`; cookies do assinante ficam apenas em memória durante a conexão e nunca são persistidos.

---

## Estado de verificação

Verificado neste repositório (Windows, Rust 1.96, Node/Chrome headless):

- `cargo test`: **29 testes unitários + 10 de integração** passando — REST, WebSocket, SSE, saída `/tikfinity` compatível com TikFinity, relay WebSocket com formato TikFinity, CRUD de regras, config/branding, API i18n (locales embutidos, merge de locale personalizado, fallback), CSS personalizado, música (add/volume/upload/remoção/persistência), combos, marcos de curtidas, cooldown, dedup, codec Protobuf com frames sintéticos, template de regras personalizado e presentes personalizados.
- `cargo clippy --all-targets -- -D warnings`, `cargo clippy --features desktop -- -D warnings`, `cargo fmt --all -- --check` passando.
- `cargo build --features desktop` compila; a janela do estúdio nativo abriu e renderizou o dashboard localizado.
- Painel web exercitado em Chrome headless sem erros de console: simulador, troca de idioma inglês/português/locale personalizado, mudança de marca, CSS personalizado, criar/editar/excluir regras, curtidas → cura e página de música.
- Reprodução de música verificada com um WAV real (play, pausa, retomada, posição, volume, parada).
- Workflow de release gera arquivos para Windows, Linux e macOS em tags `v*` (veja a execução do Actions para a tag atual).

Não verificado neste ambiente (com honestidade):

- **Handshake real com live do TikTok** e assinante externo: codec/cliente implementados e testados com frames sintéticos, mas dependem de assinatura anti-bot e de uma sala ativa.
- **Compilação/execução dos plugins Unity, Unreal e Godot nos editores**: o código-fonte está incluído, mas as engines não estavam instaladas aqui.
- **Todas as abas interativas do estúdio nativo**: o dashboard foi renderizado e capturado; as demais abas compilam e usam os mesmos componentes, mas não foram automatizadas ponta a ponta.
- **Benchmarks formais** de milhares de eventos por segundo.

---

## Estrutura do repositório

```text
OpenTik/
├── Cargo.toml, Cargo.lock
├── LICENSE                         # OpenTik Community 1.0 (uso livre, venda proibida)
├── README.md                       # inglês (padrão)
├── README.pt-BR.md                 # português
├── src/
│   ├── main.rs, lib.rs
│   ├── model.rs                    # eventos, regras, config, mensagens
│   ├── state.rs                    # ingestão, regras, stats, provedores, carregamento de personalização
│   ├── rules.rs                    # validação, filtros, ações, template padrão embutido
│   ├── api.rs                      # REST + WebSocket + SSE + i18n + custom.css + assets
│   ├── i18n.rs                     # catálogo de locales embutidos + personalizados
│   ├── music.rs                    # player rodio, playlist, upload, persistência
│   ├── storage.rs                  # JSON atômico
│   ├── studio.rs                   # estúdio nativo eframe/egui (feature desktop, localizado)
│   ├── providers/                  # tiktok.rs, tiktok_proto.rs, relay.rs
│   └── web/                        # index.html, style.css, app.js, favicon.svg
│       └── locales/                # en.json, pt-BR.json
├── templates/                      # config.json, locale.es.json, rules.default.json, rules.pt-BR.json, gifts.json
├── plugins/
│   ├── godot/addons/opentik/       # autoload, triggers, ActionManager, README EN/PT
│   ├── unity/com.opentik.livebridge/ # pacote UPM, editor, amostra, README EN/PT
│   └── unreal/OpenTikLiveBridge/   # subsystem C++, tipos, README EN/PT
├── examples/                       # exemplo Godot executável + README EN/PT
├── docs/
│   ├── README.md                   # índice (EN)
│   ├── en/                         # documentação em inglês (padrão)
│   └── pt-BR/                      # documentação em português
├── tests/api.rs                    # testes de integração
└── .github/workflows/              # ci.yml, release.yml
```

---

## Documentação

| Documento | Conteúdo |
| --- | --- |
| [`docs/pt-BR/API.md`](docs/pt-BR/API.md) | Endpoints REST, protocolo WebSocket/SSE, i18n, erros e exemplos. |
| [`docs/pt-BR/ARCHITECTURE.md`](docs/pt-BR/ARCHITECTURE.md) | Componentes, concorrência, fluxo de dados, persistência e decisões. |
| [`docs/pt-BR/RULES.md`](docs/pt-BR/RULES.md) | Motor de regras, filtros, combos, marcos de curtidas, cooldown e receitas. |
| [`docs/pt-BR/PLUGINS.md`](docs/pt-BR/PLUGINS.md) | Instalação e uso nos plugins Godot, Unity e Unreal. |
| [`docs/pt-BR/TIKTOK.md`](docs/pt-BR/TIKTOK.md) | Provedor TikTok, assinante, formatos relay, limites e conformidade. |
| [`docs/pt-BR/MUSIC.md`](docs/pt-BR/MUSIC.md) | Player de música, API, formatos, OBS e limitações. |
| [`docs/pt-BR/SECURITY_PRIVACY.md`](docs/pt-BR/SECURITY_PRIVACY.md) | Modelo de confiança, retenção de dados, mitigações e implantação. |
| [`docs/pt-BR/CUSTOMIZATION.md`](docs/pt-BR/CUSTOMIZATION.md) | Idiomas, marca própria, CSS, presets e checklist white-label. |
| [`docs/en/`](docs/en/) | Documentação em inglês (idioma padrão). |
| `plugins/*/README.pt-BR.md` e `README.md` | Referência de cada plugin (PT/EN). |

---

## Licença e contribuição

O OpenTik é distribuído sob a **OpenTik Community License 1.0** ([`LICENSE`](LICENSE)):

- **Permitido gratuitamente:** usar, executar, estudar, copiar, clonar, modificar, redistribuir e reutilizar o projeto, inclusive em jogos, lives e produtos comerciais seus.
- **Proibido:** vender o software, cobrar por cópias/acesso, criar réplicas ou rebrands para venda, colocar atrás de paywall ou remover a licença e os créditos.
- **Distribuição:** livre, mantendo a mesma licença e o código-fonte das modificações.
- **Contribuições:** bem-vindas sob a mesma licença. Abra uma issue ou pull request descrevendo o caso de uso.

Essa licença é **source-available / open community**, não aprovada pela OSI, porque veda a venda do próprio software. O objetivo é manter o projeto gratuito, aberto e reutilizável para a comunidade, impedindo revenda e clones comerciais.

### Referências de protocolo e créditos

O codec Webcast foi escrito a partir de números de campo públicos documentados por projetos da comunidade, incluindo `zerodytrash/TikTok-Live-Connector`, `isaackogan/TikTokLive`, `isaackogan/TikTok-Webcast-Protobuf` e `tiktok-live-proto`. Nenhum código de terceiros é empacotado como dependência de runtime, e o OpenTik não é afiliado ao TikTok, à ByteDance, ao TikFinity ou a esses autores.

**OpenTik é gratuito, aberto e feito para a comunidade. Use, clone, modifique, compartilhe — não venda.**
