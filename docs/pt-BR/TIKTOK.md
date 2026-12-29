# Provedor TikTok LIVE

O OpenTik fala com o TikTok LIVE sem depender do TikFinity. Existem três provedores selecionáveis no painel ou em `POST /api/v1/connect`:

| Provedor | O que faz | Quando usar |
| --- | --- | --- |
| `simulator` | Gera eventos locais. | Desenvolvimento, testes, demonstrações. |
| `relay` | Conecta a um WebSocket JSON externo. | Quando você já tem um serviço/assinante que entrega eventos em JSON, ou para integrar outra fonte. |
| `tiktok` | Implementa o cliente Webcast do TikTok. | Live real, com assinante compatível configurado. |

## Como o provedor `tiktok` funciona

1. **Normalização do canal** — aceita `@usuario`, `usuario` ou link `https://www.tiktok.com/@usuario/live`; extrai o `unique_id`.
2. **Descoberta do `room_id`**:
   - `GET https://www.tiktok.com/api-live/user/room/?uniqueId=<id>&sourceType=54&aid=1988` (JSON; `data.user.roomId`).
   - Fallback: `GET https://www.tiktok.com/@<id>/live` e extração de `"roomId":"<dígitos>"`.
   - Também é possível informar `room_id` manualmente no `connect` (útil quando a descoberta é bloqueada).
3. **Obtenção da URL WebSocket**:
   - Se `tiktok_signer_url` estiver configurado, o OpenTik faz `GET <signer_url>?unique_id=...&room_id=...&user_agent=...` e espera JSON:
     ```json
     {
       "ws_url": "wss://webcast.../webcast/im/push/v2/?...",
       "cookies": "opcional; enviado como header Cookie",
       "headers": { "X-Exemplo": "opcional" }
     }
     ```
   - Sem assinante, monta a URL padrão do Webcast (`wss://webcast5-ws-web-lf.tiktok.com/webcast/im/push/v2/`) com os parâmetros de browser (`app_name=tiktok_web`, `aid=1988`, `live_id=12`, `identity=audience`, `resp_content_type=protobuf`, `compress=gzip`, `room_id`, etc.). O handshake direto costuma ser recusado sem assinatura/cookies válidos.
4. **Handshake WebSocket** — `tokio-tungstenite` com TLS nativo, headers `User-Agent` (configurável), `Origin: https://www.tiktok.com` e headers/cookies opcionais do assinante.
5. **Entrada na sala** — envia um `WebcastPushFrame` com `payload_type = "im_enter_room"` contendo `WebcastImEnterRoomMessage` (`room_id`, `live_id=12`, `identity=audience`, `enter_unique_id` aleatório).
6. **Heartbeat** — a cada 10 s envia `WebcastPushFrame` com `payload_type = "hb"` e `HeartBeatMessage { room_id, send_packet_seq_id }`.
7. **Leitura** — cada mensagem binária é decodificada como `PushFrame`:
   - `payload_encoding == "pb"`: payload pode estar comprimido em gzip (magic `1f 8b 08`); é descompactado e lido como `ProtoMessageFetchResult`.
   - `need_ack == true`: envia `payload_type = "ack"` com `log_id` do frame e `payload = internal_ext` em bytes.
8. **Eventos** — cada `BaseProtoMessage` do lote tem `method` (nome da mensagem) e `payload` (Protobuf) decodificados para `LiveEvent`:
   - `WebcastChatMessage` → `chat`
   - `WebcastGiftMessage` → `gift` (`quantity = repeatCount`, `combo_completed = repeatEnd != 0`, `diamonds` de `gift.diamondCount`)
   - `WebcastLikeMessage` → `like` (`count`, `total_likes`)
   - `WebcastMemberMessage` → `join`
   - `WebcastSocialMessage` → `follow` (action 1 / chave `follow`) ou `share` (action 2–5 / chave `share`)
   - `WebcastRoomUserSeqMessage` → `viewer_count`
   - `WebcastSubNotifyMessage` → `subscribe`
   - `WebcastControlMessage (action=3)` → encerra a sessão (`stream_ended`)
   - Mensagens desconhecidas são ignoradas silenciosamente.
