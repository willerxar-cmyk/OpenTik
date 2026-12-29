using System;
using System.Collections.Concurrent;
using System.IO;
using System.Net.WebSockets;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using UnityEngine;
using UnityEngine.Events;

namespace OpenTik.LiveBridge
{
    [Serializable]
    public class LiveEventUnityEvent : UnityEvent<LiveEvent> { }

    /// <summary>
    /// Cliente WebSocket do OpenTik para Unity (desktop/mobile).
    /// Adicione este componente a um GameObject da cena e escute os eventos C#
    /// ou conecte UnityEvents no Inspector. Não requer pacotes externos.
    /// </summary>
    public class LiveBridgeClient : MonoBehaviour
    {
        [Header("Servidor OpenTik")]
        [SerializeField] private string serverUrl = "ws://127.0.0.1:21213/ws";
        [SerializeField] private bool connectOnStart = true;
        [SerializeField] private bool autoReconnect = true;
        [SerializeField] private float reconnectDelay = 2f;

        [Header("UnityEvents (opcional)")]
        public LiveEventUnityEvent onAnyEvent = new LiveEventUnityEvent();
        public LiveEventUnityEvent onGift = new LiveEventUnityEvent();
        public LiveEventUnityEvent onChat = new LiveEventUnityEvent();
        public LiveEventUnityEvent onAction = new LiveEventUnityEvent();
        public UnityEvent<string> onConnectionState = new UnityEvent<string>();

        /// <summary>Qualquer evento normalizado (incluindo ações).</summary>
        public event Action<LiveEvent> EventReceived;
        public event Action<LiveEvent> GiftReceived;
        public event Action<LiveEvent> ChatReceived;
        public event Action<LiveEvent> LikeReceived;
        public event Action<LiveEvent> FollowReceived;
        public event Action<LiveEvent> ShareReceived;
        public event Action<LiveEvent> SubscribeReceived;
        public event Action<LiveEvent> JoinReceived;
        public event Action<LiveEvent> ViewerCountReceived;
        public event Action<LiveEvent> ActionReceived;
        public event Action<LiveEvent> SystemReceived;
        public event Action<ConnectionStatus> ConnectionChanged;
        public event Action<bool> ServerConnectionChanged;
        public event Action<string> ErrorReceived;

        private ClientWebSocket _ws;
        private CancellationTokenSource _cts;
        private readonly ConcurrentQueue<Action> _mainQueue = new ConcurrentQueue<Action>();
        private readonly SemaphoreSlim _sendLock = new SemaphoreSlim(1, 1);
        private volatile bool _connected;
        private volatile bool _connecting;
        private volatile bool _needsReconnect;
        private volatile bool _destroyed;
        private float _nextReconnectAt;

        public bool IsServerConnected { get { return _connected; } }
        public ConnectionStatus LastConnection { get; private set; }

        public string ServerUrl
        {
            get { return serverUrl; }
            set { serverUrl = value; }
        }

        private void Start()
        {
            if (connectOnStart) BeginConnect();
        }

        private void Update()
        {
            Action action;
            while (_mainQueue.TryDequeue(out action))
            {
                try { action(); }
                catch (Exception ex) { Debug.LogException(ex, this); }
            }
            if (_needsReconnect && autoReconnect && !_destroyed && !_connecting && !_connected && Time.unscaledTime >= _nextReconnectAt)
            {
                BeginConnect();
            }
        }

        private void OnDestroy()
        {
            Shutdown();
        }

        private void OnApplicationQuit()
        {
            Shutdown();
        }

        private void Shutdown()
        {
            _destroyed = true;
            _needsReconnect = false;
            CloseSocket();
        }

        /// <summary>Conecta (ou reconecta) ao WebSocket local do OpenTik.</summary>
        public void Connect()
        {
            _needsReconnect = true;
            _nextReconnectAt = 0f;
            BeginConnect();
        }

        public void Disconnect()
        {
            _needsReconnect = false;
            CloseSocket();
        }

        private void CloseSocket()
        {
            try { if (_cts != null) _cts.Cancel(); } catch { }
            try { if (_ws != null) _ws.Abort(); } catch { }
            try { if (_ws != null) _ws.Dispose(); } catch { }
            _ws = null;
            _cts = null;
            _connecting = false;
            if (_connected)
            {
                _connected = false;
                _mainQueue.Enqueue(() => { if (ServerConnectionChanged != null) ServerConnectionChanged(false); });
            }
        }

        private void BeginConnect()
        {
            if (_destroyed || _connecting || _connected) return;
            _connecting = true;
            _needsReconnect = false;
            _nextReconnectAt = Time.unscaledTime + Mathf.Max(0.5f, reconnectDelay);
            _ = ConnectAsync();
        }

