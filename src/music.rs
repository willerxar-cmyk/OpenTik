//! Player de música nativo (rodio) controlado pela API local.
//!
//! O áudio toca no dispositivo de saída da máquina do streamer. O player não
//! envia nada para a live: é uma ferramenta local de estúdio, invisível para o
//! TikTok. Em OBS, mantenha esta janela fora da captura e use headphones ou
//! roteamento de áudio separado se não quiser que a música entre na transmissão.

use crate::model::{MusicState, MusicTrack, ServerMessage};
use crate::storage::{read_json, write_json_atomic};
use rodio::{Decoder, DeviceSinkBuilder, Player, Source};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::broadcast;

const ALLOWED_EXTS: &[&str] = &["mp3", "wav", "flac", "ogg"];
const TICK_MS: u64 = 200;
const MAX_UPLOAD_BYTES: usize = 200 * 1024 * 1024;

enum AudioCmd {
    PlayIndex(usize),
    Pause,
    Resume,
    Stop,
    SetVolume(f32),
    Tick,
}

struct MusicInner {
    state: Mutex<MusicState>,
    persist_path: PathBuf,
    uploads_dir: PathBuf,
    cmd_tx: Mutex<Sender<AudioCmd>>,
    tx: broadcast::Sender<ServerMessage>,
}

#[derive(Clone)]
pub struct MusicController {
    inner: Arc<MusicInner>,
}

impl MusicController {
    pub fn new(data_dir: PathBuf, tx: broadcast::Sender<ServerMessage>) -> Self {
        let _ = fs::create_dir_all(&data_dir);
        let uploads_dir = data_dir.join("music");
        let _ = fs::create_dir_all(&uploads_dir);
        let persist_path = data_dir.join("music.json");

        let mut state: MusicState = read_json(&persist_path).unwrap_or_default();
        state.volume = state.volume.clamp(0.0, 1.0);
        state.playing = false;
        state.paused = false;
        state.position_ms = 0;
        state.duration_ms = 0;
        state.audio_available = false;
        state.error = None;
        if let Some(i) = state.current_index {
            if i >= state.playlist.len() {
                state.current_index = None;
            }
        }

        let (cmd_tx, cmd_rx) = mpsc::channel();
        let inner = Arc::new(MusicInner {
            state: Mutex::new(state),
            persist_path,
            uploads_dir,
            cmd_tx: Mutex::new(cmd_tx),
            tx,
        });

        let thread_inner = inner.clone();
        let _ = std::thread::Builder::new()
            .name("opentik-audio".to_string())
            .spawn(move || audio_thread(thread_inner, cmd_rx));

        Self { inner }
    }

    pub fn state(&self) -> MusicState {
        self.inner.state.lock().unwrap().clone()
    }

    fn send(&self, cmd: AudioCmd) {
        let _ = self.inner.cmd_tx.lock().unwrap().send(cmd);
    }

    fn persist(&self) {
        let snapshot = {
            let st = self.inner.state.lock().unwrap();
            MusicState {
                enabled: st.enabled,
                volume: st.volume,
                playlist: st.playlist.clone(),
                current_index: st.current_index,
                ..Default::default()
            }
        };
        if let Err(err) = write_json_atomic(&self.inner.persist_path, &snapshot) {
            tracing::warn!("Falha ao salvar music.json: {err}");
        }
    }

    fn finish(&self) -> Result<MusicState, String> {
        self.persist();
        let snap = self.state();
        let _ = self.inner.tx.send(ServerMessage::Music(snap.clone()));
        Ok(snap)
    }

    pub fn set_enabled(&self, enabled: bool) -> MusicState {
        {
            let mut st = self.inner.state.lock().unwrap();
            st.enabled = enabled;
            if !enabled {
                st.playing = false;
                st.paused = false;
                st.position_ms = 0;
            }
        }
        if !enabled {
            self.send(AudioCmd::Stop);
        }
        let _ = self.finish();
        self.state()
    }

    pub fn set_volume(&self, volume: f32) -> MusicState {
        let volume = volume.clamp(0.0, 1.0);
        {
            let mut st = self.inner.state.lock().unwrap();
            st.volume = volume;
        }
        self.send(AudioCmd::SetVolume(volume));
        let _ = self.finish();
        self.state()
    }

