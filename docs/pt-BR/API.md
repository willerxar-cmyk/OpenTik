# API local do OpenTik

O servidor local expõe três transportes no mesmo processo e porta:

| Transporte | URL padrão | Uso |
| --- | --- | --- |
| REST | `http://127.0.0.1:21213/api/v1` | Comandos, consultas, configuração, uploads |
| WebSocket | `ws://127.0.0.1:21213/ws` | Fluxo em tempo real de eventos, status, regras e música |
| WebSocket compatível com TikFinity | `ws://127.0.0.1:21213/tikfinity` | Fluxo somente leitura `{ "event", "data" }` para overlays e jogos que consomem o Event API do TikFinity |
| SSE | `http://127.0.0.1:21213/api/v1/stream` | Fluxo unidirecional em tempo real via HTTP |

O host/porta podem ser alterados com `--host` e `--port`. Por padrão o servidor escuta apenas em `127.0.0.1` e **não possui autenticação**. Não exponha a porta na internet.

> **Transporte:** o tempo real usa WebSocket (bidirecional) e SSE (unidirecional) sobre HTTP/1.1 local. WebTransport (HTTP/3/QUIC) não é utilizado nesta versão.

> As mensagens de erro da API são retornadas em inglês; a tradução acontece na interface.

## Convenções

- Todos os corpos são JSON UTF-8 (`Content-Type: application/json`), exceto `POST /api/v1/music/upload` (`multipart/form-data`).
- Erros retornam `{ "error": "mensagem" }` com status `400` (validação), `404` (não encontrado) ou `413` (corpo grande demais).
- Datas/horas são `timestamp` em milissegundos desde a época Unix (UTC).
- Campos opcionais de eventos são omitidos quando vazios.
- O limite padrão de corpo JSON é 2 MB; uploads de música aceitam até 210 MB.

### Formato de evento normalizado

```json
{
  "id": "2f0c3c0e-8a6c-4a0d-9b4d-7b8b1f0e8c11",
  "type": "gift",
  "source": "tiktok",
  "timestamp": 1798543947133,
  "username": "player123",
  "display_name": "Player 123",
  "user_id": "123456789",
  "avatar": "https://...",
  "gift_id": 5655,
  "gift_name": "Rose",
  "diamonds": 1,
  "quantity": 5,
  "repeat_count": 5,
  "combo_completed": true,
  "group_id": "0",
  "message": null,
  "count": null,
  "total_likes": null,
  "viewers": null,
  "total_viewers": null,
  "sub_month": null,
  "action": null,
  "target": null,
  "amount": null,
  "text": null,
  "rule_id": null,
  "rule_name": null,
  "detail": null
}
```

> No JSON real, campos nulos/vazios são **omitidos**. A tabela acima mostra todos os campos possíveis para referência.

| Campo | Presente em | Descrição |
| --- | --- | --- |
| `id` | todos | UUID do evento. |
| `type` | todos | `gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join`, `viewer_count`, `action` ou `system`. |
| `source` | todos | `tiktok`, `relay`, `simulator`, `rule`, `api`... |
| `timestamp` | todos | Milissegundos desde 1970 (UTC). |
| `username`, `display_name`, `user_id`, `avatar` | eventos com usuário | Identificação do espectador. |
| `gift_id`, `gift_name`, `diamonds`, `quantity`, `repeat_count`, `combo_completed`, `group_id` | `gift` | Presente, valor unitário em diamantes, quantidade do combo e se o combo terminou. |
| `message` | `chat` | Texto do comentário. |
| `count`, `total_likes` | `like` | Curtidas do lote e total acumulado na sessão. |
| `viewers`, `total_viewers` | `viewer_count` | Espectadores online e total. |
| `sub_month` | `subscribe` | Mês de inscrição. |
| `action`, `target`, `amount`, `text`, `rule_id`, `rule_name` | `action` | Ação disparada pela regra. |
| `detail` | `system` | Texto informativo (erros, conexão, fim de live). |

### Ações (`type: "action"`)

