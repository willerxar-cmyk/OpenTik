class_name OpenTikFollowTrigger
extends Node
## Nó sem código: emite `triggered(event)` quando alguém segue o canal.

signal triggered(event: Dictionary)

@export var enabled: bool = true


func _ready() -> void:
	if Engine.is_editor_hint():
		return
	var bridge := get_node_or_null("/root/OpenTik")
	if bridge == null:
		push_warning("OpenTikFollowTrigger: autoload /root/OpenTik não encontrado. Ative o plugin OpenTik LiveBridge.")
		return
	bridge.follow_received.connect(_on_follow)


func _on_follow(event: Dictionary) -> void:
	if enabled:
		triggered.emit(event)
