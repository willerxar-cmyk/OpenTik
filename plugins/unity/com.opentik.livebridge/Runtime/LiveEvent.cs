using System;

namespace OpenTik.LiveBridge
{
    /// <summary>
    /// Evento normalizado do OpenTik. Os campos opcionais chegam omitidos no JSON
    /// e ficam com o valor padrão (null / 0 / false).
    /// </summary>
    [Serializable]
    public class LiveEvent
    {
        public string id;
        /// <summary>gift, chat, like, follow, share, subscribe, join, viewer_count, action ou system.</summary>
        public string type;
        public string source;
        public long timestamp;

        public string username;
        public string display_name;
        public string user_id;
        public string avatar;

        // Presente
        public long gift_id;
        public string gift_name;
        public long diamonds;
        public long quantity;
        public long repeat_count;
        public bool combo_completed;
        public string group_id;

        // Chat
        public string message;

        // Curtidas
        public long count;
        public long total_likes;

        // Plateia
        public long viewers;
        public long total_viewers;
        public long sub_month;

        // Ações de regra
        public string action;
        public string target;
        public long amount;
        public string text;
        public string rule_id;
        public string rule_name;

        public string detail;
    }

    [Serializable]
    public class Stats
    {
        public long events_total;
        public long events_per_minute;
        public long gifts;
        public long diamonds;
        public long likes;
        public long follows;
        public long shares;
        public long subscribers;
        public long joins;
        public long unique_viewers;
        public long viewers_online;
        public long total_viewers;
        public long actions_fired;
    }

    [Serializable]
    public class ConnectionStatus
    {
        /// <summary>disconnected, connecting, connected, reconnecting ou error.</summary>
        public string state;
        public string provider;
        public string channel;
        public string room_id;
        public long since;
        public string error;
        public int reconnects;
    }

    [Serializable]
    public class StatusResponse
    {
        public ConnectionStatus connection;
        public Stats stats;
    }

    [Serializable]
    public class HelloData
    {
        public StatusResponse status;
    }

    [Serializable]
    public class AckData
    {
        public string command;
        public bool ok;
        public string error;
    }
}
