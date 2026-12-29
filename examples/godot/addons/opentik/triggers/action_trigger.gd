class_name OpenTikActionTrigger
extends Node
## Nó sem código: emite `triggered(event)` para ações geradas pelas regras do OpenTik.
## Ex.: `action_filter = "spawn"` e `target_filter = "slime|void_dragon"`.

signal triggered(event: Dictionary)

@export var enabled: bool = true
## Vazio = qualquer ação (spawn, heal, damage, command...). Alternativas com `|`.
@export var action_filter: String = ""
## Vazio = qualquer alvo. Alternativas com `|`.
@export var target_filter: String = ""


func _ready() -> void:
	if Engine.is_editor_hint():
		return
	var bridge := get_node_or_null("/root/OpenTik")
	if bridge == null:
		push_warning("OpenTikActionTrigger: autoload /root/OpenTik não encontrado. Ative o plugin OpenTik LiveBridge.")
		return
	bridge.action_received.connect(_on_action)


func _on_action(event: Dictionary) -> void:
	if not enabled:
		return
	if not _matches(action_filter, str(event.get("action", ""))):
		return
	if not _matches(target_filter, str(event.get("target", ""))):
		return
	triggered.emit(event)


func _matches(filter: String, actual: String) -> bool:
	var clean := filter.strip_edges().to_lower()
	if clean == "":
		return true
	var value := actual.strip_edges().to_lower()
	for item in clean.split("|"):
		if item.strip_edges() == value:
			return true
	return false
