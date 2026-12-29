@tool
extends EditorPlugin
## Registra o autoload `OpenTik` enquanto o plugin estiver ativo.
## O autoload expõe signals, conexão WebSocket, reconexão e simulação para o jogo.

const AUTOLOAD_NAME := "OpenTik"
const AUTOLOAD_PATH := "res://addons/opentik/livebridge.gd"


func _enter_tree() -> void:
	add_autoload_singleton(AUTOLOAD_NAME, AUTOLOAD_PATH)


func _exit_tree() -> void:
	remove_autoload_singleton(AUTOLOAD_NAME)
