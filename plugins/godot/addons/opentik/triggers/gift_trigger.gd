class_name OpenTikGiftTrigger
extends Node
## Nó sem código: emite `triggered(event)` quando um presente compatível chega.
## Conecte o sinal `triggered` a um método do seu jogo ou use um AnimationPlayer/Signal.

signal triggered(event: Dictionary)

@export var enabled: bool = true
## Nome exato do presente (sem diferenciar maiúsculas). Vazio = qualquer. Use `|` para alternativas.
@export var gift_name: String = ""
@export var min_quantity: int = 1
@export var combo_completed_only: bool = true
## Vazio = qualquer espectador; ou `@username`.
@export var username_filter: String = ""


func _ready() -> void:
	if Engine.is_editor_hint():
		return
	var bridge := get_node_or_null("/root/OpenTik")
	if bridge == null:
		push_warning("OpenTikGiftTrigger: autoload /root/OpenTik não encontrado. Ative o plugin OpenTik LiveBridge.")
		return
	bridge.gift_received.connect(_on_gift)


func _on_gift(event: Dictionary) -> void:
	if not enabled:
		return
	if combo_completed_only and event.get("combo_completed", true) == false:
		return
	var actual := str(event.get("gift_name", "")).strip_edges().to_lower()
	var filter := gift_name.strip_edges().to_lower()
	if filter != "":
		var matched := false
		for item in filter.split("|"):
			if item.strip_edges() == actual:
				matched = true
				break
		if not matched:
			return
	if int(event.get("quantity", 1)) < min_quantity:
		return
	if not _user_matches(event):
		return
	triggered.emit(event)


func _user_matches(event: Dictionary) -> bool:
	if username_filter.strip_edges() == "":
		return true
	var wanted := username_filter.strip_edges().trim_prefix("@").to_lower()
	return str(event.get("username", "")).to_lower() == wanted
