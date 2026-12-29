# TikTok LIVE provider

OpenTik talks to TikTok LIVE without depending on TikFinity. There are three providers selectable in the panel or via `POST /api/v1/connect`:

| Provider | What it does | When to use |
| --- | --- | --- |
| `simulator` | Generates local events. | Development, testing, demos. |
| `relay` | Connects to an external JSON WebSocket. | When you already have a service/signer that delivers JSON events, or to integrate another source. |
| `tiktok` | Implements the TikTok Webcast client. | Real live stream, with a compatible signer configured. |

## How the `tiktok` provider works

1. **Channel normalization** — accepts `@user`, `user` or a link `https://www.tiktok.com/@user/live`; extracts the `unique_id`.
2. **`room_id` discovery**:
   - `GET https://www.tiktok.com/api-live/user/room/?uniqueId=<id>&sourceType=54&aid=1988` (JSON; `data.user.roomId`).
   - Fallback: `GET https://www.tiktok.com/@<id>/live` and extracting `"roomId":"<digits>"`.
   - You can also provide `room_id` manually in `connect` (useful when discovery is blocked).
3. **Obtaining the WebSocket URL**:
   - If `tiktok_signer_url` is configured, OpenTik performs `GET <signer_url>?unique_id=...&room_id=...&user_agent=...` and expects JSON:
     ```json
     {
       "ws_url": "wss://webcast.../webcast/im/push/v2/?...",
       "cookies": "optional; sent as the Cookie header",
       "headers": { "X-Example": "optional" }
     }
     ```
   - Without a signer, it builds the default Webcast URL (`wss://webcast5-ws-web-lf.tiktok.com/webcast/im/push/v2/`) with browser parameters (`app_name=tiktok_web`, `aid=1988`, `live_id=12`, `identity=audience`, `resp_content_type=protobuf`, `compress=gzip`, `room_id`, etc.). The direct handshake is usually rejected without a valid signature/cookies.
4. **WebSocket handshake** — `tokio-tungstenite` with native TLS, `User-Agent` header (configurable), `Origin: https://www.tiktok.com` and optional signer headers/cookies.
5. **Room entry** — sends a `WebcastPushFrame` with `payload_type = "im_enter_room"` containing `WebcastImEnterRoomMessage` (`room_id`, `live_id=12`, `identity=audience`, random `enter_unique_id`).
6. **Heartbeat** — every 10 s sends a `WebcastPushFrame` with `payload_type = "hb"` and `HeartBeatMessage { room_id, send_packet_seq_id }`.
7. **Reading** — each binary message is decoded as a `PushFrame`:
   - `payload_encoding == "pb"`: the payload may be gzip-compressed (magic `1f 8b 08`); it is decompressed and read as `ProtoMessageFetchResult`.
   - `need_ack == true`: sends `payload_type = "ack"` with the frame's `log_id` and `payload = internal_ext` as bytes.
8. **Events** — each `BaseProtoMessage` in the batch has `method` (message name) and `payload` (Protobuf) decoded into `LiveEvent`:
   - `WebcastChatMessage` → `chat`
   - `WebcastGiftMessage` → `gift` (`quantity = repeatCount`, `combo_completed = repeatEnd != 0`, `diamonds` from `gift.diamondCount`)
   - `WebcastLikeMessage` → `like` (`count`, `total_likes`)
   - `WebcastMemberMessage` → `join`
   - `WebcastSocialMessage` → `follow` (action 1 / `follow` key) or `share` (action 2–5 / `share` key)
   - `WebcastRoomUserSeqMessage` → `viewer_count`
   - `WebcastSubNotifyMessage` → `subscribe`
   - `WebcastControlMessage (action=3)` → ends the session (`stream_ended`)
   - Unknown messages are silently ignored.
9. **Deduplication** — each message gets `dedup_key = tiktok:<method>:<msgId>`; resends after reconnection do not generate duplicate actions.
10. **Reconnection** — any error/timeout produces state `reconnecting` with the error visible, exponential backoff (2, 4, 8, 16, 30 s) and a fresh full attempt (room → signer → socket). If the WebSocket connects but no frame arrives within 25 s, the connection is considered invalid and reconnected.

### Protobuf fields used

The minimal codec in `src/providers/tiktok_proto.rs` declares only the necessary fields. Field numbers follow the public Webcast schemas (validated against `tiktok-live-proto` v3):

- `PushFrame`: `seq_id=1`, `log_id=2`, `payload_encoding=6`, `payload_type=7`, `payload=8`
- `ProtoMessageFetchResult`: `messages=1`, `cursor=2`, `internal_ext=5`, `heartbeat_duration=8`, `need_ack=9`
- `BaseProtoMessage`: `method=1`, `payload=2`, `msg_id=3`, `msg_type=4`
- `CommonMessageData`: `display_text=8` (used to distinguish follow/share in `WebcastSocialMessage`)
- `User`: `id=1`, `nickname=3`, `avatar_thumb=9`, `display_id=38`, `sec_uid=46`
- `Gift`: `name=1`, `diamond_count=3`
- `WebcastGiftMessage`: `gift_id=2`, `repeat_count=5`, `combo_count=6`, `user=7`, `repeat_end=9`, `group_id=11`, `gift=15`
- `WebcastLikeMessage`: `count=2`, `total=3`, `user=5`
- `WebcastSocialMessage`: `share_type=3`, `action=4`, `follow_count=6`, `share_count=8`
- `WebcastRoomUserSeqMessage`: `total=3`, `total_user=7`
- `WebcastSubNotifyMessage`: `sub_month=4`