| `action` | Uso típico | Campos |
| --- | --- | --- |
| `spawn` | Invocar criatura/NPC/objeto | `target`, `amount` |
| `heal` | Curar | `target`, `amount` |
| `damage` | Dano | `target`, `amount` |
| `give_coins` | Moeda virtual | `target`, `amount` |
| `command` | Comando genérico do jogo | `target`, `amount`, `text` |
| `overlay` | Alerta/overlay | `target`, `text` |
| `sound` | Efeito sonoro | `target`, `amount` |
| `chat_reply` | Resposta no chat | `text` |
| `custom` | Livre | `target`, `amount`, `text` |

O evento `action` também carrega o contexto do evento de origem (`username`, `gift_name`, `quantity`, `message`...).

---

## REST

### `GET /api/v1/health`

```json
{ "status": "ok", "name": "OpenTik", "version": "0.1.0", "uptime_ms": 12480 }
```

### `GET /api/v1/status`

```json
{
  "server": {
    "name": "OpenTik",
    "version": "0.1.0",
    "api_base": "http://127.0.0.1:21213",
    "ws_url": "ws://127.0.0.1:21213/ws",
    "sse_url": "http://127.0.0.1:21213/api/v1/stream",
    "bind": "127.0.0.1",
    "port": 21213,
    "started_at": 1798543900000,
    "uptime_ms": 47000
  },
  "connection": {
    "state": "connected",
    "provider": "tiktok",
    "channel": "@seucanal",
    "room_id": "7483920192837465",
    "since": 1798543920000,
    "error": null,
    "reconnects": 0
  },
  "stats": {
    "events_total": 128,
    "events_per_minute": 34,
    "gifts": 12,
    "diamonds": 3456,
    "likes": 900,
    "follows": 4,
    "shares": 2,
    "subscribers": 1,
    "joins": 80,
    "unique_viewers": 42,
    "viewers_online": 1284,
    "total_viewers": 5000,
    "actions_fired": 21
  }
}
```

`connection.state` pode ser `disconnected`, `connecting`, `connected`, `reconnecting` ou `error`.

### `POST /api/v1/connect`

```json
{ "provider": "tiktok", "channel": "@seucanal", "room_id": "opcional" }
```

- `provider`: `tiktok`, `simulator` ou `relay`.
- `channel`:
  - TikTok: `@usuario`, `usuario` ou URL `https://www.tiktok.com/@usuario/live`.
  - Simulador: rótulo opcional (padrão `simulator`).
  - Relay: URL `ws://...` ou `wss://...`.
- `room_id`: opcional (TikTok); quando omitido, o OpenTik resolve a sala pela API pública/HTML.

Retorna o `ConnectionStatus` inicial. Para TikTok/relay a conexão ocorre em segundo plano; acompanhe por `GET /api/v1/status`, WebSocket (`status`) ou SSE. Conectar substitui a sessão anterior.

Exemplos:

```bash
curl -X POST http://127.0.0.1:21213/api/v1/connect \
  -H "Content-Type: application/json" \
  -d '{"provider":"simulator","channel":"demo"}'

curl -X POST http://127.0.0.1:21213/api/v1/connect \
  -H "Content-Type: application/json" \
  -d '{"provider":"tiktok","channel":"@seucanal"}'

curl -X POST http://127.0.0.1:21213/api/v1/connect \
  -H "Content-Type: application/json" \
  -d '{"provider":"relay","channel":"ws://127.0.0.1:9000"}'
```

### `POST /api/v1/disconnect`

Sem corpo. Encerra a sessão ativa (aborta a tarefa do provedor) e retorna `ConnectionStatus` com `state: "disconnected"`.

### `GET /api/v1/events?limit=200`

Retorna uma lista (mais antigo → mais novo) dos últimos eventos em memória. `limit` padrão `200`, máximo `500`. Inclui eventos `action` e `system`.

### `DELETE /api/v1/events`

Limpa o histórico em memória. Retorna `{ "ok": true }`.

### `POST /api/v1/events/simulate`

Corpo (`SimulateRequest`):

