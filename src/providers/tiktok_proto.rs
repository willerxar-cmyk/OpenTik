//! Codec mínimo do protocolo Webcast do TikTok LIVE (Protobuf + gzip).
//!
//! Os números de campo seguem os esquemas públicos do Webcast usados por
//! bibliotecas da comunidade (TikTok-Live-Connector / tiktok-live-proto v3).
//! Apenas os campos necessários para normalizar os eventos do OpenTik são
//! declarados; campos desconhecidos são ignorados pelo Prost.

use crate::model::LiveEvent;
use flate2::read::GzDecoder;
use prost::Message;
use std::io::Read;

// ---------------------------------------------------------------------------
// Envelope e transporte
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Message)]
pub struct PushFrame {
    #[prost(uint64, tag = "1")]
    pub seq_id: u64,
    #[prost(uint64, tag = "2")]
    pub log_id: u64,
    #[prost(string, tag = "6")]
    pub payload_encoding: String,
    #[prost(string, tag = "7")]
    pub payload_type: String,
    #[prost(bytes = "vec", tag = "8")]
    pub payload: Vec<u8>,
}

#[derive(Clone, PartialEq, Message)]
pub struct ProtoMessageFetchResult {
    #[prost(message, repeated, tag = "1")]
    pub messages: Vec<BaseProtoMessage>,
    #[prost(string, tag = "2")]
    pub cursor: String,
    #[prost(int64, tag = "3")]
    pub fetch_interval: i64,
    #[prost(int64, tag = "4")]
    pub now: i64,
    #[prost(string, tag = "5")]
    pub internal_ext: String,
    #[prost(int32, tag = "6")]
    pub fetch_type: i32,
    #[prost(int64, tag = "8")]
    pub heartbeat_duration: i64,
    #[prost(bool, tag = "9")]
    pub need_ack: bool,
    #[prost(string, tag = "10")]
    pub push_server: String,
    #[prost(bool, tag = "11")]
    pub is_first: bool,
    #[prost(string, tag = "12")]
    pub history_comment_cursor: String,
    #[prost(bool, tag = "13")]
    pub history_no_more: bool,
}

