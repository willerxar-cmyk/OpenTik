class_name OpenTikLikeTrigger
extends Node
## Nó sem código: emite `triggered(event)` a cada marco de curtidas (ex.: a cada 100).
## Usa o `total_likes` acumulado enviado pelo OpenTik e o `count` do lote atual.

signal triggered(event: Dictionary)

@export var enabled: bool = true
@export var milestone: int = 100

var _last_total: int = -1


func _ready() -> void:
	if Engine.is_editor_hint():
		return
	var bridge := get_node_or_null("/root/OpenTik")
	if bridge == null:
		push_warning("OpenTikLikeTrigger: autoload /root/OpenTik não encontrado. Ative o plugin OpenTik LiveBridge.")
		return
	bridge.like_received.connect(_on_like)


func _on_like(event: Dictionary) -> void:
	if not enabled:
		return
	var step := maxi(milestone, 1)
	var total := maxi(int(event.get("total_likes", 0)), 0)
	var delta := maxi(int(event.get("count", 0)), 0)
	if _last_total < 0 or total < _last_total:
		_last_total = maxi(total - delta, 0)
	var previous := _last_total
	_last_total = total
	var crossings := int(floor(float(total) / float(step))) - int(floor(float(previous) / float(step)))
	for i in range(maxi(crossings, 0)):
		triggered.emit(event)