| Campo | Tipo | Descrição |
| --- | --- | --- |
| `type` (ou `event`) | string | `gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join` ou `viewer_count`. |
| `username` | string | Espectador (padrão `sim_player`; aceita `@`). |
| `display_name`, `user_id` | string | Opcionais. |
| `gift_name` | string | Obrigatório para `gift`. |
| `gift_id`, `diamonds` | int | Opcionais; se omitidos, usa o catálogo para presentes conhecidos. |
| `quantity` | int | Presente: 1–100.000 (padrão 1). |
| `combo_completed` | bool | Presente: padrão `true`. |
| `message` | string | Obrigatório para `chat`. |
| `count` | int | Curtidas do lote (padrão 1; 1–1.000.000). |
| `viewers`, `total_viewers` | int | Para `viewer_count`. |
| `sub_month` | int | Para `subscribe`. |

Resposta:

```json
{
  "event": { "type": "gift", "gift_name": "Rose", "quantity": 5, "combo_completed": true, "...": "..." },
  "actions": [
    { "type": "action", "action": "spawn", "target": "slime", "amount": 1, "rule_name": "Rosa → Slime", "...": "..." }
  ]
}
```

Exemplos:

```bash
# Presente
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" \
  -d '{"type":"gift","username":"player123","gift_name":"Rose","quantity":5,"combo_completed":true}'

# Combo em andamento (não dispara regras que exigem combo completo)
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" \
  -d '{"type":"gift","username":"player123","gift_name":"Lion","quantity":1,"combo_completed":false}'

# Chat
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" \
  -d '{"type":"chat","username":"ana","message":"!fire"}'

# 100 curtidas (dispara a cada marco de 100)
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" \
  -d '{"type":"like","username":"bia","count":100}'

# Outros
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" -d '{"type":"follow","username":"carla"}'
curl -X POST http://127.0.0.1:21213/api/v1/events/simulate -H "Content-Type: application/json" -d '{"type":"viewer_count","viewers":1284,"total_viewers":5000}'
```

### Regras

| Método | Rota | Descrição |
| --- | --- | --- |
| `GET` | `/api/v1/rules` | Lista todas as regras. |
| `POST` | `/api/v1/rules` | Cria uma regra (retorna `201` + regra com `id`). |
| `PUT` | `/api/v1/rules/{id}` | Substitui a regra pelo corpo enviado. |
| `DELETE` | `/api/v1/rules/{id}` | Remove a regra. |

Corpo (`Rule`):

```json
{
  "id": "opcional-no-post",
  "name": "Rosa → Slime",
  "enabled": true,
  "trigger": "gift",
  "filter": "Rose",
  "min_quantity": 1,
  "combo_each": false,
  "cooldown_ms": 0,
  "actions": [
    { "action": "spawn", "target": "slime", "amount": 1, "text": "" }
  ]
}
```

| Campo | Regra |
| --- | --- |
| `name` | Obrigatório, 1–80 caracteres. |
| `enabled` | Padrão `true`. |
| `trigger` | `gift`, `chat`, `like`, `follow`, `share`, `subscribe` ou `join`. |
| `filter` | Até 120 caracteres. Presente: nome exato (case-insensitive), `|` para alternativas, vazio = qualquer. Chat: texto exato, `*` no final para prefixo, `|` para alternativas, vazio = qualquer. Ignorado em outros gatilhos. |
| `min_quantity` | 0–1.000.000.000. Presente: quantidade mínima. Curtidas: marco (ex.: 100). |
| `combo_each` | `true` dispara a regra de presente em cada tick do combo; `false` (padrão) só em `combo_completed`. |
| `cooldown_ms` | 0–3.600.000. Tempo mínimo entre disparos da mesma regra. |
| `actions` | 1–8 ações. `action` ∈ `spawn`, `damage`, `heal`, `give_coins`, `command`, `overlay`, `sound`, `chat_reply`, `custom`; `target` ≤120; `text` ≤280; `amount` entre -1.000.000 e 1.000.000. |

Validações inválidas retornam `400`; regra inexistente retorna `404`. Toda alteração é persistida em `rules.json` e transmitida pelo WebSocket (`type: "rules"`).

### `GET /api/v1/gifts`

