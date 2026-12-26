use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::{
    atomic::{AtomicU32, Ordering},
    mpsc, Mutex, OnceLock,
};
use std::time::Duration;

use rodio::{Decoder, OutputStream, Sink, Source};

use super::{LoopMode, PlayerState};

enum Cmd {
    SetFile {
        path: String,
        reply: mpsc::Sender<Result<Option<u64>, String>>,
    },
    Play(mpsc::Sender<Result<(), String>>),
    Pause(mpsc::Sender<Result<(), String>>),
    Stop(mpsc::Sender<Result<(), String>>),
    Seek(u64, mpsc::Sender<Result<(), String>>),
    SetVolume(f32, mpsc::Sender<Result<(), String>>),
    SetSpeed(f32, mpsc::Sender<Result<(), String>>),
    SetLoopMode(LoopMode, mpsc::Sender<Result<(), String>>),
    GetPosition(mpsc::Sender<Result<u64, String>>),
    GetDuration(mpsc::Sender<Result<u64, String>>),
    GetState(mpsc::Sender<Result<PlayerState, String>>),
    IsPlaying(mpsc::Sender<Result<bool, String>>),
    Shutdown,
}

static NEXT_ID: AtomicU32 = AtomicU32::new(1);

fn players() -> &'static Mutex<HashMap<u32, mpsc::Sender<Cmd>>> {
    static MAP: OnceLock<Mutex<HashMap<u32, mpsc::Sender<Cmd>>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn create() -> Result<u32, String> {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = mpsc::channel::<Cmd>();
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();

    std::thread::Builder::new()
        .name(format!("gpui-audio-{id}"))
        .spawn(move || {
            let output = OutputStream::try_default();
            let (_stream, handle) = match output {
                Ok(pair) => {
                    let _ = ready_tx.send(Ok(()));
                    pair
                }
                Err(e) => {
                    let _ = ready_tx.send(Err(format!("Failed to open audio output: {e}")));
                    return;
                }
            };

            let mut sink: Option<Sink> = None;
            let mut source_path: Option<String> = None;
            let mut duration_ms: u64 = 0;
            let mut volume: f32 = 1.0;
            let mut speed: f32 = 1.0;
            let mut loop_mode = LoopMode::Off;
            let mut state = PlayerState::Idle;

            let refresh_state = |s: &mut PlayerState, sink: &Option<Sink>| {
                if *s == PlayerState::Playing {
                    if let Some(sk) = sink {
                        if sk.empty() {
                            *s = PlayerState::Completed;
                        }
                    }
                }
            };

            while let Ok(cmd) = rx.recv() {
                match cmd {
                    Cmd::SetFile { path, reply } => {
                        let clean = path.strip_prefix("file://").unwrap_or(&path);
                        let res = load_file(&handle, clean, volume, speed, loop_mode);
                        match res {
                            Ok((new_sink, dur)) => {
                                if let Some(old) = sink.take() {
                                    old.stop();
                                }
                                sink = Some(new_sink);
                                source_path = Some(clean.to_string());
                                duration_ms = dur.unwrap_or(0);
                                state = PlayerState::Ready;
                                let _ = reply.send(Ok(dur));
                            }
                            Err(err) => {
                                let _ = reply.send(Err(err));
                            }
                        }
                    }
                    Cmd::Play(reply) => {
                        if let Some(sk) = sink.as_ref() {
                            if sk.empty() {
                                if let Some(ref p) = source_path {
                                    if let Ok((new_sink, dur)) =
                                        load_file(&handle, p, volume, speed, loop_mode)
                                    {
                                        sink = Some(new_sink);
                                        duration_ms = dur.unwrap_or(duration_ms);
                                    }
                                }
                            }
                        }
                        if let Some(sk) = sink.as_ref() {
                            sk.play();
                            state = PlayerState::Playing;
                            let _ = reply.send(Ok(()));
                        } else {
                            let _ = reply.send(Err("No audio source loaded".into()));
                        }
                    }
                    Cmd::Pause(reply) => {
                        if let Some(sk) = sink.as_ref() {
                            sk.pause();
                            state = PlayerState::Paused;
                            let _ = reply.send(Ok(()));
                        } else {
                            let _ = reply.send(Ok(()));
                        }
                    }
                    Cmd::Stop(reply) => {
                        if let Some(sk) = sink.take() {
                            sk.stop();
                        }
                        state = PlayerState::Idle;
                        let _ = reply.send(Ok(()));
                    }
                    Cmd::Seek(pos_ms, reply) => {
                        if let Some(sk) = sink.as_ref() {
                            let res = sk
                                .try_seek(Duration::from_millis(pos_ms))
                                .map_err(|e| format!("Seek failed: {e}"));
                            let _ = reply.send(res);
                        } else {
                            let _ = reply.send(Err("No audio source loaded".into()));
                        }
                    }
                    Cmd::SetVolume(v, reply) => {
                        volume = v;
                        if let Some(sk) = sink.as_ref() {
                            sk.set_volume(v);
                        }
                        let _ = reply.send(Ok(()));
                    }
                    Cmd::SetSpeed(s, reply) => {
                        speed = s;
                        if let Some(sk) = sink.as_ref() {
                            sk.set_speed(s);
                        }
                        let _ = reply.send(Ok(()));
                    }
                    Cmd::SetLoopMode(m, reply) => {
                        loop_mode = m;
                        let _ = reply.send(Ok(()));
                    }
                    Cmd::GetPosition(reply) => {
                        let pos = sink
                            .as_ref()
                            .map(|sk| sk.get_pos().as_millis() as u64)
                            .unwrap_or(0);
                        let _ = reply.send(Ok(pos));
                    }
                    Cmd::GetDuration(reply) => {
                        let _ = reply.send(Ok(duration_ms));
                    }
                    Cmd::GetState(reply) => {
                        refresh_state(&mut state, &sink);
                        let _ = reply.send(Ok(state));
                    }
                    Cmd::IsPlaying(reply) => {
                        refresh_state(&mut state, &sink);
                        let _ = reply.send(Ok(state == PlayerState::Playing));
                    }
                    Cmd::Shutdown => {
                        if let Some(sk) = sink.take() {
                            sk.stop();
                        }
                        break;
                    }
                }
            }
        })
        .map_err(|e| format!("Failed to spawn audio thread: {e}"))?;

    ready_rx
        .recv()
        .map_err(|_| "Audio thread exited unexpectedly".to_string())??;

    players()
        .lock()
        .map_err(|_| "Audio player map poisoned".to_string())?
        .insert(id, tx);
    Ok(id)
}

