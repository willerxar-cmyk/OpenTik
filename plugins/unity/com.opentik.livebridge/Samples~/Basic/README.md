# Amostra básica — Unity

1. Instale o pacote `com.opentik.livebridge` pelo Package Manager (Add package from disk… ou git URL).
2. Importe a amostra **Básico** pelo Package Manager (ou copie `LiveBridgeSample.cs` para `Assets/`).
3. Crie um GameObject vazio `OpenTik` e adicione o componente **Live Bridge Client** (`OpenTik.LiveBridge.LiveBridgeClient`).
4. Crie outro GameObject e adicione **Live Bridge Sample**; arraste o objeto `OpenTik` para o campo `Client`.
5. Rode o servidor (`cargo run` na raiz do OpenTik) e pressione Play no Unity.

Com o WebSocket local conectado, use as teclas:

- `Espaço` — conecta o servidor ao modo simulador (`unity-example`).
- `1` — presente **Rose** → regra padrão `spawn slime`.
- `2` — presente **Lion** → `spawn void_dragon`.
- `3` — chat **!fire** → `command fireball`.
- `4` — **+100 curtidas** → `heal player 10`.
- `5` — **novo seguidor** → `spawn npc`.

Você também pode usar o menu **OpenTik → Studio** no Unity Editor para ver status, conectar o simulador e enviar eventos sem código.