Lista o catálogo dinâmico ordenado por unidades recebidas (decrescente), diamantes e nome:

```json
[
  { "id": 5655, "name": "Rose", "diamonds": 1, "count": 5, "source": "preset" },
  { "id": 5879, "name": "Doughnut", "diamonds": 30, "count": 0, "source": "preset" }
]
```

Presentes desconhecidos vistos em eventos entram no catálogo automaticamente com `count` incrementado ao completar o combo.

### `GET /api/v1/viewers`

Ranking em memória ordenado por pontos:

```json
[
  {
    "username": "player123",
    "display_name": "Player 123",
    "user_id": "sim:player123",
    "avatar": "",
    "points": 30120,
    "diamonds_gifted": 29999,
    "gifts_sent": 1,
    "likes": 100,
    "comments": 1,
    "follows": 0,
    "shares": 0,
    "first_seen": 1798543947000,
    "last_seen": 1798543960000
  }
]
```

Pontuação: presente completo = `diamonds × quantity + 5`; chat = `+10`; curtida = `+1` por curtida; follow = `+25`; share = `+15`; inscrição = `+50`; entrada = `+1`.

### `GET /api/v1/config` e `PUT /api/v1/config`

```json
{
  "language": "en",
  "brand_name": "OpenTik",
  "brand_tagline": "Live Interaction Engine",
  "tiktok_signer_url": "https://assinante.exemplo/webcast/fetch",
  "tiktok_user_agent": "Mozilla/5.0 ...",
  "auto_connect_provider": "tiktok",
  "auto_connect_channel": "@seucanal"
}
```

- `language`: idioma da interface; padrão `en`. Aceita `pt-BR` ou qualquer locale disponível (embutido ou em `opentik-data/locales/<code>.json`). Idioma indisponível retorna `400`.
- `brand_name`: nome exibido no painel, no estúdio nativo, no título da página e em `/api/v1/health` (até 40 caracteres; vazio volta para `OpenTik`).
- `brand_tagline`: slogan exibido abaixo do nome (até 80 caracteres).
- `tiktok_signer_url`: vazio ou URL `http(s)://` (até 500 caracteres).
- `tiktok_user_agent`: até 500 caracteres.
- `auto_connect_provider`: vazio, `tiktok`, `relay` ou `simulator`; se não vazio, `auto_connect_channel` é obrigatório (relay exige `ws://`/`wss://`).
- A auto-conexão ocorre ao iniciar o servidor. Alterações são salvas em `config.json` e aplicadas na próxima conexão.

### i18n — `GET /api/v1/i18n` e `GET /api/v1/i18n/{lang}`

`GET /api/v1/i18n` lista os idiomas disponíveis:

```json
{
  "default": "en",
  "languages": [
    { "code": "en", "label": "English", "builtin": true, "dir": "ltr" },
    { "code": "pt-BR", "label": "Português (Brasil)", "builtin": true, "dir": "ltr" }
  ]
}
```

`GET /api/v1/i18n/{lang}` devolve um objeto plano `{"chave": "texto"}` com o idioma mesclado sobre o inglês (fallback). Códigos inválidos retornam `400`; idiomas desconhecidos caem para o inglês. Locales personalizados ficam em `opentik-data/locales/<code>.json` (JSON plano ou aninhado; chaves são achatadas com ponto). Veja `docs/pt-BR/CUSTOMIZATION.md`.

### CSS personalizado — `GET /custom.css`

Se `opentik-data/custom.css` existir, é servido em `/custom.css` e carregado depois do tema padrão. Sem o arquivo, retorna `404` (o painel ignora).

### Música

| Método | Rota | Descrição |
| --- | --- | --- |
| `GET` | `/api/v1/music` | Retorna `MusicState`. |
| `POST` | `/api/v1/music/action` | Executa ação de transporte. |
| `PUT` | `/api/v1/music/volume` | Define volume `{ "volume": 0.0–1.0 }`. |
| `POST` | `/api/v1/music/tracks` | Adiciona faixa local `{ "path": "C:\\...\\faixa.mp3", "title": "opcional" }`. |
| `POST` | `/api/v1/music/upload` | Upload `multipart/form-data`, campo `file` (MP3/WAV/FLAC/OGG, até 200 MB). |
| `DELETE` | `/api/v1/music/tracks/{id}` | Remove faixa da playlist (arquivos enviados permanecem em `opentik-data/music`). |