fn load_file(
    handle: &rodio::OutputStreamHandle,
    path: &str,
    volume: f32,
    speed: f32,
    loop_mode: LoopMode,
) -> Result<(Sink, Option<u64>), String> {
    let p = Path::new(path);
    let file = File::open(p).map_err(|e| format!("Failed to open {}: {e}", p.display()))?;
    let decoder = Decoder::new(BufReader::new(file))
        .map_err(|e| format!("Failed to decode {}: {e}", p.display()))?;
    let dur = decoder.total_duration().map(|d| d.as_millis() as u64);
    let sink = Sink::try_new(handle).map_err(|e| format!("Failed to create audio sink: {e}"))?;
    sink.set_volume(volume);
    sink.set_speed(speed);
    sink.pause();
    match loop_mode {
        LoopMode::Off => sink.append(decoder),
        LoopMode::One | LoopMode::All => sink.append(decoder.repeat_infinite()),
    }
    Ok((sink, dur))
}

fn send<T>(id: u32, make: impl FnOnce(mpsc::Sender<Result<T, String>>) -> Cmd) -> Result<T, String> {
    let tx = players()
        .lock()
        .map_err(|_| "Audio player map poisoned".to_string())?
        .get(&id)
        .cloned()
        .ok_or_else(|| format!("Audio player {id} not found"))?;
    let (reply_tx, reply_rx) = mpsc::channel();
    tx.send(make(reply_tx))
        .map_err(|_| "Audio player thread stopped".to_string())?;
    reply_rx
        .recv()
        .map_err(|_| "Audio player response channel closed".to_string())?
}

pub fn set_url(id: u32, url: &str) -> Result<Option<u64>, String> {
    if url.starts_with("http://") || url.starts_with("https://") {
        return Err("Remote HTTP audio streaming is not supported on desktop yet".into());
    }
    set_file_path(id, url)
}

pub fn set_file_path(id: u32, path: &str) -> Result<Option<u64>, String> {
    let owned = path.to_string();
    send(id, |reply| Cmd::SetFile { path: owned, reply })
}

pub fn play(id: u32) -> Result<(), String> {
    send(id, Cmd::Play)
}

pub fn pause(id: u32) -> Result<(), String> {
    send(id, Cmd::Pause)
}

pub fn stop(id: u32) -> Result<(), String> {
    send(id, Cmd::Stop)
}

pub fn seek(id: u32, position_ms: u64) -> Result<(), String> {
    send(id, |reply| Cmd::Seek(position_ms, reply))
}

pub fn set_volume(id: u32, volume: f32) -> Result<(), String> {
    send(id, |reply| Cmd::SetVolume(volume, reply))
}

pub fn set_speed(id: u32, speed: f32) -> Result<(), String> {
    send(id, |reply| Cmd::SetSpeed(speed, reply))
}

pub fn set_loop_mode(id: u32, mode: LoopMode) -> Result<(), String> {
    send(id, |reply| Cmd::SetLoopMode(mode, reply))
}

pub fn get_position(id: u32) -> Result<u64, String> {
    send(id, Cmd::GetPosition)
}

pub fn get_duration(id: u32) -> Result<u64, String> {
    send(id, Cmd::GetDuration)
}

pub fn get_state(id: u32) -> Result<PlayerState, String> {
    send(id, Cmd::GetState)
}

pub fn is_playing(id: u32) -> Result<bool, String> {
    send(id, Cmd::IsPlaying)
}

pub fn dispose(id: u32) -> Result<(), String> {
    let tx = players().lock().ok().and_then(|mut map| map.remove(&id));
    if let Some(tx) = tx {
        let _ = tx.send(Cmd::Shutdown);
    }
    Ok(())
}