9. **Deduplicação** — cada mensagem recebe `dedup_key = tiktok:<method>:<msgId>`; reenvios após reconexão não geram ações duplicadas.
10. **Reconexão** — qualquer erro/timeout gera estado `reconnecting` com erro visível, backoff exponencial (2, 4, 8, 16, 30 s) e nova tentativa completa (sala → assinante → socket). Se o WebSocket conectar mas nenhum frame chegar em 25 s, a conexão é considerada inválida e reconectada.

### Campos Protobuf utilizados

O codec mínimo em `src/providers/tiktok_proto.rs` declara apenas os campos necessários. Números de campo seguem os esquemas públicos do Webcast (validados contra `tiktok-live-proto` v3):

- `PushFrame`: `seq_id=1`, `log_id=2`, `payload_encoding=6`, `payload_type=7`, `payload=8`
- `ProtoMessageFetchResult`: `messages=1`, `cursor=2`, `internal_ext=5`, `heartbeat_duration=8`, `need_ack=9`
- `BaseProtoMessage`: `method=1`, `payload=2`, `msg_id=3`, `msg_type=4`
- `CommonMessageData`: `display_text=8` (usado para distinguir follow/share em `WebcastSocialMessage`)
- `User`: `id=1`, `nickname=3`, `avatar_thumb=9`, `display_id=38`, `sec_uid=46`
- `Gift`: `name=1`, `diamond_count=3`
- `WebcastGiftMessage`: `gift_id=2`, `repeat_count=5`, `combo_count=6`, `user=7`, `repeat_end=9`, `group_id=11`, `gift=15`
- `WebcastLikeMessage`: `count=2`, `total=3`, `user=5`
- `WebcastSocialMessage`: `share_type=3`, `action=4`, `follow_count=6`, `share_count=8`
- `WebcastRoomUserSeqMessage`: `total=3`, `total_user=7`
- `WebcastSubNotifyMessage`: `sub_month=4`

Campos não declarados são ignorados pelo Prost; mensagens que mudarem de schema podem falhar na decodificação e são registradas apenas em log de debug, sem derrubar a sessão.

## Assinante (signer)

O TikTok protege o handshake do Webcast com assinatura e cookies anti-bot que não são documentados oficialmente. O OpenTik **não inclui bypass**. Em vez disso, aceita um endpoint assinante configurável em **Configurações → URL do assinante TikTok** (`tiktok_signer_url`).

Contrato mínimo:

```http
GET {tiktok_signer_url}?unique_id=daybelow_live&room_id=7483920192837465&user_agent=Mozilla%2F5.0...
Accept: application/json
```

Resposta `200`:

```json
{
  "ws_url": "wss://webcast5-ws-web-lf.tiktok.com/webcast/im/push/v2/?...&signature=...",
  "cookies": "sessionid=...; tt_chain_token=...",
  "headers": { "X-Custom": "opcional" }
}
```

- `ws_url` é obrigatório e deve começar com `wss://` ou `ws://`.
- `cookies` é opcional; quando presente vira o header `Cookie`.
- `headers` é opcional; chaves só com letras/números/hífen são aceitas.
- Qualquer status diferente de `200` vira erro exibido no painel (o corpo é truncado em 300 caracteres).
- O assinante pode ser um serviço local, self-hosted ou de terceiros. Verifique os termos de uso e a conformidade antes de usar. O OpenTik não armazena cookies em disco; eles ficam em memória durante a conexão.

Exemplo de resposta de erro tratada:

```text
Erro TikTok (@canal): Assinante TikTok respondeu HTTP 401: {"message":"invalid token"}
```

## Provedor `relay`

O relay conecta a qualquer WebSocket e aceita três formatos de mensagem JSON:

### 1. Evento normalizado do OpenTik

```json
{ "type": "gift", "username": "player123", "gift_name": "Rose", "quantity": 5, "combo_completed": true }
```

Campos ausentes recebem padrões: `source` vira `relay`, `combo_completed` padrão `true` em presentes, `quantity` usa `repeat_count` ou `1`, `id` e `timestamp` são gerados. Para curtidas, envie `count` e opcionalmente `total_likes`; o servidor acumula `total_likes` a partir de `count`.

### 2. Envelope do OpenTik

```json
{ "type": "event", "data": { "type": "follow", "username": "duda" } }
```

### 3. Envelope compatível com TikFinity

```json
{
  "event": "gift",
  "data": {
    "uniqueId": "player123",
    "nickname": "Player 123",
    "giftName": "Rose",
    "giftId": 5655,
    "repeatCount": 5,
    "diamondCount": 1,
    "repeatEnd": true
  }
}
```

