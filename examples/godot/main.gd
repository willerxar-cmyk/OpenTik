extends Node2D
## Exemplo mínimo Godot 4 do plugin OpenTik.
##
## 1. Rode o servidor OpenTik (`cargo run` na raiz do repositório).
## 2. Abra este projeto no Godot 4 e pressione Play (F6/F5).
## 3. Pressione ESPAÇO para ativar o modo simulador no servidor.
## 4. Pressione 1 (Rose), 2 (Lion), 3 (!fire) ou 4 (100 curtidas) para simular.
##    As regras do OpenTik geram eventos `action` que este script transforma em estado do jogo.

var hp: float = 100.0
var slimes: int = 0
var bosses: int = 0
var coins: int = 0
var log_lines: Array[String] = []


func _ready() -> void:
	OpenTik.bridge_connected.connect(_on_bridge_connected)
	OpenTik.bridge_disconnected.connect(func() -> void: _log("Desconectado do servidor OpenTik. Tentando reconectar..."))
	OpenTik.connection_status_changed.connect(_on_connection_status)
	OpenTik.server_error.connect(func(message: String) -> void: _log("Erro: " + message))
	OpenTik.gift_received.connect(_on_gift)
	OpenTik.chat_received.connect(_on_chat)
	OpenTik.follow_received.connect(_on_follow)
	OpenTik.action_received.connect(_on_action)
	_log("Pressione ESPAÇO para conectar ao simulador. 1=Rose 2=Lion 3=!fire 4=100 curtidas")


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		match event.keycode:
			KEY_SPACE:
				OpenTik.connect_channel("simulator", "godot-example")
				_log("Conectando ao simulador...")
			KEY_1:
				OpenTik.simulate({"type": "gift", "username": "dev_godot", "gift_name": "Rose", "quantity": 1})
			KEY_2:
				OpenTik.simulate({"type": "gift", "username": "dev_godot", "gift_name": "Lion", "quantity": 1})
			KEY_3:
				OpenTik.simulate({"type": "chat", "username": "dev_godot", "message": "!fire"})
			KEY_4:
				OpenTik.simulate({"type": "like", "username": "dev_godot", "count": 100})
			KEY_5:
				OpenTik.simulate({"type": "follow", "username": "novo_seguidor"})


func _on_bridge_connected() -> void:
	_log("WebSocket local conectado.")


func _on_connection_status(connection: Dictionary) -> void:
	_log("Sessão: %s (%s)" % [str(connection.get("state", "?")), str(connection.get("provider", ""))])


func _on_gift(event: Dictionary) -> void:
	if event.get("combo_completed", true) == false:
		_log("Combo em andamento: %s x%s" % [str(event.get("gift_name", "?")), str(event.get("quantity", 1))])
		return
	_log("Presente: %s x%s de @%s" % [str(event.get("gift_name", "?")), str(event.get("quantity", 1)), str(event.get("username", "?"))])


func _on_chat(event: Dictionary) -> void:
	_log("Chat @%s: %s" % [str(event.get("username", "?")), str(event.get("message", ""))])


func _on_follow(event: Dictionary) -> void:
	_log("Novo seguidor: @%s" % str(event.get("username", "?")))


func _on_action(event: Dictionary) -> void:
	var kind := str(event.get("action", ""))
	var target := str(event.get("target", ""))
	var amount := int(event.get("amount", 0))
	match kind:
		"spawn":
			match target:
				"slime":
					slimes += maxi(amount, 1)
				"void_dragon", "boss":
					bosses += maxi(amount, 1)
				_:
					_log("Spawn: %s x%d" % [target, amount])
		"heal":
			hp = minf(100.0, hp + float(amount))
			_log("Cura +%d (HP %.0f/100)" % [amount, hp])
		"damage":
			hp = maxf(0.0, hp - float(amount))
			_log("Dano -%d (HP %.0f/100)" % [amount, hp])
		"give_coins":
			coins += amount
			_log("Moedas +%d (total %d)" % [amount, coins])
		"command":
			if target == "fireball":
				_log("Bola de fogo lançada por @%s!" % str(event.get("username", "?")))
			elif target == "multiply_enemies":
				slimes = maxi(slimes * maxi(amount, 2), slimes)
				_log("Inimigos multiplicados x%d!" % maxi(amount, 2))
			else:
				_log("Comando: %s" % target)
		_:
			_log("Ação %s → %s (%d)" % [kind, target, amount])


func _log(text: String) -> void:
	log_lines.push_front("%s  %s" % [Time.get_time_string_from_system(), text])
	if log_lines.size() > 9:
		log_lines.resize(9)


func _process(_delta: float) -> void:
	queue_redraw()


func _draw() -> void:
	var font := ThemeDB.fallback_font
	var size := get_viewport_rect().size
	draw_rect(Rect2(Vector2.ZERO, size), Color("#07090f"))
	draw_circle(Vector2(size.x * 0.12, -40), 260, Color(1.0, 0.23, 0.55, 0.10))
	draw_circle(Vector2(size.x * 0.9, 30), 240, Color(0.24, 0.9, 0.77, 0.08))

	draw_string(font, Vector2(44, 64), "OpenTik", HORIZONTAL_ALIGNMENT_LEFT, -1, 34, Color("#f2f5fb"))
	draw_string(font, Vector2(190, 64), "/ Godot 4", HORIZONTAL_ALIGNMENT_LEFT, -1, 22, Color("#ff3b8d"))
	draw_string(font, Vector2(44, 94), "Exemplo de integração em tempo real — servidor Rust local, sem TikFinity.", HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("#8d97ae"))

	var session := OpenTik.get_connection()
	var state_text := str(session.get("state", "disconnected"))
	var provider_text := str(session.get("provider", ""))
	var online := OpenTik.is_server_connected()
	draw_string(font, Vector2(44, 136), "WebSocket: %s" % ("conectado" if online else "desconectado"), HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("#3ee6c4") if online else Color("#ff6275"))
	draw_string(font, Vector2(260, 136), "Sessão: %s %s" % [state_text, provider_text], HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("#8d97ae"))

	# Cartões de estado do jogo
	var cards := [
		["HP", "%.0f / 100" % hp, Color("#ff3b8d")],
		["Slimes", str(slimes), Color("#3ee6c4")],
		["Chefes", str(bosses), Color("#ffc266")],
		["Moedas", str(coins), Color("#9387ff")],
	]
	for i in cards.size():
		var x := 44.0 + float(i) * 228.0
		draw_style_box(_card_style(), Rect2(x, 170, 212, 100))
		draw_string(font, Vector2(x + 18, 198), str(cards[i][0]).to_upper(), HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color("#8d97ae"))
		draw_string(font, Vector2(x + 18, 240), str(cards[i][1]), HORIZONTAL_ALIGNMENT_LEFT, -1, 30, cards[i][2])

	# Log
	draw_style_box(_card_style(), Rect2(44, 296, size.x - 88, size.y - 344))
	draw_string(font, Vector2(64, 328), "EVENTOS", HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color("#8d97ae"))
	var y := 358.0
	for line in log_lines:
		draw_string(font, Vector2(64, y), line, HORIZONTAL_ALIGNMENT_LEFT, size.x - 128, 14, Color("#dce3f1"))
		y += 24.0


func _card_style() -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = Color("#101522")
	box.border_color = Color(0.58, 0.64, 0.72, 0.16)
	box.set_border_width_all(1)
	box.set_corner_radius_all(16)
	return box
