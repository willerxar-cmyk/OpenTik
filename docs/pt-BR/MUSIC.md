# Player de música

O OpenTik inclui um player de música **nativo em Rust** usando `rodio`, pensado para o streamer ouvir durante a live sem aparecer para o público.

## Conceito: visível para o streamer, invisível no TikTok

- O áudio é reproduzido **na saída de áudio padrão da máquina do streamer** (placa de som/fones).
- O OpenTik **não envia áudio, tela ou metadados** para o TikTok, para a live ou para os plugins dos jogos.
- A janela do **OpenTik Studio** (navegador local ou estúdio nativo) é uma janela local: mantenha-a **fora da captura de janela do OBS** e não use “Capturar tela inteira” se quiser que ela fique invisível na transmissão.
- **Atenção ao áudio do OBS:** se o OBS captura o áudio da área de trabalho (“Desktop Audio”), a música também entrará na transmissão. Para o streamer ouvir sozinho:
  - use headphones e desative a captura de desktop; ou
  - envie o player para um dispositivo de saída separado (ex.: cabo virtual/segunda placa) não capturado pelo OBS; ou
  - desligue o player quando não quiser música na live.
- A chave **Player ativo** liga/desliga o player (desligar interrompe a reprodução e mantém a playlist).

## Funcionalidades

- Playlist persistente com título, caminho, origem (`local` ou `upload`) e ID.
- Upload de arquivos **MP3, WAV, FLAC e OGG** (até 200 MB por arquivo; corpo HTTP até 210 MB).
- Adição por **caminho local** (sem copiar o arquivo).
- Reprodução: **play, pausar, retomar, alternar (toggle), anterior, próxima, parar**.
- **Volume** de 0 a 100% (armazenado como `0.0–1.0`).
- **Avanço automático** para a próxima faixa ao terminar (circular).
- **Remoção** de faixa da playlist.
- Estado ao vivo: faixa atual, posição (ms), duração (ms), tocando/pausado, disponibilidade de dispositivo de áudio e erro.
- Persistência em `opentik-data/music.json`; uploads em `opentik-data/music/`.

## Onde controlar

- **Painel web → Música**: envio de arquivo, caminho local, controles, barra de progresso, volume, playlist.
- **Estúdio nativo → Música**: escolher arquivo (`rfd`), adicionar por caminho, tocar/pausar/anterior/próxima/parar, volume, ativar/desativar, playlist.
- **API REST**: qualquer cliente local pode controlar o player (veja abaixo).
- **WebSocket**: o servidor transmite `type: "music"` sempre que o estado muda.
- **Plugins**: não controlam música por padrão (não é necessário para o jogo). Use REST se quiser um botão no jogo.

## API

| Método | Rota | Corpo | Retorno |
| --- | --- | --- | --- |
| `GET` | `/api/v1/music` | — | `MusicState` |
| `POST` | `/api/v1/music/action` | `{ "action": "play", "index": 0 }` | `MusicState` |
| `PUT` | `/api/v1/music/volume` | `{ "volume": 0.5 }` | `MusicState` |
| `POST` | `/api/v1/music/tracks` | `{ "path": "C:\\Musica\\faixa.mp3", "title": "opcional" }` | `MusicState` |
| `POST` | `/api/v1/music/upload` | `multipart/form-data`, campo `file` | `MusicState` |
| `DELETE` | `/api/v1/music/tracks/{id}` | — | `MusicState` |

Ações de `POST /api/v1/music/action`: `play` (com `index` opcional), `pause`, `resume`, `toggle`, `next`, `prev`, `stop`, `enable`, `disable`.

Exemplos:

```bash
# Adicionar caminho local
curl -X POST http://127.0.0.1:21213/api/v1/music/tracks \
  -H "Content-Type: application/json" \
  -d '{"path":"C:\\Musica\\tema.mp3","title":"Tema da live"}'

# Upload
curl -X POST http://127.0.0.1:21213/api/v1/music/upload \
  -F "file=@C:\Musica\tema.mp3"

# Tocar a primeira faixa e ajustar volume
curl -X POST http://127.0.0.1:21213/api/v1/music/action -H "Content-Type: application/json" -d '{"action":"play","index":0}'
curl -X PUT http://127.0.0.1:21213/api/v1/music/volume -H "Content-Type: application/json" -d '{"volume":0.6}'

# Pausar / retomar / parar
curl -X POST http://127.0.0.1:21213/api/v1/music/action -H "Content-Type: application/json" -d '{"action":"pause"}'
curl -X POST http://127.0.0.1:21213/api/v1/music/action -H "Content-Type: application/json" -d '{"action":"resume"}'
curl -X POST http://127.0.0.1:21213/api/v1/music/action -H "Content-Type: application/json" -d '{"action":"stop"}'
```

`MusicState`:

```json
{
  "enabled": true,
  "volume": 0.6,
  "playlist": [
    { "id": "uuid", "title": "tema", "path": "C:\\Musica\\tema.mp3", "source": "local" }
  ],
  "current_index": 0,
  "playing": true,
  "paused": false,
  "audio_available": true,
  "position_ms": 1022,
  "duration_ms": 2000,
  "error": null
}
```

## Como funciona por dentro

- `MusicController` guarda `MusicState` protegido por mutex, o caminho de persistência, a pasta de uploads e um canal `mpsc` de comandos.
- Na criação, uma thread dedicada (`opentik-audio`) abre o dispositivo padrão com `DeviceSinkBuilder::open_default_sink()` e cria um `rodio::Player`.
- Comandos (`PlayIndex`, `Pause`, `Resume`, `Stop`, `SetVolume`, `Tick`) chegam por canal; a thread atualiza `playing`, `paused`, `current_index`, `position_ms`, `duration_ms` e `error`.
- A cada 200 ms (`Tick`), a thread lê `player.get_pos()` e, se `playing && !paused && player.empty()`, inicia a próxima faixa (circular).
- O painel web consulta `GET /api/v1/music` a cada segundo enquanto a aba Música está aberta para animar a barra de progresso.
- Sem dispositivo de áudio, a thread marca `audio_available: false`, registra o erro e continua aceitando playlists/volume; tentar tocar resulta em `playing: false` com mensagem explicativa.

## Limitações conhecidas

- Sem seek (arrastar a barra), shuffle ou repeat-um; o repeat é circular na playlist inteira.
- Sem leitura de metadados (título/artista/capa): o título vem do nome do arquivo ou do campo `title`.
- Sem normalização de volume entre faixas.
- Remover uma faixa da playlist não apaga o arquivo enviado de `opentik-data/music/`.
- A decodificação depende dos codecs habilitados no build (`mp3`, `wav`, `flac`, `vorbis`); MP4/AAC e outros formatos não são aceitos.
- O player usa o dispositivo padrão do sistema no momento em que o servidor inicia; trocar de saída de áudio exige reiniciar o OpenTik.
- Em servidores sem saída de áudio (headless/CI), o player funciona apenas como playlist.
- O controle remoto via API não tem autenticação; qualquer processo local pode trocar faixas (veja `docs/pt-BR/SECURITY_PRIVACY.md`).

## Solução de problemas

| Sintoma | Ação |
| --- | --- |
| “Nenhum dispositivo de áudio disponível” | Verifique se há saída de áudio ativa; reinicie o OpenTik; em máquina remota/CI é esperado. |
| “Formato não suportado” | Converta para MP3, WAV, FLAC ou OGG. |
| Faixa aparece mas não toca | Veja `error` em `GET /api/v1/music`; o arquivo pode ter sido movido ou estar corrompido. |
| Música entrou na live | O OBS está capturando o áudio da área de trabalho; use headphones/saída separada ou desligue o player. |
| Janela aparece na transmissão | Remova a janela do Studio da captura de janela do OBS. |