    pub fn action(&self, action: &str, index: Option<usize>) -> Result<MusicState, String> {
        match action.trim().to_ascii_lowercase().as_str() {
            "play" => {
                let st = self.state();
                let idx = index.or(st.current_index).ok_or_else(|| {
                    "Informe o índice da faixa ou adicione faixas à playlist.".to_string()
                })?;
                if idx >= st.playlist.len() {
                    return Err(format!("Índice de faixa inválido: {idx}."));
                }
                {
                    let mut st = self.inner.state.lock().unwrap();
                    st.enabled = true;
                    st.current_index = Some(idx);
                    st.playing = true;
                    st.paused = false;
                    st.error = None;
                }
                self.send(AudioCmd::PlayIndex(idx));
                self.finish()
            }
            "pause" => {
                let mut st = self.inner.state.lock().unwrap();
                st.paused = true;
                drop(st);
                self.send(AudioCmd::Pause);
                self.finish()
            }
            "resume" => {
                let mut st = self.inner.state.lock().unwrap();
                if st.current_index.is_none() {
                    return Err("Nenhuma faixa selecionada para retomar.".to_string());
                }
                st.enabled = true;
                st.playing = true;
                st.paused = false;
                drop(st);
                self.send(AudioCmd::Resume);
                self.finish()
            }
            "toggle" => {
                let st = self.state();
                if st.playing && st.paused {
                    self.action("resume", None)
                } else if st.playing {
                    self.action("pause", None)
                } else if !st.playlist.is_empty() {
                    let idx = index.or(st.current_index).unwrap_or(0);
                    self.action("play", Some(idx))
                } else {
                    Err("A playlist está vazia.".to_string())
                }
            }
            "next" | "prev" => {
                let st = self.state();
                let len = st.playlist.len();
                if len == 0 {
                    return Err("A playlist está vazia.".to_string());
                }
                let action_name = action.trim().to_ascii_lowercase();
                let cur =
                    st.current_index
                        .unwrap_or(if action_name == "next" { len - 1 } else { 0 });
                let idx = if action_name == "next" {
                    (cur + 1) % len
                } else {
                    (cur + len - 1) % len
                };
                self.action("play", Some(idx))
            }
            "stop" => {
                {
                    let mut st = self.inner.state.lock().unwrap();
                    st.playing = false;
                    st.paused = false;
                    st.position_ms = 0;
                }
                self.send(AudioCmd::Stop);
                self.finish()
            }
            "enable" => {
                self.set_enabled(true);
                Ok(self.state())
            }
            "disable" => {
                self.set_enabled(false);
                Ok(self.state())
            }
            other => Err(format!("Ação de música desconhecida: '{other}'.")),
        }
    }