Mapeamento TikFinity → OpenTik:

| `event` | `type` | Campos lidos |
| --- | --- | --- |
| `gift` | `gift` | `uniqueId`, `giftName`, `giftId`, `repeatCount`/`quantity`, `diamondCount`/`diamonds`, `repeatEnd`/`comboCompleted` |
| `chat` / `comment` | `chat` | `uniqueId`, `comment`/`message`/`content` |
| `like` | `like` | `uniqueId`, `likeCount`/`count`, `totalLikeCount`/`total_likes` |
| `follow` | `follow` | `uniqueId` |
| `share` | `share` | `uniqueId` |
| `subscribe` / `sub` | `subscribe` | `uniqueId`, `subMonth` |
| `join` / `member` | `join` | `uniqueId` |
| `viewer_count` / `viewers` | `viewer_count` | `viewerCount`/`viewers`, `totalViewerCount` |

O relay reconecta com backoff exponencial (1→30 s). Eventos do relay continuam passando pelas regras locais normalmente.

## Limitações e riscos conhecidos

- **Protocolo não público:** o TikTok pode mudar campos, adicionar assinaturas ou bloquear IPs a qualquer momento. O código pode parar de funcionar sem aviso.
- **Handshake direto sem assinante:** normalmente falha. O erro orienta a configurar um assinante.
- **Assinantes de terceiros:** podem exigir chave, ter limite de conexões, custar dinheiro ou mudar de contrato. O OpenTik só fala o contrato descrito acima.
- **`follow` x `share`:** depende de `action` e da chave de texto `common.display_text.key`; se o TikTok mudar esses valores, o evento pode ser classificado incorretamente ou ignorado. Para compartilhamentos via relay/TikFinity, `event: "share"` é explícito.
- **Curtidas:** o TikTok envia lotes esporádicos; `count` é o delta do lote e `total_likes` é acumulado pelo OpenTik (usando o total informado quando maior). Pequenas diferenças em relação ao contador exibido no app são esperadas.
- **Presentes regionais/novos:** nomes e preços vêm do próprio evento; o catálogo de presets é apenas uma referência e pode divergir por região.
- **Sem envio de chat:** o OpenTik é somente leitura em relação à live; não envia mensagens, presentes ou moderação.
- **Sem gravação de cookies/credenciais:** o assinante é consultado a cada tentativa de conexão.
- **Teste real não incluído:** o codec foi validado com frames sintéticos equivalentes; não há sala ao vivo nem assinante real nos testes automatizados.

## Conformidade e uso responsável

- Respeite os Termos de Serviço do TikTok e a legislação aplicável (incluindo LGPD/GDPR quando houver dados de espectadores).
- Não use o OpenTik para spam, fraude, manipulação de métricas ou coleta massiva de dados pessoais.
- Presentes pagos não devem virar vantagem competitiva permanente em jogos competitivos; use cooldowns, limites e regras de temporada.
- O projeto não é afiliado ao TikTok, ByteDance, TikFinity ou autores de bibliotecas de protocolo.

## Solução de problemas

| Sintoma | Causa provável | Ação |
| --- | --- | --- |
| `Não foi possível descobrir a sala` | Canal offline, nome errado ou bloqueio do TikTok | Confirme a live ativa; tente `room_id` manual; teste o relay. |
| `Não foi possível abrir o WebSocket do TikTok (...)` | Handshake recusado (sem assinatura) | Configure um assinante em Configurações. |
| `WebSocket conectou mas o TikTok não enviou dados` | `ws_url` inválida, cookies ausentes/expirados | Verifique a resposta do assinante e os cookies. |
| `A live de @... foi encerrada` | `WebcastControlMessage action=3` | Normal ao terminar a transmissão. |
| Eventos aparecem, mas nenhuma ação dispara | Regras desabilitadas, filtro não casa ou cooldown | Abra **Regras**, confira filtros e use o simulador. |
| Presente com combo não dispara | Regra exige `combo_completed: true` | Envie `combo_completed: true` ou ative `combo_each`. |
| Assinante retorna 429/402 | Limite ou recurso pago do provedor | Aguarde, reduza reconexões ou use outro assinante. |

Para depurar, rode com `RUST_LOG=opentik=debug` e acompanhe o monitor de eventos no painel.