`POST /api/v1/music/action`:

```json
{ "action": "play", "index": 0 }
```

| `action` | Efeito |
| --- | --- |
| `play` | Toca a faixa `index` (se omitido, usa a atual ou a 0) e ativa o player. |
| `pause` | Pausa. |
| `resume` | Retoma a faixa atual. |
| `toggle` | Alterna pausa/retomada ou inicia a playlist. |
| `next` / `prev` | Avança/volta uma faixa (circular). |
| `stop` | Para e zera a posição. |
| `enable` / `disable` | Liga/desliga o player; desligar para a reprodução. |

`MusicState`:

```json
{
  "enabled": true,
  "volume": 0.7,
  "playlist": [
    { "id": "uuid", "title": "faixa", "path": "C:\\...\\faixa.mp3", "source": "local" }
  ],
  "current_index": 0,
  "playing": true,
  "paused": false,
  "audio_available": true,
  "position_ms": 1022,
  "duration_ms": 2000,
  "error": null
}
```

Erros comuns: índice inválido, playlist vazia, formato não suportado, arquivo inexistente, volume fora de `0.0–1.0` (todos `400`); faixa inexistente na remoção (`404`).

---

## SSE — `GET /api/v1/stream`

Fluxo `text/event-stream` com keep-alive a cada 15 s.

- Evento `hello`: mesmo payload do `hello` do WebSocket (`status`, `rules`, `music`).
- Evento `message`: qualquer mensagem do barramento (`event`, `status`, `rules`, `music`...), em JSON.

```bash
curl -N http://127.0.0.1:21213/api/v1/stream
```

```text
event: hello
data: {"type":"hello","data":{"status":{...},"rules":[...],"music":{...}}}

event: message
data: {"type":"event","data":{"type":"gift","gift_name":"Rose",...}}
```

Clientes SSE lentos podem perder mensagens antigas do canal; para controle total de ACK e comandos bidirecionais use WebSocket.

---

## WebSocket — `GET /ws`

Ao conectar, o servidor envia imediatamente:

```json
{
  "type": "hello",
  "data": {
    "status": { "server": {}, "connection": {}, "stats": {} },
    "rules": [],
    "music": {}
  }
}
```

Mensagens servidor → cliente (`{ "type": "...", "data": ... }`):

| `type` | `data` | Quando |
| --- | --- | --- |
| `hello` | `{ status, rules, music }` | Ao abrir a conexão. |
| `event` | Evento normalizado | A cada evento ingerido e a cada `action`/`system`. |
| `status` | `StatusResponse` | Mudança de conexão (connect/disconnect/erro). |
| `rules` | `Rule[]` | Após criar/editar/excluir regra. |
| `music` | `MusicState` | Após qualquer alteração/ação do player. |
| `ack` | `{ command, ok, error? }` | Resposta a comandos do cliente e aviso `lagged`. |
| `pong` | `{ t, server_time }` | Resposta ao `ping`. |

Comandos cliente → servidor:

```json
{ "type": "ping", "data": { "t": 123 } }
{ "type": "simulate", "data": { "type": "gift", "username": "player123", "gift_name": "Rose", "quantity": 5 } }
{ "type": "connect", "data": { "provider": "simulator", "channel": "demo" } }
{ "type": "disconnect", "data": {} }
```

- `simulate`: mesmo corpo de `POST /api/v1/events/simulate`; os eventos gerados chegam a todos os clientes via `event`.
- `connect`: corpo de `POST /api/v1/connect`; resposta `ack { command: "connect", ok }`.
- `disconnect`: sem corpo; resposta `ack`.
- `ping`: retorna `pong` com o mesmo `t` e `server_time`.

Exemplo mínimo (Node.js 22+):

