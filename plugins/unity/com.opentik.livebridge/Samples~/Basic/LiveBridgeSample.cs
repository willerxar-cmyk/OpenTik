using OpenTik.LiveBridge;
using UnityEngine;

namespace OpenTik.LiveBridge.Samples
{
    /// <summary>
    /// Exemplo: adicione este componente a um GameObject e arraste um GameObject
    /// com LiveBridgeClient para o campo `client`. Pressione Play no Unity com o
    /// servidor OpenTik rodando (`cargo run`).
    /// Teclas: Espaço = conectar simulador · 1 = Rose · 2 = Lion · 3 = !fire · 4 = +100 curtidas.
    /// </summary>
    public class LiveBridgeSample : MonoBehaviour
    {
        public LiveBridgeClient client;
        private float _hp = 100f;
        private int _slimes;
        private int _bosses;
        private int _coins;

        private void Start()
        {
            if (client == null) client = FindObjectOfType<LiveBridgeClient>();
            if (client == null)
            {
                Debug.LogWarning("Adicione um LiveBridgeClient na cena.");
                return;
            }

            client.ServerConnectionChanged += connected => Debug.Log("[OpenTik] WebSocket local: " + (connected ? "conectado" : "desconectado"));
            client.ErrorReceived += message => Debug.LogWarning("[OpenTik] " + message);
            client.GiftReceived += OnGift;
            client.ChatReceived += OnChat;
            client.FollowReceived += OnFollow;
            client.ActionReceived += OnAction;
        }

        private void Update()
        {
            if (client == null || !client.IsServerConnected) return;
            if (Input.GetKeyDown(KeyCode.Space)) client.ConnectChannel("simulator", "unity-example");
            if (Input.GetKeyDown(KeyCode.Alpha1)) client.SimulateGift("dev_unity", "Rose", 1);
            if (Input.GetKeyDown(KeyCode.Alpha2)) client.SimulateGift("dev_unity", "Lion", 1);
            if (Input.GetKeyDown(KeyCode.Alpha3)) client.SimulateChat("dev_unity", "!fire");
            if (Input.GetKeyDown(KeyCode.Alpha4)) client.SimulateLike("dev_unity", 100);
            if (Input.GetKeyDown(KeyCode.Alpha5)) client.SimulateFollow("novo_seguidor");
        }

        private void OnGift(LiveEvent e)
        {
            Debug.Log("[OpenTik] Presente " + e.gift_name + " x" + e.quantity + " de @" + e.username);
        }

        private void OnChat(LiveEvent e)
        {
            Debug.Log("[OpenTik] Chat @" + e.username + ": " + e.message);
        }

        private void OnFollow(LiveEvent e)
        {
            Debug.Log("[OpenTik] Novo seguidor: @" + e.username);
        }

        // As ações vêm das regras configuradas no OpenTik Studio (ou via API).
        private void OnAction(LiveEvent e)
        {
            switch (e.action)
            {
                case "spawn":
                    if (e.target == "slime") _slimes += Mathf.Max(1, (int)e.amount);
                    else if (e.target == "void_dragon" || e.target == "boss") _bosses += Mathf.Max(1, (int)e.amount);
                    else Debug.Log("[OpenTik] Spawn " + e.target + " x" + e.amount);
                    break;
                case "heal":
                    _hp = Mathf.Min(100f, _hp + e.amount);
                    Debug.Log("[OpenTik] Cura +" + e.amount + " → HP " + _hp + "/100");
                    break;
                case "damage":
                    _hp = Mathf.Max(0f, _hp - e.amount);
                    Debug.Log("[OpenTik] Dano -" + e.amount + " → HP " + _hp + "/100");
                    break;
                case "give_coins":
                    _coins += (int)e.amount;
                    Debug.Log("[OpenTik] Moedas +" + e.amount + " (total " + _coins + ")");
                    break;
                case "command":
                    if (e.target == "fireball") Debug.Log("[OpenTik] Bola de fogo lançada por @" + e.username + "!");
                    else if (e.target == "multiply_enemies")
                    {
                        var mult = Mathf.Max(2, (int)e.amount);
                        _slimes = Mathf.Max(_slimes * mult, _slimes);
                        Debug.Log("[OpenTik] Inimigos multiplicados x" + mult);
                    }
                    else Debug.Log("[OpenTik] Comando: " + e.target);
                    break;
                default:
                    Debug.Log("[OpenTik] Ação " + e.action + " → " + e.target + " (" + e.amount + ")");
                    break;
            }
        }
    }
}
