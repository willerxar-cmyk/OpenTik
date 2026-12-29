# Music player

OpenTik includes a **native Rust** music player using `rodio`, meant for the streamer to listen to during the live stream without the audience seeing it.

## Concept: visible to the streamer, invisible on TikTok

- Audio plays on the **default audio output of the streamer's machine** (sound card/headphones).
- OpenTik **does not send audio, screen or metadata** to TikTok, to the live stream or to game plugins.
- The **OpenTik Studio** window (local browser or native studio) is a local window: keep it **out of OBS's window capture** and do not use "Capture entire screen" if you want it invisible in the broadcast.
- **Watch out for OBS audio:** if OBS captures desktop audio ("Desktop Audio"), the music will also enter the broadcast. For the streamer to listen alone:
  - use headphones and disable desktop capture; or
  - route the player to a separate output device (e.g. virtual cable/second sound card) not captured by OBS; or
  - turn off the player when you do not want music on the live stream.
- The **Active player** toggle turns the player on/off (turning it off stops playback and keeps the playlist).

## Features

- Persistent playlist with title, path, source (`local` or `upload`) and ID.
- Upload of **MP3, WAV, FLAC and OGG** files (up to 200 MB per file; HTTP body up to 210 MB).
- Add by **local path** (without copying the file).
- Playback: **play, pause, resume, toggle, previous, next, stop**.
- **Volume** from 0 to 100% (stored as `0.0–1.0`).
- **Automatic advance** to the next track on finish (circular).
- **Removal** of a track from the playlist.
- Live state: current track, position (ms), duration (ms), playing/paused, audio device availability and error.
- Persistence in `opentik-data/music.json`; uploads in `opentik-data/music/`.

## Where to control it

- **Web panel → Music**: file upload, local path, controls, progress bar, volume, playlist.
- **Native studio → Music**: choose file (`rfd`), add by path, play/pause/previous/next/stop, volume, enable/disable, playlist.
- **REST API**: any local client can control the player (see below).
- **WebSocket**: the server broadcasts `type: "music"` whenever the state changes.
- **Plugins**: do not control music by default (not needed for the game). Use REST if you want a button in the game.

## API

| Method | Route | Body | Returns |
| --- | --- | --- | --- |
| `GET` | `/api/v1/music` | — | `MusicState` |
| `POST` | `/api/v1/music/action` | `{ "action": "play", "index": 0 }` | `MusicState` |
| `PUT` | `/api/v1/music/volume` | `{ "volume": 0.5 }` | `MusicState` |
| `POST` | `/api/v1/music/tracks` | `{ "path": "C:\\Music\\track.mp3", "title": "optional" }` | `MusicState` |
| `POST` | `/api/v1/music/upload` | `multipart/form-data`, field `file` | `MusicState` |
| `DELETE` | `/api/v1/music/tracks/{id}` | — | `MusicState` |

Actions of `POST /api/v1/music/action`: `play` (with optional `index`), `pause`, `resume`, `toggle`, `next`, `prev`, `stop`, `enable`, `disable`.

Examples:

```bash
# Add local path
curl -X POST http://127.0.0.1:21213/api/v1/music/tracks \
  -H "Content-Type: application/json" \
  -d '{"path":"C:\\Music\\theme.mp3","title":"Live theme"}'

# Upload
curl -X POST http://127.0.0.1:21213/api/v1/music/upload \
  -F "file=@C:\Music\theme.mp3"

# Play the first track and adjust volume
curl -X POST http://127.0.0.1:21213/api/v1/music/action -H "Content-Type: application/json" -d '{"action":"play","index":0}'
curl -X PUT http://127.0.0.1:21213/api/v1/music/volume -H "Content-Type: application/json" -d '{"volume":0.6}'

# Pause / resume / stop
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
    { "id": "uuid", "title": "theme", "path": "C:\\Music\\theme.mp3", "source": "local" }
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

## How it works internally

- `MusicController` keeps `MusicState` behind a mutex, the persistence path, the uploads folder and an `mpsc` command channel.
- On creation, a dedicated thread (`opentik-audio`) opens the default device with `DeviceSinkBuilder::open_default_sink()` and creates a `rodio::Player`.
- Commands (`PlayIndex`, `Pause`, `Resume`, `Stop`, `SetVolume`, `Tick`) arrive over the channel; the thread updates `playing`, `paused`, `current_index`, `position_ms`, `duration_ms` and `error`.
- Every 200 ms (`Tick`), the thread reads `player.get_pos()` and, if `playing && !paused && player.empty()`, starts the next track (circular).
- The web panel polls `GET /api/v1/music` every second while the Music tab is open to animate the progress bar.
- Without an audio device, the thread sets `audio_available: false`, records the error and keeps accepting playlists/volume; trying to play results in `playing: false` with an explanatory message.

## Known limitations

- No seek (dragging the bar), shuffle or repeat-one; repeat is circular over the whole playlist.
- No metadata reading (title/artist/cover): the title comes from the file name or the `title` field.
- No volume normalization across tracks.
- Removing a track from the playlist does not delete the uploaded file from `opentik-data/music/`.
- Decoding depends on the codecs enabled in the build (`mp3`, `wav`, `flac`, `vorbis`); MP4/AAC and other formats are not accepted.
- The player uses the system default device at the moment the server starts; changing audio output requires restarting OpenTik.
- On servers without audio output (headless/CI), the player works only as a playlist.
- Remote control via API has no authentication; any local process can change tracks (see `docs/en/SECURITY_PRIVACY.md`).

## Troubleshooting

| Symptom | Action |
| --- | --- |
| "No audio device available" | Check that there is an active audio output; restart OpenTik; expected on a remote/CI machine. |
| "Unsupported format" | Convert to MP3, WAV, FLAC or OGG. |
| Track appears but does not play | Check `error` in `GET /api/v1/music`; the file may have been moved or be corrupted. |
| Music entered the live stream | OBS is capturing desktop audio; use headphones/a separate output or turn off the player. |
| Window appears in the broadcast | Remove the Studio window from OBS's window capture. |
