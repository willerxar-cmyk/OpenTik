using System.Collections.Generic;
using System.Threading;
using OpenTik.LiveBridge;
using UnityEditor;
using UnityEngine;
using UnityEngine.Networking;

namespace OpenTik.LiveBridge.Editor
{
    /// <summary>Mini painel do OpenTik dentro do Unity: status, simulador e atalho para o Studio.</summary>
    public class OpenTikWindow : EditorWindow
    {
        private string _baseUrl = "http://127.0.0.1:21213";
        private string _statusText = "Clique em Verificar status para consultar o servidor local.";
        private string _username = "dev_unity";
        private string _giftName = "Rose";
        private int _quantity = 1;

        [MenuItem("OpenTik/Studio")]
        public static void Open()
        {
            var window = GetWindow<OpenTikWindow>("OpenTik");
            window.minSize = new Vector2(430, 400);
        }

        private void OnGUI()
        {
            EditorGUILayout.LabelField("OpenTik — Ponte local", EditorStyles.boldLabel);
            EditorGUILayout.HelpBox("Inicie o servidor Rust na raiz do repositório: cargo run", MessageType.Info);
            _baseUrl = EditorGUILayout.TextField("Servidor", _baseUrl);

            using (new EditorGUILayout.HorizontalScope())
            {
                if (GUILayout.Button("Abrir painel no navegador")) Application.OpenURL(_baseUrl);
                if (GUILayout.Button("Verificar status")) CheckStatus();
            }

            EditorGUILayout.Space();
            using (new EditorGUILayout.HorizontalScope())
            {
                if (GUILayout.Button("Conectar simulador")) Send("/api/v1/connect", "{\"provider\":\"simulator\",\"channel\":\"unity-editor\"}");
                if (GUILayout.Button("Desconectar")) Send("/api/v1/disconnect", "{}");
            }

            EditorGUILayout.Space();
            EditorGUILayout.LabelField("Simular evento", EditorStyles.boldLabel);
            _username = EditorGUILayout.TextField("Espectador", _username);
            _giftName = EditorGUILayout.TextField("Presente", _giftName);
            _quantity = Mathf.Max(1, EditorGUILayout.IntField("Quantidade", _quantity));
            using (new EditorGUILayout.HorizontalScope())
            {
                if (GUILayout.Button("Enviar presente")) SimulateGift();
                if (GUILayout.Button("Chat !fire")) Send("/api/v1/events/simulate", "{\"type\":\"chat\",\"username\":\"" + LiveBridgeClient.Escape(_username) + "\",\"message\":\"!fire\"}");
                if (GUILayout.Button("+100 curtidas")) Send("/api/v1/events/simulate", "{\"type\":\"like\",\"username\":\"" + LiveBridgeClient.Escape(_username) + "\",\"count\":100}");
            }

            EditorGUILayout.Space();
            EditorGUILayout.HelpBox(_statusText, MessageType.None);
        }

        private void SimulateGift()
        {
            var body = "{\"type\":\"gift\",\"username\":\"" + LiveBridgeClient.Escape(_username)
                + "\",\"gift_name\":\"" + LiveBridgeClient.Escape(_giftName) + "\",\"quantity\":" + _quantity
                + ",\"combo_completed\":true}";
            Send("/api/v1/events/simulate", body);
        }

        private void CheckStatus()
        {
            var request = UnityWebRequest.Get(_baseUrl.TrimEnd('/') + "/api/v1/status");
            SendAndWait(request);
            if (request.result != UnityWebRequest.Result.Success)
            {
                _statusText = "Servidor indisponível: " + request.error + "\nRode `cargo run` na raiz do OpenTik.";
            }
            else
            {
                var status = JsonUtility.FromJson<StatusResponse>(request.downloadHandler.text);
                if (status != null && status.connection != null && status.stats != null)
                {
                    _statusText = "Servidor online.\nConexão: " + status.connection.state + " (" + status.connection.provider + ")\nEventos: "
                        + status.stats.events_total + " · Presentes: " + status.stats.gifts + " · Ações: " + status.stats.actions_fired;
                }
                else
                {
                    _statusText = "Resposta inesperada do servidor.";
                }
            }
            request.Dispose();
            Repaint();
        }

        private void Send(string path, string jsonBody)
        {
            var request = new UnityWebRequest(_baseUrl.TrimEnd('/') + path, "POST");
            request.uploadHandler = new UploadHandlerRaw(System.Text.Encoding.UTF8.GetBytes(jsonBody));
            request.downloadHandler = new DownloadHandlerBuffer();
            request.SetRequestHeader("Content-Type", "application/json");
            SendAndWait(request);
            if (request.result == UnityWebRequest.Result.Success)
            {
                _statusText = "OK: " + path;
            }
            else
            {
                _statusText = "Falha em " + path + ": " + request.error + "\n" + request.downloadHandler.text;
            }
            request.Dispose();
            Repaint();
        }

        // Requisição local e curta; bloqueia a GUI apenas por alguns milissegundos.
        private static void SendAndWait(UnityWebRequest request)
        {
            request.timeout = 2;
            request.SendWebRequest();
            var waited = 0;
            while (!request.isDone && waited < 2500)
            {
                Thread.Sleep(5);
                waited += 5;
            }
        }
    }
}
