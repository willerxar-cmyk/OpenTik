class_name OpenTikActionManager
extends Node
## Encaminha eventos `action` das regras do OpenTik para um método do seu jogo.
##
## Exemplo: adicione este nó na cena, aponte `target_path` para o seu World/Main
## e implemente `func on_live_action(event: Dictionary) -> void`.

signal forwarded(event: Dictionary)

@export var target_path: NodePath
@export var method_name: StringName = &"on_live_action"
## Vazio = todas as ações. Alternativas com `|` (ex.: `spawn|heal`).
@export var action_filter: String = ""


func _ready() -> void:
	if Engine.is_editor_hint():
		return
	var bridge := get_node_or_null("/root/OpenTik")
	if bridge == null:
		push_warning("OpenTikActionManager: autoload /root/OpenTik não encontrado. Ative o plugin OpenTik LiveBridge.")
		return
	bridge.action_received.connect(_on_action)


func _on_action(event: Dictionary) -> void:
	if not _matches(action_filter, str(event.get("action", ""))):
		return
	forwarded.emit(event)
	if target_path == NodePath(""):
		return
	var target := get_node_or_null(target_path)
	if target == null:
		push_warning("OpenTikActionManager: alvo não encontrado: %s" % target_path)
		return
	if target.has_method(method_name):
		target.call(method_name, event)
	else:
		push_warning("OpenTikActionManager: %s não possui o método %s" % [target.name, method_name])


func _matches(filter: String, actual: String) -> bool:
	var clean := filter.strip_edges().to_lower()
	if clean == "":
		return true
	var value := actual.strip_edges().to_lower()
	for item in clean.split("|"):
		if item.strip_edges() == value:
			return true
	return false
