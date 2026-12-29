# Exemplos

**Idiomas:** [English](README.md) · Português (Brasil)

| Exemplo | Estado | Como rodar |
| --- | --- | --- |
| [`godot/`](godot/README.pt-BR.md) | Projeto completo Godot 4.3+ com o addon copiado e `main.gd` comentado. | `cargo run` na raiz + abrir `examples/godot` no Godot e pressionar F5. |
| Unity | Amostra `Samples~/Basic/LiveBridgeSample.cs` dentro do pacote `plugins/unity/com.opentik.livebridge` (importável pelo Package Manager). | Instalar o pacote, importar a amostra, adicionar `LiveBridgeClient` + `LiveBridgeSample` na cena e rodar. |
| Unreal | Receita C++ e Blueprint em [`plugins/unreal/OpenTikLiveBridge/README.pt-BR.md`](../plugins/unreal/OpenTikLiveBridge/README.pt-BR.md). | Copiar o plugin para `Plugins/`, compilar e chamar `Connect`/`ConnectChannel` no `BeginPlay` (ou Blueprint). |

## Roteiro de teste comum

1. Inicie o OpenTik: `cargo run` (painel em `http://127.0.0.1:21213`).
2. No jogo de exemplo, ative o modo simulador (`Espaço` no Godot/Unity, ou `ConnectChannel("simulator", ...)` no Unreal/Blueprint).
3. Dispare presentes/chat/curtidas pelo próprio exemplo ou pela aba **Simulador** do painel:
   - `Rose` → ação `spawn slime ×1`
   - `Doughnut` → `heal player ×20`
   - `Lion` → `spawn void_dragon ×1`
   - `!fire` → `command fireball ×1`
   - `100 curtidas` → `heal player ×10`
   - `follow` → `spawn npc ×1`
   - `share` → `spawn chest ×1`
   - `subscribe` → `spawn ally ×1`
   - Combo de 5+ presentes (com `combo_completed: true`) → `command multiply_enemies ×2`
4. Edite as regras em **Regras** no painel e observe o jogo reagir sem recompilar nada.

Os exemplos usam as regras padrão do OpenTik; se você alterou/apagou regras em `opentik-data/rules.json`, apague o arquivo (com o servidor parado) para restaurar os presets.