```javascript
const ws = new WebSocket("ws://127.0.0.1:21213/ws");
ws.onmessage = ({ data }) => {
  const msg = JSON.parse(data);
  if (msg.type === "hello") {
    console.log("Conectado ao OpenTik", msg.data.status.connection.state);
    ws.send(JSON.stringify({ type: "connect", data: { provider: "simulator", channel: "node" } }));
  }
  if (msg.type === "event" && msg.data.type === "action") {
    console.log("AÇÃO:", msg.data.action, msg.data.target, msg.data.amount);
  }
};
```

Se um cliente ficar lento e o buffer de broadcast (2.048 mensagens) estourar, ele recebe `{"type":"ack","data":{"command":"lagged","ok":false,"error":"N mensagens antigas foram descartadas..."}}`. O cliente deve ressincronizar com `GET /api/v1/status` e `GET /api/v1/events`.

---

## WebSocket compatível com TikFinity — `GET /tikfinity`

Saída somente leitura para consumidores existentes do Event API do TikFinity (overlays, jogos, bots). Encaminha cada evento normalizado `gift`, `like`, `follow`, `chat`, `share`, `subscribe`, `join` e `viewer_count` no envelope do TikFinity:

```json
{
  "event": "gift",
  "data": {
    "msgId": "2f0c3c0e-8a6c-4a0d-9b4d-7b8b1f0e8c11",
    "uniqueId": "player123",
    "userId": "7413885846764711111",
    "nickname": "Player 123",
    "profilePictureUrl": "https://p16-sign.tiktokcdn.com/...",
    "giftId": 5655,
    "giftName": "Rose",
    "diamondCount": 1,
    "repeatCount": 5,
    "repeatEnd": true,
    "giftType": 0,
    "groupId": "0"
  }
}
```

- Os campos de usuário (`uniqueId`, `userId`, `nickname`, `profilePictureUrl` opcional) ficam no topo de `data`, no mesmo formato aceito pelo provedor `relay` e pela ponte do Lume CNC.
- Presentes mantêm a semântica de combo do TikTok: ticks em andamento têm `repeatEnd: false` e `giftType: 1`; presentes concluídos têm `repeatEnd: true` e `giftType: 0`. `diamondCount` é o valor unitário e `repeatCount` a quantidade de unidades.
- Curtidas levam `likeCount` (incremento do lote) e, quando conhecido, `totalLikeCount`. `chat` leva `comment`; `subscribe` leva `subMonth`; `viewer_count` leva `viewerCount`/`totalViewerCount`.
- Eventos sem equivalente no TikFinity (`system`, `action`, curtidas vazias) não são enviados. Frames recebidos do cliente são ignorados; o endpoint apenas transmite.
- O endpoint usa o mesmo modelo local sem autenticação do `/ws`; não exponha o servidor publicamente.

---

## Assets estáticos

| Rota | Conteúdo |
| --- | --- |
| `GET /` e `/index.html` | Painel OpenTik Studio. |
| `GET /styles.css` | Estilos do painel. |
| `GET /app.js` | Lógica do painel (sem build). |
| `GET /favicon.svg` | Ícone. |
| `GET /custom.css` | CSS personalizado do usuário (404 se não existir em `opentik-data/custom.css`). |

Rotas desconhecidas fora de `/api/` caem no painel; rotas desconhecidas em `/api/` retornam `404` JSON.

## Limites e valores padrão

| Item | Valor |
| --- | --- |
| Escuta padrão | `127.0.0.1:21213` |
| Corpo JSON | 2 MB (padrão do Axum) |
| Upload de música | 210 MB (limite do arquivo: 200 MB) |
| Histórico de eventos | 500 (memória) |
| Buffer de broadcast | 2.048 mensagens |
| Deduplicação | 4.096 chaves recentes |
| Cooldown máximo por regra | 3.600.000 ms |
| Ações por regra | 8 |
| Formatos de áudio | `.mp3`, `.wav`, `.flac`, `.ogg` |
| Idiomas embutidos | `en` (padrão), `pt-BR`; extensível em `opentik-data/locales/*.json` |
| Upload de locale/CSS | Arquivos locais em `opentik-data/` (sem upload via HTTP) |
