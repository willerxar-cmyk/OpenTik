class_name OpenTikChatTrigger
extends Node
## Nó sem código: emite `triggered(event)` para comandos de chat.
## Ex.: `!fire` (igualdade, sem diferenciar maiúsculas), `!fire*` (prefixo), `!heal|!vida` (alternativas).

signal triggered(event: Dictionary)

@export var enabled: bool = true
## Vazio = qualquer mensagem. Use `|` para alternativas e `*` no final para prefixo.
@export var command: String = "!fire"
## Vazio = qualquer espectador; ou `@username`.
@export var username_filter: String = ""


func _ready() -> void:
	if Engine.is_editor_hint():
		return
	var bridge := get_node_or_null("/root/OpenTik")
	if bridge == null:
		push_warning("OpenTikChatTrigger: autoload /root/OpenTik não encontrado. Ative o plugin OpenTik LiveBridge.")
		return
	bridge.chat_received.connect(_on_chat)


func _on_chat(event: Dictionary) -> void:
	if not enabled:
		return
	if not _user_matches(event):
		return
	var filter := command.strip_edges().to_lower()
	if filter == "":
		triggered.emit(event)
		return
	var message := str(event.get("message", "")).strip_edges().to_lower()
	for item in filter.split("|"):
		var alt := item.strip_edges()
		if alt == "":
			continue
		if alt.ends_with("*"):
			if message.begins_with(alt.trim_suffix("*")):
				triggered.emit(event)
				return
		elif message == alt:
			triggered.emit(event)
			return


func _user_matches(event: Dictionary) -> bool:
	if username_filter.strip_edges() == "":
		return true
	var wanted := username_filter.strip_edges().trim_prefix("@").to_lower()
	return str(event.get("username", "")).to_lower() == wanted