    pub fn add_track(
        &self,
        path: &Path,
        title: Option<String>,
        source: &str,
    ) -> Result<MusicState, String> {
        if !path.is_file() {
            return Err(format!("Arquivo não encontrado: {}", path.display()));
        }
        let ext = extension_of(path);
        if !ALLOWED_EXTS.contains(&ext.as_str()) {
            return Err(format!(
                "Formato '.{ext}' não suportado. Use: {}.",
                ALLOWED_EXTS.join(", ")
            ));
        }
        let abs = std::path::absolute(path).map_err(|e| format!("Caminho inválido: {e}"))?;
        let title = title
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| {
                abs.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Faixa")
                    .to_string()
            });
        let track = MusicTrack {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.chars().take(120).collect(),
            path: abs.to_string_lossy().to_string(),
            source: source.to_string(),
        };
        {
            let mut st = self.inner.state.lock().unwrap();
            st.playlist.push(track);
            if st.current_index.is_none() {
                st.current_index = Some(st.playlist.len() - 1);
            }
        }
        self.finish()
    }

    pub fn import_upload(&self, original_name: &str, bytes: &[u8]) -> Result<MusicState, String> {
        if bytes.is_empty() {
            return Err("Arquivo vazio.".to_string());
        }
        if bytes.len() > MAX_UPLOAD_BYTES {
            return Err("Arquivo maior que 200 MB.".to_string());
        }
        let path = Path::new(original_name);
        let ext = extension_of(path);
        if !ALLOWED_EXTS.contains(&ext.as_str()) {
            return Err(format!(
                "Formato '.{ext}' não suportado. Use: {}.",
                ALLOWED_EXTS.join(", ")
            ));
        }
        let stem = sanitize_stem(path.file_stem().and_then(|s| s.to_str()).unwrap_or("faixa"));
        let short = uuid::Uuid::new_v4().simple().to_string();
        let dest = self
            .inner
            .uploads_dir
            .join(format!("{}_{}.{}", &short[..8], stem, ext));
        fs::write(&dest, bytes).map_err(|e| format!("Falha ao salvar upload: {e}"))?;
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Faixa")
            .to_string();
        self.add_track(&dest, Some(title), "upload")
    }

    pub fn remove_track(&self, id: &str) -> Result<MusicState, String> {
        let mut stop_current = false;
        {
            let mut st = self.inner.state.lock().unwrap();
            let Some(pos) = st.playlist.iter().position(|t| t.id == id) else {
                return Err("Faixa não encontrada.".to_string());
            };
            st.playlist.remove(pos);
            match st.current_index {
                Some(cur) if cur == pos => {
                    st.current_index = None;
                    st.playing = false;
                    st.paused = false;
                    st.position_ms = 0;
                    st.duration_ms = 0;
                    stop_current = true;
                }
                Some(cur) if cur > pos => st.current_index = Some(cur - 1),
                _ => {}
            }
        }
        if stop_current {
            self.send(AudioCmd::Stop);
        }
        self.finish()
    }
}

/// Formata milissegundos como `m:ss` para o estúdio nativo.
pub fn fmt_time_ms(ms: u64) -> String {
    let total = ms / 1000;
    format!("{}:{:02}", total / 60, total % 60)
}