Undeclared fields are ignored by Prost; messages whose schema changes may fail to decode and are only logged at debug level, without dropping the session.

## Signer

TikTok protects the Webcast handshake with signatures and anti-bot cookies that are not officially documented. OpenTik **does not include a bypass**. Instead, it accepts a configurable signer endpoint in **Settings → TikTok signer URL** (`tiktok_signer_url`).

Minimal contract:

```http
GET {tiktok_signer_url}?unique_id=daybelow_live&room_id=7483920192837465&user_agent=Mozilla%2F5.0...
Accept: application/json
```

Response `200`:

```json
{
  "ws_url": "wss://webcast5-ws-web-lf.tiktok.com/webcast/im/push/v2/?...&signature=...",
  "cookies": "sessionid=...; tt_chain_token=...",
  "headers": { "X-Custom": "optional" }
}
```

- `ws_url` is required and must start with `wss://` or `ws://`.
- `cookies` is optional; when present it becomes the `Cookie` header.
- `headers` is optional; only keys with letters/numbers/hyphen are accepted.
- Any status other than `200` becomes an error shown in the panel (the body is truncated to 300 characters).
- The signer may be a local, self-hosted or third-party service. Check the terms of use and compliance before using it. OpenTik does not store cookies on disk; they stay in memory during the connection.

Example handled error response:

```text
TikTok error (@channel): TikTok signer returned HTTP 401: {"message":"invalid token"}
```

## `relay` provider

The relay connects to any WebSocket and accepts three JSON message formats:

### 1. Normalized OpenTik event

```json
{ "type": "gift", "username": "player123", "gift_name": "Rose", "quantity": 5, "combo_completed": true }
```

Missing fields receive defaults: `source` becomes `relay`, `combo_completed` defaults to `true` on gifts, `quantity` uses `repeat_count` or `1`, `id` and `timestamp` are generated. For likes, send `count` and optionally `total_likes`; the server accumulates `total_likes` from `count`.

### 2. OpenTik envelope

```json
{ "type": "event", "data": { "type": "follow", "username": "duda" } }
```

### 3. TikFinity-compatible envelope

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

TikFinity → OpenTik mapping:

| `event` | `type` | Fields read |
| --- | --- | --- |
| `gift` | `gift` | `uniqueId`, `giftName`, `giftId`, `repeatCount`/`quantity`, `diamondCount`/`diamonds`, `repeatEnd`/`comboCompleted` |
| `chat` / `comment` | `chat` | `uniqueId`, `comment`/`message`/`content` |
| `like` | `like` | `uniqueId`, `likeCount`/`count`, `totalLikeCount`/`total_likes` |
| `follow` | `follow` | `uniqueId` |
| `share` | `share` | `uniqueId` |
| `subscribe` / `sub` | `subscribe` | `uniqueId`, `subMonth` |
| `join` / `member` | `join` | `uniqueId` |
| `viewer_count` / `viewers` | `viewer_count` | `viewerCount`/`viewers`, `totalViewerCount` |

The relay reconnects with exponential backoff (1→30 s). Relay events still go through the local rules as usual.

## Known limitations and risks

- **Non-public protocol:** TikTok may change fields, add signatures or block IPs at any time. The code may stop working without notice.
- **Direct handshake without a signer:** usually fails. The error guides you to configure a signer.
- **Third-party signers:** may require a key, have connection limits, cost money or change their contract. OpenTik only speaks the contract described above.
- **`follow` vs `share`:** depends on `action` and the text key `common.display_text.key`; if TikTok changes these values, the event may be misclassified or ignored. For shares via relay/TikFinity, `event: "share"` is explicit.
- **Likes:** TikTok sends sporadic batches; `count` is the batch delta and `total_likes` is accumulated by OpenTik (using the reported total when higher). Small differences from the counter shown in the app are expected.
- **Regional/new gifts:** names and prices come from the event itself; the preset catalog is only a reference and may differ by region.
- **No chat sending:** OpenTik is read-only with respect to the live stream; it does not send messages, gifts or moderation.
- **No cookie/credential storage:** the signer is queried on every connection attempt.
- **No real live test included:** the codec was validated with equivalent synthetic frames; there is no live room or real signer in the automated tests.

## Compliance and responsible use

- Respect TikTok's Terms of Service and applicable law (including LGPD/GDPR when viewer data is involved).
- Do not use OpenTik for spam, fraud, metric manipulation or mass collection of personal data.
- Paid gifts should not become a permanent competitive advantage in competitive games; use cooldowns, limits and season rules.
- The project is not affiliated with TikTok, ByteDance, TikFinity or the authors of protocol libraries.

## Troubleshooting

| Symptom | Probable cause | Action |
| --- | --- | --- |
| `Could not resolve the room` | Channel offline, wrong name or TikTok blocking | Confirm the live is active; try a manual `room_id`; test the relay. |
| `Could not open the TikTok WebSocket (...)` | Handshake refused (no signature) | Configure a signer in Settings. |
| `WebSocket connected but TikTok sent no data` | Invalid `ws_url`, missing/expired cookies | Check the signer response and cookies. |
| `The live from @... has ended` | `WebcastControlMessage action=3` | Normal when the broadcast ends. |
| Events appear, but no action fires | Rules disabled, filter does not match or cooldown | Open **Rules**, check filters and use the simulator. |
| Gift with combo does not fire | Rule requires `combo_completed: true` | Send `combo_completed: true` or enable `combo_each`. |
| Signer returns 429/402 | Provider rate limit or paid feature | Wait, reduce reconnections or use another signer. |

To debug, run with `RUST_LOG=opentik=debug` and watch the event monitor in the panel.
