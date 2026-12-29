class_name OpenTikLiveBridge
extends Node
## Cliente WebSocket do OpenTik (autoload `OpenTik`).
##
## Uso típico:
## [codeblock]
## extends Node3D
##
## func _ready() -> void:
##     OpenTik.gift_received.connect(_on_gift)
##     OpenTik.chat_received.connect(_on_chat)
##     OpenTik.follow_received.connect(_on_follow)
##     OpenTik.connect_channel("tiktok", "@daybelow_live")
##
## func _on_gift(event: Dictionary) -> void:
##     if event.get("gift_name", "") == "Rose" and event.get("combo_completed", false):
##         spawn_enemy("slime", int(event.get("quantity", 1)))
## [/codeblock]
##
## O autoload tenta reconectar sozinho ao servidor local. Quando `action_received`
## chega, o campo `action` traz o tipo (`spawn`, `heal`, `damage`, `command`...),
## `target` o alvo e `amount` o valor definidos na regra.

signal bridge_connected
signal bridge_disconnected
signal connection_status_changed(connection: Dictionary)
signal event_received(event: Dictionary)
signal gift_received(event: Dictionary)
signal chat_received(event: Dictionary)
signal like_received(event: Dictionary)
signal follow_received(event: Dictionary)
signal share_received(event: Dictionary)
signal subscribe_received(event: Dictionary)
signal join_received(event: Dictionary)
signal viewer_count_received(event: Dictionary)
signal action_received(event: Dictionary)
signal system_received(event: Dictionary)
signal rules_updated(rules: Array)
signal music_updated(music: Dictionary)
signal server_error(message: String)

@export var server_url: String = "ws://127.0.0.1:21213/ws"
@export var auto_reconnect: bool = true
@export var reconnect_interval: float = 2.0
@export var log_events: bool = false

var _peer: WebSocketPeer = null
var _server_open: bool = false
var _want_open: bool = true
var _retry_at: float = 0.0
var _pending_connect: Dictionary = {}
var _connection: Dictionary = {}


func _ready() -> void:
	set_process(true)
	_open_socket()


func _open_socket() -> void:
	if _peer != null:
		return
	_peer = WebSocketPeer.new()
	var err: int = _peer.connect_to_url(server_url)
	if err != OK:
		_peer = null
		_retry_at = _now() + maxf(reconnect_interval, 0.5)
		server_error.emit("Não foi possível iniciar o WebSocket (%s)." % err)


func _process(_delta: float) -> void:
	if _peer == null:
		if _want_open and auto_reconnect and _now() >= _retry_at:
			_open_socket()
		return

	_peer.poll()
	var state: int = _peer.get_ready_state()

	if state == WebSocketPeer.STATE_OPEN:
		if not _server_open:
			_server_open = true
			_retry_at = 0.0
			bridge_connected.emit()
			if not _pending_connect.is_empty():
				send_command("connect", _pending_connect)
		while _peer.get_available_packet_count() > 0:
			var packet: PackedByteArray = _peer.get_packet()
			_handle_packet(packet.get_string_from_utf8())
	elif state == WebSocketPeer.STATE_CLOSED:
		if _server_open:
			bridge_disconnected.emit()
		_server_open = false
		_peer = null
		_retry_at = _now() + maxf(reconnect_interval, 0.5)


func _now() -> float:
	return Time.get_ticks_msec() / 1000.0


## Envia um comando JSON para o servidor: {"type": command, "data": data}.
func send_command(command: String, data: Dictionary = {}) -> bool:
	if _peer == null or _peer.get_ready_state() != WebSocketPeer.STATE_OPEN:
		if command == "connect":
			_pending_connect = data.duplicate(true)
		return false
	_peer.send_text(JSON.stringify({"type": command, "data": data}))
	return true


## Conecta o servidor a uma live. `provider`: "tiktok", "simulator" ou "relay".
## `channel`: "@usuario" / link da live, "simulator" ou "ws://..." para relay.
func connect_channel(provider: String, channel: String, room_id: String = "") -> void:
	_pending_connect = {"provider": provider, "channel": channel}
	if room_id != "":
		_pending_connect["room_id"] = room_id
	if not _want_open:
		_want_open = true
	if not send_command("connect", _pending_connect):
		if _peer == null:
			_retry_at = 0.0


## Encerra a conexão ativa com a live (o WebSocket local continua aberto).
func disconnect_channel() -> void:
	_pending_connect = {}
	send_command("disconnect")


## Envia um evento de simulação, ex.: {"type":"gift","username":"player","gift_name":"Rose","quantity":1}
func simulate(event: Dictionary) -> bool:
	return send_command("simulate", event)


func is_server_connected() -> bool:
	return _server_open


func get_connection() -> Dictionary:
	return _connection.duplicate(true)


func _handle_packet(text: String) -> void:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		return
	var message: Dictionary = parsed
	var kind: String = str(message.get("type", ""))
	var data: Variant = message.get("data", {})

	match kind:
		"hello":
			if typeof(data) == TYPE_DICTIONARY:
				var hello: Dictionary = data
				if typeof(hello.get("status", null)) == TYPE_DICTIONARY:
					_emit_connection(hello["status"])
				if typeof(hello.get("rules", null)) == TYPE_ARRAY:
					rules_updated.emit(hello["rules"])
				if typeof(hello.get("music", null)) == TYPE_DICTIONARY:
					music_updated.emit(hello["music"])
		"event":
			if typeof(data) == TYPE_DICTIONARY:
				_emit_event(data)
		"status":
			if typeof(data) == TYPE_DICTIONARY:
				_emit_connection(data)
		"rules":
			if typeof(data) == TYPE_ARRAY:
				rules_updated.emit(data)
		"music":
			if typeof(data) == TYPE_DICTIONARY:
				music_updated.emit(data)
		"ack":
			if typeof(data) == TYPE_DICTIONARY and data.get("ok", true) == false:
				server_error.emit("%s: %s" % [str(data.get("command", "comando")), str(data.get("error", "falhou"))])
		"pong":
			pass


func _emit_connection(status: Dictionary) -> void:
	if typeof(status.get("connection", null)) == TYPE_DICTIONARY:
		_connection = status["connection"]
		connection_status_changed.emit(_connection.duplicate(true))


func _emit_event(event: Dictionary) -> void:
	event_received.emit(event)
	var kind: String = str(event.get("type", ""))
	if log_events:
		print("[OpenTik] ", kind, " ", event)
	match kind:
		"gift": gift_received.emit(event)
		"chat": chat_received.emit(event)
		"like": like_received.emit(event)
		"follow": follow_received.emit(event)
		"share": share_received.emit(event)
		"subscribe": subscribe_received.emit(event)
		"join": join_received.emit(event)
		"viewer_count": viewer_count_received.emit(event)
		"action": action_received.emit(event)
		"system": system_received.emit(event)