        private async Task ConnectAsync()
        {
            ClientWebSocket ws = null;
            CancellationTokenSource cts = null;
            try
            {
                cts = new CancellationTokenSource();
                ws = new ClientWebSocket();
                ws.Options.KeepAliveInterval = TimeSpan.FromSeconds(20);
                await ws.ConnectAsync(new Uri(serverUrl), cts.Token).ConfigureAwait(false);
                _ws = ws;
                _cts = cts;
                _connecting = false;
                _connected = true;
                _mainQueue.Enqueue(() => { if (ServerConnectionChanged != null) ServerConnectionChanged(true); });
                var token = cts.Token;
                _ = Task.Run(() => ReceiveLoopAsync(ws, token));
            }
            catch (Exception ex)
            {
                try { if (ws != null) ws.Dispose(); } catch { }
                try { if (cts != null) cts.Dispose(); } catch { }
                _connecting = false;
                _connected = false;
                _needsReconnect = true;
                var message = "Falha ao conectar ao OpenTik: " + ex.Message;
                _mainQueue.Enqueue(() => { if (ErrorReceived != null) ErrorReceived(message); });
            }
        }

        private async Task ReceiveLoopAsync(ClientWebSocket ws, CancellationToken token)
        {
            var buffer = new byte[16 * 1024];
            var ms = new MemoryStream();
            try
            {
                while (!token.IsCancellationRequested && ws.State == WebSocketState.Open)
                {
                    WebSocketReceiveResult result;
                    do
                    {
                        result = await ws.ReceiveAsync(new ArraySegment<byte>(buffer), token).ConfigureAwait(false);
                        if (result.MessageType == WebSocketMessageType.Close)
                        {
                            HandleClosedAsync();
                            return;
                        }
                        ms.Write(buffer, 0, result.Count);
                    }
                    while (!result.EndOfMessage);

                    if (result.MessageType == WebSocketMessageType.Text)
                    {
                        var text = Encoding.UTF8.GetString(ms.GetBuffer(), 0, (int)ms.Length);
                        _mainQueue.Enqueue(() => HandleMessage(text));
                    }
                    ms.SetLength(0);
                }
                HandleClosedAsync();
            }
            catch (OperationCanceledException)
            {
                // fechamento normal
            }
            catch (Exception ex)
            {
                if (!token.IsCancellationRequested)
                {
                    var message = "WebSocket: " + ex.Message;
                    _mainQueue.Enqueue(() => { if (ErrorReceived != null) ErrorReceived(message); });
                }
                HandleClosedAsync();
            }
            finally
            {
                try { ms.Dispose(); } catch { }
            }
        }

        private void HandleClosedAsync()
        {
            var wasConnected = _connected;
            _connected = false;
            if (!_destroyed) _needsReconnect = true;
            if (wasConnected)
            {
                _mainQueue.Enqueue(() =>
                {
                    _nextReconnectAt = Time.unscaledTime + Mathf.Max(0.5f, reconnectDelay);
                    if (ServerConnectionChanged != null) ServerConnectionChanged(false);
                });
            }
        }

        private void HandleMessage(string json)
        {
            string type;
            string dataJson;
            if (!JsonEnvelope.TrySplit(json, out type, out dataJson)) return;

            switch (type)
            {
                case "hello":
                {
                    var hello = JsonUtility.FromJson<HelloData>(dataJson);
                    if (hello != null && hello.status != null && hello.status.connection != null) ApplyConnection(hello.status.connection);
                    break;
                }
                case "status":
                {
                    var status = JsonUtility.FromJson<StatusResponse>(dataJson);
                    if (status != null && status.connection != null) ApplyConnection(status.connection);
                    break;
                }
                case "event":
                {
                    var evt = JsonUtility.FromJson<LiveEvent>(dataJson);
                    if (evt != null) DispatchEvent(evt);
                    break;
                }
                case "ack":
                {
                    var ack = JsonUtility.FromJson<AckData>(dataJson);
                    if (ack != null && !ack.ok)
                    {
                        var message = (ack.command ?? "comando") + ": " + (ack.error ?? "falhou");
                        Debug.LogWarning("[OpenTik] " + message, this);
                        if (ErrorReceived != null) ErrorReceived(message);
                    }
                    break;
                }
                case "pong":
                    break;
                default:
                    // rules, music etc. podem ser consultados via REST ou pelo painel.
                    break;
            }
        }

        private void ApplyConnection(ConnectionStatus connection)
        {
            LastConnection = connection;
            if (ConnectionChanged != null) ConnectionChanged(connection);
            if (onConnectionState != null) onConnectionState.Invoke(connection.state ?? "");
        }

