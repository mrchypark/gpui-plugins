use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, AtomicU32, Ordering},
    Arc, Mutex, OnceLock,
};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Sample, SampleFormat, Stream, StreamConfig};
use hound::{WavSpec, WavWriter};

use super::{AudioFormat, AudioLibraryEntry, Recording, RecordingConfig};

type PcmCallback = Box<dyn Fn(&[f32]) + Send + 'static>;

struct ActiveRecording {
    _stream: Stream,
    path: PathBuf,
    writer: Arc<Mutex<Option<WavWriter<BufWriter<File>>>>>,
    paused: Arc<AtomicBool>,
    amplitude_bits: Arc<AtomicU32>,
    started_at: Instant,
}

// `cpal::Stream` on macOS/Linux/Windows is managed on a single mutex-guarded slot.
// Safety: `ActiveRecording` is only created/dropped under the global mutex.
unsafe impl Send for ActiveRecording {}

fn active_slot() -> &'static Mutex<Option<ActiveRecording>> {
    static SLOT: OnceLock<Mutex<Option<ActiveRecording>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

pub fn is_available() -> bool {
    cpal::default_host().default_input_device().is_some()
}

pub fn start_recording(config: &RecordingConfig) -> Result<String, String> {
    start_impl(config, None)
}

pub fn start_recording_stream(
    config: &RecordingConfig,
    on_pcm: PcmCallback,
) -> Result<String, String> {
    start_impl(config, Some(on_pcm))
}

fn start_impl(
    config: &RecordingConfig,
    on_pcm: Option<PcmCallback>,
) -> Result<String, String> {
    if config.format == AudioFormat::Amr {
        return Err("AMR recording is not supported on desktop; use WAV".into());
    }
    let mut slot = active_slot()
        .lock()
        .map_err(|_| "Recording lock poisoned".to_string())?;
    if slot.is_some() {
        return Err("A recording is already active".into());
    }

    let device = cpal::default_host()
        .default_input_device()
        .ok_or("No default microphone input device found")?;
    let supported = device
        .default_input_config()
        .map_err(|e| format!("Failed to query input device config: {e}"))?;

    let channels = supported.channels();
    let sample_rate = supported.sample_rate().0;
    let stream_config: StreamConfig = supported.clone().into();

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("gpui_recording_{ts}.wav"));
    let spec = WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let writer = WavWriter::create(&path, spec)
        .map_err(|e| format!("Failed to create WAV file {}: {e}", path.display()))?;
    let writer = Arc::new(Mutex::new(Some(writer)));
    let paused = Arc::new(AtomicBool::new(false));
    let amplitude_bits = Arc::new(AtomicU32::new(0f32.to_bits()));

    let err_fn = |err| log::error!("cpal input stream error: {err}");
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build_input_stream::<f32>(
            &device,
            &stream_config,
            writer.clone(),
            paused.clone(),
            amplitude_bits.clone(),
            on_pcm,
            err_fn,
        )?,
        SampleFormat::I16 => build_input_stream::<i16>(
            &device,
            &stream_config,
            writer.clone(),
            paused.clone(),
            amplitude_bits.clone(),
            on_pcm,
            err_fn,
        )?,
        SampleFormat::U16 => build_input_stream::<u16>(
            &device,
            &stream_config,
            writer.clone(),
            paused.clone(),
            amplitude_bits.clone(),
            on_pcm,
            err_fn,
        )?,
        other => return Err(format!("Unsupported input sample format: {other:?}")),
    };

    stream
        .play()
        .map_err(|e| format!("Failed to start microphone stream: {e}"))?;

    let path_str = path.to_string_lossy().into_owned();
    *slot = Some(ActiveRecording {
        _stream: stream,
        path,
        writer,
        paused,
        amplitude_bits,
        started_at: Instant::now(),
    });
    Ok(path_str)
}

fn build_input_stream<T>(
    device: &cpal::Device,
    config: &StreamConfig,
    writer: Arc<Mutex<Option<WavWriter<BufWriter<File>>>>>,
    paused: Arc<AtomicBool>,
    amplitude_bits: Arc<AtomicU32>,
    on_pcm: Option<PcmCallback>,
    err_fn: impl Fn(cpal::StreamError) + Send + 'static,
) -> Result<Stream, String>
where
    T: Sample + cpal::SizedSample,
    f32: cpal::FromSample<T>,
{
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                if paused.load(Ordering::Acquire) {
                    amplitude_bits.store(0f32.to_bits(), Ordering::Relaxed);
                    return;
                }
                let mut f32_buf = Vec::with_capacity(data.len());
                let mut sum_sq = 0.0f64;
                if let Ok(mut guard) = writer.lock() {
                    for &s in data {
                        let f = s.to_sample::<f32>().clamp(-1.0, 1.0);
                        f32_buf.push(f);
                        sum_sq += (f as f64) * (f as f64);
                        if let Some(w) = guard.as_mut() {
                            let pcm16 = (f * 32767.0).round() as i16;
                            let _ = w.write_sample(pcm16);
                        }
                    }
                }
                let rms = if f32_buf.is_empty() {
                    0.0f32
                } else {
                    (sum_sq / f32_buf.len() as f64).sqrt() as f32
                };
                amplitude_bits.store(rms.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
                if let Some(cb) = &on_pcm {
                    cb(&f32_buf);
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| format!("Failed to build input stream: {e}"))
}

pub fn stop_recording() -> Result<Recording, String> {
    let active = active_slot()
        .lock()
        .map_err(|_| "Recording lock poisoned".to_string())?
        .take()
        .ok_or("No active recording")?;
    let duration_ms = active.started_at.elapsed().as_millis() as u64;
    let path = active.path.to_string_lossy().into_owned();
    let writer = active.writer.clone();
    drop(active);
    if let Ok(mut guard) = writer.lock() {
        if let Some(w) = guard.take() {
            w.finalize()
                .map_err(|e| format!("Failed to finalize WAV recording: {e}"))?;
        }
    }
    Ok(Recording { path, duration_ms })
}

pub fn is_recording() -> bool {
    active_slot()
        .lock()
        .map(|guard| guard.is_some())
        .unwrap_or(false)
}

pub fn pause_recording() -> Result<(), String> {
    let guard = active_slot()
        .lock()
        .map_err(|_| "Recording lock poisoned".to_string())?;
    let active = guard.as_ref().ok_or("No active recording")?;
    active.paused.store(true, Ordering::Release);
    Ok(())
}

pub fn resume_recording() -> Result<(), String> {
    let guard = active_slot()
        .lock()
        .map_err(|_| "Recording lock poisoned".to_string())?;
    let active = guard.as_ref().ok_or("No active recording")?;
    active.paused.store(false, Ordering::Release);
    Ok(())
}

pub fn get_amplitude() -> Result<f64, String> {
    let guard = active_slot()
        .lock()
        .map_err(|_| "Recording lock poisoned".to_string())?;
    let active = guard.as_ref().ok_or("No active recording")?;
    let v = f32::from_bits(active.amplitude_bits.load(Ordering::Relaxed));
    Ok(if v.is_finite() {
        v.clamp(0.0, 1.0) as f64
    } else {
        0.0
    })
}

pub fn query_audio_entries(_since_ms: u64) -> Result<Vec<AudioLibraryEntry>, String> {
    Err("System audio library querying is not supported on desktop".into())
}
