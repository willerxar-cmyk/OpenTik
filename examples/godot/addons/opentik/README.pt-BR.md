# OpenTik LiveBridge — Godot 4

**Idiomas:** [English](README.md) · Português (Brasil)

Addon que conecta qualquer projeto Godot 4 ao servidor local OpenTik em tempo real via WebSocket.

## Instalação

1. Copie a pasta `opentik/` para `res://addons/opentik/` no seu projeto.
2. Ative **OpenTik LiveBridge** em **Project → Project Settings → Plugins**.
   - Isso registra o autoload global **`OpenTik`** (`res://addons/opentik/livebridge.gd`).
   - Se preferir configurar à mão: **Project Settings → Globals → Autoload**, caminho `res://addons/opentik/livebridge.gd`, nome `OpenTik`.
3. Rode o servidor OpenTik na raiz do repositório: `cargo run`.
4. Execute seu jogo: o autoload conecta em `ws://127.0.0.1:21213/ws` e reconecta sozinho.

Requer Godot 4.x (WebSocketPeer nativo). O projeto de exemplo em `examples/godot` já vem com o addon copiado.

## Uso por signals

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
        spawn_enemy("slime", int(event.get("quantity", 1)))

func _on_chat(event: Dictionary) -> void:
    if event.get("message", "") == "!heal":
        heal_player(10)

func _on_follow(event: Dictionary) -> void:
    spawn_npc(str(event.get("username", "viewer")))

func _on_action(event: Dictionary) -> void:
    match event.get("action", ""):
        "spawn": spawn_enemy(event.get("target", "slime"), int(event.get("amount", 1)))
        "heal": heal_player(int(event.get("amount", 10)))
        "command":
            if event.get("target", "") == "fireball":
                cast_fireball()
```

### Propriedades do autoload

| Propriedade | Padrão | Descrição |
| --- | --- | --- |
| `server_url` | `ws://127.0.0.1:21213/ws` | WebSocket local do OpenTik. |
| `auto_reconnect` | `true` | Reconecta quando o servidor cai/reinicia. |
| `reconnect_interval` | `2.0` | Intervalo entre tentativas (segundos). |
| `log_events` | `false` | Imprime eventos recebidos no console. |

### Métodos

- `connect_channel(provider, channel, room_id = "")` — `provider`: `"tiktok"`, `"simulator"` ou `"relay"`.
- `disconnect_channel()`
- `simulate(event: Dictionary) -> bool` — envia evento de teste ao servidor.
- `send_command(command: String, data: Dictionary = {}) -> bool`
- `is_server_connected() -> bool`
- `get_connection() -> Dictionary` — estado da sessão (`state`, `provider`, `channel`, `room_id`...).

### Signals

`bridge_connected`, `bridge_disconnected`, `connection_status_changed(connection)`, `event_received(event)`, `gift_received(event)`, `chat_received(event)`, `like_received(event)`, `follow_received(event)`, `share_received(event)`, `subscribe_received(event)`, `join_received(event)`, `viewer_count_received(event)`, `action_received(event)`, `system_received(event)`, `rules_updated(rules)`, `music_updated(music)`, `server_error(message)`.

## Nós sem código

| Script | `class_name` | Uso |
| --- | --- | --- |
| `triggers/gift_trigger.gd` | `OpenTikGiftTrigger` | Dispara `triggered(event)` para presentes (nome com `|`, quantidade mínima, só combo completo, filtro de usuário). |
| `triggers/chat_trigger.gd` | `OpenTikChatTrigger` | Dispara para comandos (`!fire`, `!fire*`, `!a|!b`). |
| `triggers/like_trigger.gd` | `OpenTikLikeTrigger` | Dispara a cada marco de curtidas (padrão 100). |
| `triggers/follow_trigger.gd` | `OpenTikFollowTrigger` | Dispara em novo seguidor. |
| `triggers/action_trigger.gd` | `OpenTikActionTrigger` | Dispara por ação (`spawn|heal`) e alvo (`slime|void_dragon`). |
| `live_action_manager.gd` | `OpenTikActionManager` | Encaminha ações para `on_live_action(event)` no nó de `target_path`. |

Para usar: adicione o script como nó filho de qualquer cena, configure as propriedades no Inspector e conecte o sinal `triggered` ao seu método (ou use um `OpenTikActionManager` apontando para o seu script principal).

## Observações

- Os triggers ignoram execução no editor (`Engine.is_editor_hint()`).
- O autoload usa `WebSocketPeer` e `JSON.parse_string` nativos; não há dependências externas.
- O `action_received` é a forma recomendada de conectar as regras do OpenTik ao jogo: as regras ficam no servidor e o jogo só executa as ações.
- Exemplo executável e detalhes adicionais: `examples/godot/` e `docs/pt-BR/PLUGINS.md` na raiz do repositório.