#[derive(Clone, PartialEq, Message)]
pub struct BaseProtoMessage {
    #[prost(string, tag = "1")]
    pub method: String,
    #[prost(bytes = "vec", tag = "2")]
    pub payload: Vec<u8>,
    #[prost(int64, tag = "3")]
    pub msg_id: i64,
    #[prost(int32, tag = "4")]
    pub msg_type: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct HeartBeatMessage {
    #[prost(int64, tag = "1")]
    pub room_id: i64,
    #[prost(int64, tag = "2")]
    pub send_packet_seq_id: i64,
}

#[derive(Clone, PartialEq, Message)]
pub struct WebcastImEnterRoomMessage {
    #[prost(int64, tag = "1")]
    pub room_id: i64,
    #[prost(string, tag = "2")]
    pub room_tag: String,
    #[prost(string, tag = "3")]
    pub live_region: String,
    #[prost(int64, tag = "4")]
    pub live_id: i64,
    #[prost(string, tag = "5")]
    pub identity: String,
    #[prost(string, tag = "6")]
    pub cursor: String,
    #[prost(int64, tag = "7")]
    pub account_type: i64,
    #[prost(int64, tag = "8")]
    pub enter_unique_id: i64,
    #[prost(string, tag = "9")]
    pub filter_welcome_msg: String,
    #[prost(bool, tag = "10")]
    pub is_anchor_continue_keep_msg: bool,
}

// ---------------------------------------------------------------------------
// Tipos comuns
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Message)]
pub struct Text {
    #[prost(string, tag = "1")]
    pub key: String,
    #[prost(string, tag = "2")]
    pub default_pattern: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct CommonMessageData {
    #[prost(int64, tag = "2")]
    pub msg_id: i64,
    #[prost(int64, tag = "3")]
    pub room_id: i64,
    #[prost(int64, tag = "4")]
    pub create_time: i64,
    #[prost(string, tag = "7")]
    pub describe: String,
    #[prost(message, optional, tag = "8")]
    pub display_text: Option<Text>,
    #[prost(string, tag = "12")]
    pub log_id: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct Image {
    #[prost(string, repeated, tag = "1")]
    pub url_list: Vec<String>,
}

#[derive(Clone, PartialEq, Message)]
pub struct User {
    #[prost(int64, tag = "1")]
    pub id: i64,
    #[prost(string, tag = "3")]
    pub nickname: String,
    #[prost(message, optional, tag = "9")]
    pub avatar_thumb: Option<Image>,
    #[prost(string, tag = "38")]
    pub display_id: String,
    #[prost(string, tag = "46")]
    pub sec_uid: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct Gift {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(message, optional, tag = "2")]
    pub icon: Option<Image>,
    #[prost(int32, tag = "3")]
    pub diamond_count: i32,
    #[prost(int32, tag = "4")]
    pub gift_type: i32,
}

// ---------------------------------------------------------------------------
// Eventos
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Message)]
pub struct WebcastChatMessage {
    #[prost(message, optional, tag = "1")]
    pub common: Option<CommonMessageData>,
    #[prost(message, optional, tag = "2")]
    pub user: Option<User>,
    #[prost(string, tag = "3")]
    pub content: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct WebcastGiftMessage {
    #[prost(message, optional, tag = "1")]
    pub common: Option<CommonMessageData>,
    #[prost(int64, tag = "2")]
    pub gift_id: i64,
    #[prost(int32, tag = "5")]
    pub repeat_count: i32,
    #[prost(int32, tag = "6")]
    pub combo_count: i32,
    #[prost(message, optional, tag = "7")]
    pub user: Option<User>,
    #[prost(int32, tag = "9")]
    pub repeat_end: i32,
    #[prost(uint64, tag = "11")]
    pub group_id: u64,
    #[prost(message, optional, tag = "15")]
    pub gift: Option<Gift>,
}

#[derive(Clone, PartialEq, Message)]
pub struct WebcastLikeMessage {
    #[prost(message, optional, tag = "1")]
    pub common: Option<CommonMessageData>,
    #[prost(int32, tag = "2")]
    pub count: i32,
    #[prost(int64, tag = "3")]
    pub total: i64,
    #[prost(message, optional, tag = "5")]
    pub user: Option<User>,
}

#[derive(Clone, PartialEq, Message)]
pub struct WebcastMemberMessage {
    #[prost(message, optional, tag = "1")]
    pub common: Option<CommonMessageData>,
    #[prost(message, optional, tag = "2")]
    pub user: Option<User>,
    #[prost(int32, tag = "3")]
    pub member_count: i32,
    #[prost(int32, tag = "10")]
    pub action: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct WebcastSocialMessage {
    #[prost(message, optional, tag = "1")]
    pub common: Option<CommonMessageData>,
    #[prost(message, optional, tag = "2")]
    pub user: Option<User>,
    #[prost(int64, tag = "3")]
    pub share_type: i64,
    #[prost(int64, tag = "4")]
    pub action: i64,
    #[prost(int64, tag = "6")]
    pub follow_count: i64,
    #[prost(int32, tag = "8")]
    pub share_count: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct WebcastRoomUserSeqMessage {
    #[prost(message, optional, tag = "1")]
    pub common: Option<CommonMessageData>,
    #[prost(int64, tag = "3")]
    pub total: i64,
    #[prost(int64, tag = "7")]
    pub total_user: i64,
}

#[derive(Clone, PartialEq, Message)]
pub struct WebcastSubNotifyMessage {
    #[prost(message, optional, tag = "1")]
    pub common: Option<CommonMessageData>,
    #[prost(message, optional, tag = "2")]
    pub user: Option<User>,
    #[prost(int64, tag = "4")]
    pub sub_month: i64,
    #[prost(int32, tag = "5")]
    pub subscribe_type: i32,
    #[prost(int32, tag = "8")]
    pub subscribing_status: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct WebcastControlMessage {
    #[prost(message, optional, tag = "1")]
    pub common: Option<CommonMessageData>,
    #[prost(int32, tag = "2")]
    pub action: i32,
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

pub struct DecodedFrame {
    pub frame: PushFrame,
    pub result: Option<ProtoMessageFetchResult>,
}

/// Decodifica um WebcastPushFrame, descompactando gzip quando presente.
pub fn decode_push_frame(bytes: &[u8]) -> Result<DecodedFrame, String> {
    let frame = PushFrame::decode(bytes).map_err(|e| format!("PushFrame inválido: {e}"))?;
    let result = if frame.payload_encoding == "pb" && !frame.payload.is_empty() {
        let payload = if frame.payload.len() > 3
            && frame.payload[0] == 0x1f
            && frame.payload[1] == 0x8b
            && frame.payload[2] == 0x08
        {
            let mut decoder = GzDecoder::new(frame.payload.as_slice());
            let mut out = Vec::new();
            decoder
                .read_to_end(&mut out)
                .map_err(|e| format!("Falha ao descompactar payload gzip: {e}"))?;
            out
        } else {
            frame.payload.clone()
        };
        Some(
            ProtoMessageFetchResult::decode(payload.as_slice())
                .map_err(|e| format!("ProtoMessageFetchResult inválido: {e}"))?,
        )
    } else {
        None
    };
    Ok(DecodedFrame { frame, result })
}

pub fn encode_frame(payload_type: &str, payload: Vec<u8>, log_id: u64) -> Vec<u8> {
    PushFrame {
        seq_id: 0,
        log_id,
        payload_encoding: "pb".to_string(),
        payload_type: payload_type.to_string(),
        payload,
    }
    .encode_to_vec()
}

pub fn heartbeat_frame(room_id: i64, seq: i64) -> Vec<u8> {
    let payload = HeartBeatMessage {
        room_id,
        send_packet_seq_id: seq,
    }
    .encode_to_vec();
    encode_frame("hb", payload, 0)
}

pub fn enter_room_frame(room_id: i64, enter_unique_id: i64) -> Vec<u8> {
    let payload = WebcastImEnterRoomMessage {
        room_id,
        room_tag: String::new(),
        live_region: String::new(),
        live_id: 12,
        identity: "audience".to_string(),
        cursor: String::new(),
        account_type: 0,
        enter_unique_id,
        filter_welcome_msg: "0".to_string(),
        is_anchor_continue_keep_msg: false,
    }
    .encode_to_vec();
    encode_frame("im_enter_room", payload, 0)
}

pub fn ack_frame(log_id: u64, internal_ext: &str) -> Vec<u8> {
    encode_frame("ack", internal_ext.as_bytes().to_vec(), log_id)
}

fn user_parts(
    user: &Option<User>,
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    match user {
        Some(u) => {
            let username = if !u.display_id.is_empty() {
                u.display_id.clone()
            } else if !u.nickname.is_empty() {
                u.nickname.clone()
            } else {
                u.id.to_string()
            };
            let display_name = if u.nickname.is_empty() {
                username.clone()
            } else {
                u.nickname.clone()
            };
            let avatar = u
                .avatar_thumb
                .as_ref()
                .and_then(|img| img.url_list.first().cloned());
            (
                Some(username),
                Some(display_name),
                Some(u.id.to_string()),
                avatar,
            )
        }
        None => (None, None, None, None),
    }
}

fn apply_user(event: &mut LiveEvent, user: &Option<User>) {
    let (username, display_name, user_id, avatar) = user_parts(user);
    event.username = username;
    event.display_name = display_name;
    event.user_id = user_id;
    event.avatar = avatar;
}

/// Converte uma mensagem Webcast decodificada em eventos normalizados do OpenTik.
pub fn map_message(method: &str, payload: &[u8], msg_id: i64) -> Vec<LiveEvent> {
    let mut events = Vec::new();
    let dedup = if msg_id != 0 {
        Some(format!("tiktok:{method}:{msg_id}"))
    } else {
        None
    };

    match method {
        "WebcastChatMessage" => {
            if let Ok(msg) = WebcastChatMessage::decode(payload) {
                let mut ev = LiveEvent::new("chat", "tiktok");
                apply_user(&mut ev, &msg.user);
                ev.message = Some(msg.content);
                ev.dedup_key = dedup;
                events.push(ev);
            }
        }
        "WebcastGiftMessage" => {
            if let Ok(msg) = WebcastGiftMessage::decode(payload) {
                let mut ev = LiveEvent::new("gift", "tiktok");
                apply_user(&mut ev, &msg.user);
                let (gift_name, diamonds) = match &msg.gift {
                    Some(g) => (Some(g.name.clone()), Some(g.diamond_count as i64)),
                    None => (None, None),
                };
                let repeat_count = if msg.repeat_count <= 0 {
                    1
                } else {
                    msg.repeat_count as i64
                };
                ev.gift_id = Some(msg.gift_id);
                ev.gift_name = gift_name;
                ev.diamonds = diamonds;
                ev.repeat_count = Some(repeat_count);
                ev.quantity = Some(repeat_count);
                ev.combo_completed = Some(msg.repeat_end != 0);
                ev.group_id = Some(msg.group_id.to_string());
                ev.dedup_key = dedup;
                events.push(ev);
            }
        }
        "WebcastLikeMessage" => {
            if let Ok(msg) = WebcastLikeMessage::decode(payload) {
                let mut ev = LiveEvent::new("like", "tiktok");
                apply_user(&mut ev, &msg.user);
                ev.count = Some(msg.count.max(0) as i64);
                ev.total_likes = Some(msg.total.max(0));
                ev.dedup_key = dedup;
                events.push(ev);
            }
        }
        "WebcastMemberMessage" => {
            if let Ok(msg) = WebcastMemberMessage::decode(payload) {
                let mut ev = LiveEvent::new("join", "tiktok");
                apply_user(&mut ev, &msg.user);
                ev.viewers = Some(msg.member_count as i64);
                ev.dedup_key = dedup;
                events.push(ev);
            }
        }
        "WebcastSocialMessage" => {
            if let Ok(msg) = WebcastSocialMessage::decode(payload) {
                let key = msg
                    .common
                    .as_ref()
                    .and_then(|c| c.display_text.as_ref())
                    .map(|t| t.key.to_ascii_lowercase())
                    .unwrap_or_default();
                let is_follow = msg.action == 1 || key.contains("follow");
                let is_share = matches!(msg.action, 2..=5) || key.contains("share");
                let kind = if is_follow && !key.contains("share") {
                    Some("follow")
                } else if is_share {
                    Some("share")
                } else if is_follow {
                    Some("follow")
                } else {
                    None
                };
                if let Some(kind) = kind {
                    let mut ev = LiveEvent::new(kind, "tiktok");
                    apply_user(&mut ev, &msg.user);
                    ev.dedup_key = dedup;
                    events.push(ev);
                }
            }
        }
        "WebcastRoomUserSeqMessage" => {
            if let Ok(msg) = WebcastRoomUserSeqMessage::decode(payload) {
                let mut ev = LiveEvent::new("viewer_count", "tiktok");
                ev.viewers = Some(msg.total.max(0));
                ev.total_viewers = Some(if msg.total_user > 0 {
                    msg.total_user
                } else {
                    msg.total
                });
                ev.dedup_key = dedup;
                events.push(ev);
            }
        }
        "WebcastSubNotifyMessage" => {
            if let Ok(msg) = WebcastSubNotifyMessage::decode(payload) {
                let mut ev = LiveEvent::new("subscribe", "tiktok");
                apply_user(&mut ev, &msg.user);
                ev.sub_month = Some(msg.sub_month);
                ev.dedup_key = dedup;
                events.push(ev);
            }
        }
        "WebcastControlMessage" => {
            if let Ok(msg) = WebcastControlMessage::decode(payload) {
                if msg.action == 3 {
                    let mut ev = LiveEvent::new("system", "tiktok");
                    ev.detail = Some("stream_ended".to_string());
                    events.push(ev);
                }
            }
        }
        _ => {}
    }

    events
}

/// Decodifica um PushFrame completo em eventos normalizados.
/// Retorna `(eventos, stream_ended, precisa_ack, log_id, internal_ext)`.
pub struct FrameEvents {
    pub events: Vec<LiveEvent>,
    pub stream_ended: bool,
    pub needs_ack: bool,
    pub log_id: u64,
    pub internal_ext: String,
}

pub fn events_from_frame(bytes: &[u8]) -> Result<FrameEvents, String> {
    let decoded = decode_push_frame(bytes)?;
    let mut out = FrameEvents {
        events: Vec::new(),
        stream_ended: false,
        needs_ack: false,
        log_id: decoded.frame.log_id,
        internal_ext: String::new(),
    };
    if let Some(result) = decoded.result {
        out.needs_ack = result.need_ack;
        out.internal_ext = result.internal_ext.clone();
        for msg in &result.messages {
            let events = map_message(&msg.method, &msg.payload, msg.msg_id);
            for ev in events {
                if ev.detail.as_deref() == Some("stream_ended") {
                    out.stream_ended = true;
                } else {
                    out.events.push(ev);
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gzip(data: &[u8]) -> Vec<u8> {
        use flate2::write::GzEncoder;
        use flate2::Compression;
        use std::io::Write;
        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        enc.write_all(data).unwrap();
        enc.finish().unwrap()
    }

    fn frame_with(messages: Vec<BaseProtoMessage>) -> Vec<u8> {
        let result = ProtoMessageFetchResult {
            messages,
            internal_ext: "ext-123".into(),
            need_ack: true,
            ..Default::default()
        };
        let payload = gzip(&result.encode_to_vec());
        PushFrame {
            seq_id: 1,
            log_id: 99,
            payload_encoding: "pb".into(),
            payload_type: "msg".into(),
            payload,
        }
        .encode_to_vec()
    }

    fn user() -> Option<User> {
        Some(User {
            id: 42,
            nickname: "Player 123".into(),
            avatar_thumb: Some(Image {
                url_list: vec!["https://img/a.jpg".into()],
            }),
            display_id: "player123".into(),
            sec_uid: "sec".into(),
        })
    }

    #[test]
    fn decodes_chat_gift_like_social_and_viewers() {
        let chat = WebcastChatMessage {
            common: None,
            user: user(),
            content: "!fire".into(),
        }
        .encode_to_vec();
        let gift = WebcastGiftMessage {
            common: None,
            gift_id: 5655,
            repeat_count: 5,
            combo_count: 5,
            user: user(),
            repeat_end: 1,
            group_id: 7,
            gift: Some(Gift {
                name: "Rose".into(),
                icon: None,
                diamond_count: 1,
                gift_type: 1,
            }),
        }
        .encode_to_vec();
        let like = WebcastLikeMessage {
            common: None,
            count: 10,
            total: 120,
            user: user(),
        }
        .encode_to_vec();
        let follow = WebcastSocialMessage {
            common: None,
            user: user(),
            share_type: 0,
            action: 1,
            follow_count: 1,
            share_count: 0,
        }
        .encode_to_vec();
        let share = WebcastSocialMessage {
            common: Some(CommonMessageData {
                display_text: Some(Text {
                    key: "pm_mt_guidance_share".into(),
                    default_pattern: String::new(),
                }),
                ..Default::default()
            }),
            user: user(),
            share_type: 1,
            action: 0,
            follow_count: 0,
            share_count: 2,
        }
        .encode_to_vec();
        let viewers = WebcastRoomUserSeqMessage {
            common: None,
            total: 1284,
            total_user: 5000,
        }
        .encode_to_vec();

        let bytes = frame_with(vec![
            BaseProtoMessage {
                method: "WebcastChatMessage".into(),
                payload: chat,
                msg_id: 1,
                msg_type: 0,
            },
            BaseProtoMessage {
                method: "WebcastGiftMessage".into(),
                payload: gift,
                msg_id: 2,
                msg_type: 0,
            },
            BaseProtoMessage {
                method: "WebcastLikeMessage".into(),
                payload: like,
                msg_id: 3,
                msg_type: 0,
            },
            BaseProtoMessage {
                method: "WebcastSocialMessage".into(),
                payload: follow,
                msg_id: 4,
                msg_type: 0,
            },
            BaseProtoMessage {
                method: "WebcastSocialMessage".into(),
                payload: share,
                msg_id: 5,
                msg_type: 0,
            },
            BaseProtoMessage {
                method: "WebcastRoomUserSeqMessage".into(),
                payload: viewers,
                msg_id: 6,
                msg_type: 0,
            },
        ]);

        let decoded = events_from_frame(&bytes).unwrap();
        assert!(decoded.needs_ack);
        assert_eq!(decoded.log_id, 99);
        assert_eq!(decoded.internal_ext, "ext-123");
        assert_eq!(decoded.events.len(), 6);
        let kinds: Vec<&str> = decoded.events.iter().map(|e| e.kind.as_str()).collect();
        assert_eq!(
            kinds,
            vec!["chat", "gift", "like", "follow", "share", "viewer_count"]
        );

        let gift = &decoded.events[1];
        assert_eq!(gift.gift_name.as_deref(), Some("Rose"));
        assert_eq!(gift.quantity, Some(5));
        assert_eq!(gift.combo_completed, Some(true));
        assert_eq!(gift.username.as_deref(), Some("player123"));
        assert_eq!(gift.diamonds, Some(1));
        assert_eq!(gift.group_id.as_deref(), Some("7"));

        let like = &decoded.events[2];
        assert_eq!(like.count, Some(10));
        assert_eq!(like.total_likes, Some(120));

        let viewers = &decoded.events[5];
        assert_eq!(viewers.viewers, Some(1284));
        assert_eq!(viewers.total_viewers, Some(5000));
    }

    #[test]
    fn stream_end_is_flagged() {
        let control = WebcastControlMessage {
            common: None,
            action: 3,
        }
        .encode_to_vec();
        let bytes = frame_with(vec![BaseProtoMessage {
            method: "WebcastControlMessage".into(),
            payload: control,
            msg_id: 10,
            msg_type: 0,
        }]);
        let decoded = events_from_frame(&bytes).unwrap();
        assert!(decoded.stream_ended);
        assert!(decoded.events.is_empty());
    }

    #[test]
    fn builds_outbound_frames() {
        let enter = enter_room_frame(123, 456);
        let frame = PushFrame::decode(enter.as_slice()).unwrap();
        assert_eq!(frame.payload_type, "im_enter_room");
        assert_eq!(frame.payload_encoding, "pb");
        let hb = heartbeat_frame(123, 7);
        let frame = PushFrame::decode(hb.as_slice()).unwrap();
        assert_eq!(frame.payload_type, "hb");
        assert_eq!(
            HeartBeatMessage::decode(frame.payload.as_slice())
                .unwrap()
                .room_id,
            123
        );
        let ack = ack_frame(77, "cursor");
        let frame = PushFrame::decode(ack.as_slice()).unwrap();
        assert_eq!(frame.log_id, 77);
        assert_eq!(frame.payload, b"cursor");
    }
}