fn extension_of(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

fn sanitize_stem(input: &str) -> String {
    let cleaned: String = input
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(60)
        .collect();
    if cleaned.is_empty() {
        "faixa".to_string()
    } else {
        cleaned
    }
}

fn broadcast_snapshot(inner: &MusicInner) {
    let snap = inner.state.lock().unwrap().clone();
    let _ = inner.tx.send(ServerMessage::Music(snap));
}

fn start_track(inner: &MusicInner, player: &Player, index: usize) {
    let (track, volume) = {
        let st = inner.state.lock().unwrap();
        (st.playlist.get(index).cloned(), st.volume)
    };
    let Some(track) = track else {
        let mut st = inner.state.lock().unwrap();
        st.playing = false;
        st.paused = false;
        drop(st);
        broadcast_snapshot(inner);
        return;
    };

    player.stop();
    let decoded = File::open(&track.path)
        .map_err(|e| format!("Não foi possível abrir '{}': {e}", track.path))
        .and_then(|file| {
            Decoder::try_from(file)
                .map_err(|e| format!("Formato não suportado em '{}': {e}", track.title))
        });

    match decoded {
        Ok(decoder) => {
            let duration_ms = decoder
                .total_duration()
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            // `player.stop()` limpa a fila; o append seguinte inicia a nova faixa.
            player.append(decoder);
            player.set_volume(volume);
            player.play();
            {
                let mut st = inner.state.lock().unwrap();
                st.current_index = Some(index);
                st.playing = true;
                st.paused = false;
                st.position_ms = 0;
                st.duration_ms = duration_ms;
                st.error = None;
            }
        }
        Err(err) => {
            let mut st = inner.state.lock().unwrap();
            st.current_index = Some(index);
            st.playing = false;
            st.paused = false;
            st.position_ms = 0;
            st.duration_ms = 0;
            st.error = Some(err);
        }
    }
    broadcast_snapshot(inner);
}

fn audio_thread(inner: Arc<MusicInner>, rx: mpsc::Receiver<AudioCmd>) {
    let mut device_handle = None;
    let mut player: Option<Player> = None;

    match DeviceSinkBuilder::open_default_sink() {
        Ok(handle) => {
            let p = Player::connect_new(handle.mixer());
            p.set_volume(inner.state.lock().unwrap().volume);
            player = Some(p);
            device_handle = Some(handle);
        }
        Err(err) => {
            let mut st = inner.state.lock().unwrap();
            st.audio_available = false;
            st.error = Some(format!("Áudio indisponível: {err}"));
        }
    }

    {
        let mut st = inner.state.lock().unwrap();
        st.audio_available = player.is_some();
        if player.is_some() {
            st.error = None;
        }
    }
    broadcast_snapshot(&inner);

    loop {
        let cmd = match rx.recv_timeout(Duration::from_millis(TICK_MS)) {
            Ok(cmd) => cmd,
            Err(RecvTimeoutError::Timeout) => AudioCmd::Tick,
            Err(RecvTimeoutError::Disconnected) => break,
        };

        let Some(p) = player.as_ref() else {
            match cmd {
                AudioCmd::PlayIndex(_) => {
                    let mut st = inner.state.lock().unwrap();
                    st.playing = false;
                    st.paused = false;
                    st.error = Some(
                        "Nenhum dispositivo de áudio disponível. A playlist continua salva para uso posterior."
                            .to_string(),
                    );
                    drop(st);
                    broadcast_snapshot(&inner);
                }
                AudioCmd::Pause => {
                    inner.state.lock().unwrap().paused = true;
                }
                AudioCmd::Resume => {
                    let mut st = inner.state.lock().unwrap();
                    st.paused = false;
                    st.playing = false;
                }
                AudioCmd::Stop => {
                    let mut st = inner.state.lock().unwrap();
                    st.playing = false;
                    st.paused = false;
                    st.position_ms = 0;
                }
                AudioCmd::SetVolume(v) => {
                    inner.state.lock().unwrap().volume = v;
                }
                AudioCmd::Tick => {}
            }
            continue;
        };

        match cmd {
            AudioCmd::PlayIndex(index) => start_track(&inner, p, index),
            AudioCmd::Pause => {
                p.pause();
                inner.state.lock().unwrap().paused = true;
                broadcast_snapshot(&inner);
            }
            AudioCmd::Resume => {
                p.play();
                {
                    let mut st = inner.state.lock().unwrap();
                    st.paused = false;
                    st.playing = true;
                }
                broadcast_snapshot(&inner);
            }
            AudioCmd::Stop => {
                p.stop();
                {
                    let mut st = inner.state.lock().unwrap();
                    st.playing = false;
                    st.paused = false;
                    st.position_ms = 0;
                }
                broadcast_snapshot(&inner);
            }
            AudioCmd::SetVolume(v) => p.set_volume(v),
            AudioCmd::Tick => {}
        }

        let (playing, paused, current, len) = {
            let mut st = inner.state.lock().unwrap();
            if st.playing && !st.paused {
                st.position_ms = p.get_pos().as_millis() as u64;
            }
            (st.playing, st.paused, st.current_index, st.playlist.len())
        };

        if playing && !paused && len > 0 && p.empty() {
            if let Some(cur) = current {
                let next = (cur + 1) % len;
                start_track(&inner, p, next);
            }
        }
    }

    drop(device_handle);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_upload_names() {
        assert_eq!(
            sanitize_stem("Minha Música (final)!"),
            "Minha_M_sica__final__"
        );
        assert_eq!(sanitize_stem(""), "faixa");
        assert_eq!(extension_of(Path::new("Track.MP3")), "mp3");
        assert_eq!(extension_of(Path::new("sem_extensao")), "");
    }

    #[test]
    fn rejects_unsupported_uploads_before_touching_disk() {
        let dir = std::env::temp_dir().join(format!("opentik-music-test-{}", uuid::Uuid::new_v4()));
        let (tx, _rx) = broadcast::channel(8);
        let ctrl = MusicController::new(dir.clone(), tx);
        let err = ctrl.import_upload("malware.exe", b"nope").unwrap_err();
        assert!(err.contains("não suportado"));
        let ok = ctrl.import_upload("vazio.mp3", b"");
        assert!(ok.is_err());
        // Um MP3 mínimo inválido é aceito na playlist; o decoder falha só ao tocar.
        let _ = fs::remove_dir_all(&dir);
    }
}