        private void DispatchEvent(LiveEvent evt)
        {
            if (EventReceived != null) EventReceived(evt);
            if (onAnyEvent != null) onAnyEvent.Invoke(evt);
            switch (evt.type)
            {
                case "gift":
                    if (GiftReceived != null) GiftReceived(evt);
                    if (onGift != null) onGift.Invoke(evt);
                    break;
                case "chat":
                    if (ChatReceived != null) ChatReceived(evt);
                    if (onChat != null) onChat.Invoke(evt);
                    break;
                case "like":
                    if (LikeReceived != null) LikeReceived(evt);
                    break;
                case "follow":
                    if (FollowReceived != null) FollowReceived(evt);
                    break;
                case "share":
                    if (ShareReceived != null) ShareReceived(evt);
                    break;
                case "subscribe":
                    if (SubscribeReceived != null) SubscribeReceived(evt);
                    break;
                case "join":
                    if (JoinReceived != null) JoinReceived(evt);
                    break;
                case "viewer_count":
                    if (ViewerCountReceived != null) ViewerCountReceived(evt);
                    break;
                case "action":
                    if (ActionReceived != null) ActionReceived(evt);
                    if (onAction != null) onAction.Invoke(evt);
                    break;
                case "system":
                    if (SystemReceived != null) SystemReceived(evt);
                    break;
            }
        }

        // -------------------------------------------------------------------
        // Envio de comandos
        // -------------------------------------------------------------------

        public void SendCommand(string commandType, string dataJson)
        {
            if (!_connected || _ws == null || _ws.State != WebSocketState.Open)
            {
                Debug.LogWarning("[OpenTik] WebSocket não conectado; comando ignorado: " + commandType, this);
                return;
            }
            var payload = "{\"type\":\"" + Escape(commandType) + "\",\"data\":" + (string.IsNullOrEmpty(dataJson) ? "{}" : dataJson) + "}";
            _ = SendTextAsync(payload);
        }

        private async Task SendTextAsync(string text)
        {
            var ws = _ws;
            if (ws == null) return;
            var cts = _cts;
            var token = cts != null ? cts.Token : CancellationToken.None;
            await _sendLock.WaitAsync().ConfigureAwait(false);
            try
            {
                if (ws.State == WebSocketState.Open)
                {
                    var bytes = Encoding.UTF8.GetBytes(text);
                    await ws.SendAsync(new ArraySegment<byte>(bytes), WebSocketMessageType.Text, true, token).ConfigureAwait(false);
                }
            }
            catch (Exception ex)
            {
                var message = "Falha ao enviar comando: " + ex.Message;
                _mainQueue.Enqueue(() => { if (ErrorReceived != null) ErrorReceived(message); });
            }
            finally
            {
                _sendLock.Release();
            }
        }

        /// <summary>Conecta o servidor a uma live: provider = "tiktok" | "simulator" | "relay".</summary>
        public void ConnectChannel(string provider, string channel, string roomId = null)
        {
            var data = "{\"provider\":\"" + Escape(provider) + "\",\"channel\":\"" + Escape(channel) + "\"";
            if (!string.IsNullOrEmpty(roomId)) data += ",\"room_id\":\"" + Escape(roomId) + "\"";
            data += "}";
            SendCommand("connect", data);
        }

        public void DisconnectChannel()
        {
            SendCommand("disconnect", "{}");
        }

        /// <summary>Envia um JSON de evento diretamente para o simulador do servidor.</summary>
        public void SendSimulate(string eventJson)
        {
            SendCommand("simulate", eventJson);
        }

        public void SimulateGift(string username, string giftName, long quantity = 1, bool comboCompleted = true)
        {
            SendSimulate("{\"type\":\"gift\",\"username\":\"" + Escape(username) + "\",\"gift_name\":\"" + Escape(giftName)
                + "\",\"quantity\":" + quantity + ",\"combo_completed\":" + (comboCompleted ? "true" : "false") + "}");
        }

        public void SimulateChat(string username, string message)
        {
            SendSimulate("{\"type\":\"chat\",\"username\":\"" + Escape(username) + "\",\"message\":\"" + Escape(message) + "\"}");
        }

        public void SimulateLike(string username, long count = 100)
        {
            SendSimulate("{\"type\":\"like\",\"username\":\"" + Escape(username) + "\",\"count\":" + count + "}");
        }

        public void SimulateFollow(string username)
        {
            SendSimulate("{\"type\":\"follow\",\"username\":\"" + Escape(username) + "\"}");
        }

        public static string Escape(string value)
        {
            if (value == null) return "";
            return value.Replace("\\", "\\\\").Replace("\"", "\\\"").Replace("\n", "\\n").Replace("\r", "\\r").Replace("\t", "\\t");
        }
    }
}
