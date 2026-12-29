# Exemplo Godot 4 — OpenTik

**Idiomas:** [English](README.md) · Português (Brasil)

Projeto mínimo que usa o autoload `OpenTik` e o cliente WebSocket do plugin.

## Rodar

1. Na raiz do repositório, inicie o servidor:

   ```bash
   cargo run
   ```

2. Abra a pasta `examples/godot` no **Godot 4.3+** e pressione **F5** (Play).
3. No jogo de exemplo:
   - `Espaço` conecta o servidor ao provedor `simulator` (rótulo `godot-example`).
   - `1` simula um presente **Rose** → regra padrão dispara `spawn slime`.
   - `2` simula um presente **Lion** → `spawn void_dragon`.
   - `3` simula o comentário **!fire** → `command fireball`.
   - `4` simula **100 curtidas** → `heal player 10` (cada 100).
   - `5` simula um **novo seguidor** → `spawn npc`.

O script `main.gd` escuta `gift_received`, `chat_received`, `follow_received` e `action_received`; o estado do jogo (HP, slimes, chefes, moedas) é alterado pelas **ações das regras** do OpenTik.

## Estrutura

- `addons/opentik/` — cópia do plugin (`../plugins/godot/addons/opentik`). Ao atualizar o plugin, copie a pasta novamente.
- `project.godot` — registra o autoload `OpenTik` apontando para `res://addons/opentik/livebridge.gd`.
- `main.gd` — exemplo de uso da API.

## Nós sem código

Além da API por signals, o plugin inclui nós prontos para arrastar na cena:

- `OpenTikGiftTrigger` (`triggers/gift_trigger.gd`)
- `OpenTikChatTrigger` (`triggers/chat_trigger.gd`)
- `OpenTikLikeTrigger` (`triggers/like_trigger.gd`)
- `OpenTikFollowTrigger` (`triggers/follow_trigger.gd`)
- `OpenTikActionTrigger` (`triggers/action_trigger.gd`)
- `OpenTikActionManager` (`live_action_manager.gd`) — encaminha ações para `on_live_action(event)` em qualquer nó.

Mais detalhes em [`../../docs/pt-BR/PLUGINS.md`](../../docs/pt-BR/PLUGINS.md).
