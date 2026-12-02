use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioBands {
    pub bass: f32,    // 0.0 a 1.0 (sub-bajos y bombo)
    pub mid: f32,     // 0.0 a 1.0 (voces y melodías)
    pub treble: f32,  // 0.0 a 1.0 (agudos y platillos)
}

impl Default for AudioBands {
    fn default() -> Self {
        Self {
            bass: 0.0,
            mid: 0.0,
            treble: 0.0,
        }
    }
}

/// Normalizador adaptativo (AGC + detección de transitorios) por banda de frecuencia.
/// Evita que canciones con bajos sostenidos o alto volumen saturen las ondas al máximo (1.0),
/// resaltando los golpes reales del ritmo con ataque rápido y caída ágil.
#[derive(Debug, Clone)]
pub struct DynamicBandNormalizer {
    rolling_avg: f32,
    rolling_peak: f32,
    smoothed: f32,
    noise_floor: f32,
    attack_rate: f32,
    release_rate: f32,
}

impl DynamicBandNormalizer {
    pub fn new(noise_floor: f32, attack_rate: f32, release_rate: f32) -> Self {
        Self {
            rolling_avg: 0.0,
            rolling_peak: noise_floor * 3.0,
            smoothed: 0.0,
            noise_floor,
            attack_rate,
            release_rate,
        }
    }

    /// Procesa un valor RMS crudo y devuelve una energía normalizada entre 0.0 y 1.0
    pub fn process(&mut self, rms: f32) -> f32 {
        if rms <= self.noise_floor {
            self.rolling_avg *= 0.92;
            self.rolling_peak = (self.rolling_peak * 0.992).max(self.noise_floor * 3.0);
            self.smoothed *= 1.0 - self.release_rate;
            if self.smoothed < 0.01 {
                self.smoothed = 0.0;
            }
            return self.smoothed;
        }

        // Pico de referencia adaptativo (sube instantáneo, decae suavemente en ~2-3s)
        if rms > self.rolling_peak {
            self.rolling_peak = rms;
        } else {
            self.rolling_peak = (self.rolling_peak * 0.992).max(self.noise_floor * 3.0);
        }

        // Promedio móvil lento para detectar energía sostenida vs golpes transitorios
        self.rolling_avg += (rms - self.rolling_avg) * 0.08;

        // Nivel relativo al pico reciente de la pista
        let norm_level = (rms / self.rolling_peak.max(self.noise_floor)).clamp(0.0, 1.0);

        // Exceso transitorio respecto al promedio sostenido (resalta bombos y golpes reales)
        let baseline = self.rolling_avg * 0.98;
        let denom = (self.rolling_peak - baseline * 0.7).max(self.noise_floor);
        let transient = ((rms - baseline) / denom).clamp(0.0, 1.0);

        // Combinar nivel base moderado (26%) + pulso transitorio (85%)
        let target = (norm_level * 0.26 + transient * 0.85).clamp(0.0, 1.0);

        // Suavizado asimétrico: ataque rápido para golpes, decaimiento ágil para bajar entre beats
        let rate = if target > self.smoothed {
            self.attack_rate
        } else {
            self.release_rate
        };
        self.smoothed += (target - self.smoothed) * rate;
        self.smoothed.clamp(0.0, 1.0)
    }

    pub fn decay_to_zero(&mut self) -> f32 {
        self.rolling_avg *= 0.85;
        self.smoothed *= 1.0 - self.release_rate;
        if self.smoothed < 0.01 {
            self.smoothed = 0.0;
        }
        self.smoothed
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleEncoding {
    Float32,
    Pcm16,
    Pcm32,
}

const WAVE_FORMAT_PCM_TAG: u16 = 0x0001;
const WAVE_FORMAT_IEEE_FLOAT_TAG: u16 = 0x0003;
const WAVE_FORMAT_EXTENSIBLE_TAG: u16 = 0xFFFE;

// KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: {00000003-0000-0010-8000-00aa00389b71}
const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT_BYTES: [u8; 16] = [
    0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71,
];

// KSDATAFORMAT_SUBTYPE_PCM: {00000001-0000-0010-8000-00aa00389b71}
const KSDATAFORMAT_SUBTYPE_PCM_BYTES: [u8; 16] = [
    0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71,
];

/// Determina la codificación de muestras WASAPI inspeccionando `wFormatTag`,
/// `wBitsPerSample` y, si es `WAVEFORMATEXTENSIBLE`, el GUID `SubFormat`.
pub fn detect_sample_encoding(
    format_tag: u16,
    bits_per_sample: u16,
    subformat_bytes: Option<[u8; 16]>,
) -> SampleEncoding {
    match format_tag {
        WAVE_FORMAT_IEEE_FLOAT_TAG => SampleEncoding::Float32,
        WAVE_FORMAT_PCM_TAG => {
            if bits_per_sample == 32 {
                SampleEncoding::Pcm32
            } else {
                SampleEncoding::Pcm16
            }
        }
        WAVE_FORMAT_EXTENSIBLE_TAG => match subformat_bytes {
            Some(bytes) if bytes == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT_BYTES => {
                SampleEncoding::Float32
            }
            Some(bytes) if bytes == KSDATAFORMAT_SUBTYPE_PCM_BYTES => {
                if bits_per_sample == 32 {
                    SampleEncoding::Pcm32
                } else {
                    SampleEncoding::Pcm16
                }
            }
            _ => {
                if bits_per_sample == 32 {
                    SampleEncoding::Float32
                } else {
                    SampleEncoding::Pcm16
                }
            }
        },
        _ => {
            if bits_per_sample == 32 {
                SampleEncoding::Float32
            } else {
                SampleEncoding::Pcm16
            }
        }
    }
}

#[inline]
pub fn sanitize_sample(sample: f32) -> f32 {
    if sample.is_finite() {
        sample.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

#[allow(dead_code)]
fn compute_fallback_bands(fallback_phase: &mut f32) -> (f32, f32, f32) {
    *fallback_phase += 0.16;
    if *fallback_phase > std::f32::consts::PI * 2.0 {
        *fallback_phase -= std::f32::consts::PI * 2.0;
    }
    let pulse = fallback_phase.sin().max(0.0).powi(3);
    let mid_pulse = (*fallback_phase * 1.5 + 0.7).sin().max(0.0).powi(2);
    let treb_pulse = (*fallback_phase * 2.3 + 1.4).sin().max(0.0).powi(2);
    (pulse * 0.85, mid_pulse * 0.65, treb_pulse * 0.50)
}

static IS_VISUALIZER_RUNNING: AtomicBool = AtomicBool::new(false);

pub fn start_audio_visualizer(app_handle: AppHandle) {
    if IS_VISUALIZER_RUNNING.swap(true, Ordering::SeqCst) {
        return; // Ya está en ejecución
    }

    #[cfg(target_os = "windows")]
    {
        std::thread::Builder::new()
            .name("wasapi-audio-visualizer".to_string())
            .spawn(move || {
                run_wasapi_loopback_loop(app_handle);
            })
            .expect("Failed to spawn wasapi-audio-visualizer thread");
    }

    #[cfg(target_os = "macos")]
    {
        std::thread::Builder::new()
            .name("macos-audio-visualizer".to_string())
            .spawn(move || {
                run_macos_visualizer_loop(app_handle);
            })
            .expect("Failed to spawn macos-audio-visualizer thread");
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let _ = app_handle;
    }
}

#[cfg(target_os = "macos")]
fn run_macos_visualizer_loop(app_handle: AppHandle) {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::sync::atomic::AtomicU32;
    use std::sync::Arc;

    let bass_accum = Arc::new(AtomicU32::new(0));
    let mid_accum = Arc::new(AtomicU32::new(0));
    let treble_accum = Arc::new(AtomicU32::new(0));
    let count_accum = Arc::new(AtomicU32::new(0));

    let b_acc = bass_accum.clone();
    let m_acc = mid_accum.clone();
    let t_acc = treble_accum.clone();
    let c_acc = count_accum.clone();

    // Captura de audio nativo mediante CoreAudio (cpal)
    let _stream = (|| -> Option<cpal::Stream> {
        let host = cpal::default_host();
        let device = host.default_input_device()?;
        let config = device.default_input_config().ok()?;

        let sample_rate = config.sample_rate().0 as f32;
        let channels = config.channels() as usize;
        let dt = 1.0 / sample_rate.max(44100.0);
        let alpha_bass = (2.0 * std::f32::consts::PI * 150.0 * dt).min(0.45);
        let alpha_mid = (2.0 * std::f32::consts::PI * 2200.0 * dt).min(0.8);

        let mut lp_bass = 0.0f32;
        let mut lp_mid = 0.0f32;

        let err_fn = |err| eprintln!("audio stream error: {}", err);

        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device
                .build_input_stream(
                    &config.into(),
                    move |data: &[f32], _: &_| {
                        let mut b_e = 0.0f32;
                        let mut m_e = 0.0f32;
                        let mut t_e = 0.0f32;
                        let mut count = 0u32;

                        for frame in data.chunks(channels) {
                            let sample: f32 = frame.iter().sum::<f32>() / (channels as f32);
                            lp_bass += alpha_bass * (sample - lp_bass);
                            lp_mid += alpha_mid * (sample - lp_mid);

                            let bass_s = lp_bass;
                            let mid_s = lp_mid - lp_bass;
                            let treble_s = sample - lp_mid;

                            b_e += bass_s * bass_s;
                            m_e += mid_s * mid_s;
                            t_e += treble_s * treble_s;
                            count += 1;
                        }

                        if count > 0 {
                            b_acc.fetch_add((b_e * 1000.0) as u32, Ordering::Relaxed);
                            m_acc.fetch_add((m_e * 1000.0) as u32, Ordering::Relaxed);
                            t_acc.fetch_add((t_e * 1000.0) as u32, Ordering::Relaxed);
                            c_acc.fetch_add(count, Ordering::Relaxed);
                        }
                    },
                    err_fn,
                    None,
                )
                .ok()?,
            _ => return None,
        };

        let _ = stream.play();
        Some(stream)
    })();

    let mut bass_norm = DynamicBandNormalizer::new(0.008, 0.78, 0.38);
    let mut mid_norm = DynamicBandNormalizer::new(0.006, 0.72, 0.36);
    let mut treble_norm = DynamicBandNormalizer::new(0.005, 0.72, 0.38);

    let mut last_emit = Instant::now();
    let emit_interval = Duration::from_millis(28); // ~35 Hz
    let mut fallback_phase: f32 = 0.0;

    while IS_VISUALIZER_RUNNING.load(Ordering::SeqCst) {
        let is_playing = if let Ok(state) = crate::media_controller::get_media_state() {
            state.status == crate::media_controller::PlaybackStatus::Playing
        } else {
            false
        };

        let count = count_accum.swap(0, Ordering::Relaxed);
        let (b_val, m_val, t_val) = if is_playing && count > 0 {
            let b_raw = bass_accum.swap(0, Ordering::Relaxed) as f32 / 1000.0;
            let m_raw = mid_accum.swap(0, Ordering::Relaxed) as f32 / 1000.0;
            let t_raw = treble_accum.swap(0, Ordering::Relaxed) as f32 / 1000.0;

            let count_f = count as f32;
            let b_rms = (b_raw / count_f).sqrt();
            let m_rms = (m_raw / count_f).sqrt();
            let t_rms = (t_raw / count_f).sqrt();

            // Si el dispositivo capta audio real
            if b_rms > 0.004 || m_rms > 0.004 || t_rms > 0.004 {
                (
                    bass_norm.process(b_rms),
                    mid_norm.process(m_rms),
                    treble_norm.process(t_rms),
                )
            } else {
                // Fallback suave con caída real cuando usa auriculares/AirPods o micro silenciado
                fallback_phase += 0.16;
                if fallback_phase > std::f32::consts::PI * 2.0 {
                    fallback_phase -= std::f32::consts::PI * 2.0;
                }
                let pulse = fallback_phase.sin().max(0.0).powi(3);
                let mid_pulse = (fallback_phase * 1.5 + 0.7).sin().max(0.0).powi(2);
                let treb_pulse = (fallback_phase * 2.3 + 1.4).sin().max(0.0).powi(2);
                (pulse * 0.85, mid_pulse * 0.65, treb_pulse * 0.50)
            }
        } else if is_playing {
            fallback_phase += 0.16;
            if fallback_phase > std::f32::consts::PI * 2.0 {
                fallback_phase -= std::f32::consts::PI * 2.0;
            }
            let pulse = fallback_phase.sin().max(0.0).powi(3);
            let mid_pulse = (fallback_phase * 1.5 + 0.7).sin().max(0.0).powi(2);
            let treb_pulse = (fallback_phase * 2.3 + 1.4).sin().max(0.0).powi(2);
            (pulse * 0.85, mid_pulse * 0.65, treb_pulse * 0.50)
        } else {
            (
                bass_norm.decay_to_zero(),
                mid_norm.decay_to_zero(),
                treble_norm.decay_to_zero(),
            )
        };

        if last_emit.elapsed() >= emit_interval {
            last_emit = Instant::now();

            let bands = AudioBands {
                bass: (b_val * 100.0).round() / 100.0,
                mid: (m_val * 100.0).round() / 100.0,
                treble: (t_val * 100.0).round() / 100.0,
            };

            let _ = app_handle.emit("audio-bands-update", &bands);
        }

        std::thread::sleep(Duration::from_millis(25));
    }
}

#[cfg(target_os = "windows")]
fn run_wasapi_loopback_loop(app_handle: AppHandle) {
    use windows::Win32::Media::Audio::*;
    use windows::Win32::System::Com::*;

    unsafe {
        // Inicializar COM en MTA para el hilo dedicado de captura
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }

    // Pisos de ruido calibrados para capturar música incluso a volumen de sistema bajo
    let mut bass_norm = DynamicBandNormalizer::new(0.004, 0.78, 0.38);
    let mut mid_norm = DynamicBandNormalizer::new(0.003, 0.72, 0.36);
    let mut treble_norm = DynamicBandNormalizer::new(0.0025, 0.72, 0.38);

    let mut last_emit = Instant::now();
    let emit_interval = Duration::from_millis(28); // ~35 Hz para un flujo IPC suave y ligero
    let mut fallback_phase: f32 = 0.0;
    let mut silent_playing_ticks: u32 = 0;

    let emit_bands = |app: &AppHandle, b: f32, m: f32, t: f32| {
        let bands = AudioBands {
            bass: (b.clamp(0.0, 1.0) * 100.0).round() / 100.0,
            mid: (m.clamp(0.0, 1.0) * 100.0).round() / 100.0,
            treble: (t.clamp(0.0, 1.0) * 100.0).round() / 100.0,
        };
        let _ = app.emit("audio-bands-update", &bands);
    };

    while IS_VISUALIZER_RUNNING.load(Ordering::SeqCst) {
        let capture_result = (|| -> windows::core::Result<()> {
            unsafe {
                let enumerator: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;

                let device: IMMDevice = enumerator
                    .GetDefaultAudioEndpoint(eRender, eConsole)
                    .or_else(|_| enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia))?;

                let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;

                let format_ptr = client.GetMixFormat()?;
                let format = *format_ptr;

                let channels = (format.nChannels as usize).max(1);
                let sample_rate = (format.nSamplesPerSec as f32).max(44100.0);
                let subformat_bytes =
                    if format.wFormatTag == WAVE_FORMAT_EXTENSIBLE_TAG && format.cbSize >= 22 {
                        let raw_ptr = format_ptr as *const u8;
                        let mut guid = [0u8; 16];
                        std::ptr::copy_nonoverlapping(raw_ptr.add(24), guid.as_mut_ptr(), 16);
                        Some(guid)
                    } else {
                        None
                    };
                let encoding = detect_sample_encoding(
                    format.wFormatTag,
                    format.wBitsPerSample,
                    subformat_bytes,
                );

                // Buffer de 100ms
                client.Initialize(
                    AUDCLNT_SHAREMODE_SHARED,
                    AUDCLNT_STREAMFLAGS_LOOPBACK,
                    1_000_000,
                    0,
                    format_ptr,
                    None,
                )?;

                let capture_client: IAudioCaptureClient = client.GetService()?;

                client.Start()?;

                // Coeficientes de filtro paso-bajo calibrados para aislar el bombo/sub-bajo (20-150 Hz)
                let dt = 1.0 / sample_rate;
                let alpha_bass = (2.0 * std::f32::consts::PI * 150.0 * dt).min(0.45);
                let alpha_mid = (2.0 * std::f32::consts::PI * 2200.0 * dt).min(0.8);

                let mut lp_bass = 0.0f32;
                let mut lp_mid = 0.0f32;

                while IS_VISUALIZER_RUNNING.load(Ordering::SeqCst) {
                    let mut packet_size = capture_client.GetNextPacketSize()?;

                    let mut bass_energy = 0.0f32;
                    let mut mid_energy = 0.0f32;
                    let mut treble_energy = 0.0f32;
                    let mut samples_count = 0usize;

                    while packet_size > 0 {
                        let mut data_ptr: *mut u8 = std::ptr::null_mut();
                        let mut frames_read: u32 = 0;
                        let mut flags: u32 = 0;

                        let get_res = capture_client.GetBuffer(
                            &mut data_ptr,
                            &mut frames_read,
                            &mut flags,
                            None,
                            None,
                        );

                        if get_res.is_err() {
                            break;
                        }

                        let is_silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0;

                        if !is_silent && !data_ptr.is_null() && frames_read > 0 {
                            let total_samples = (frames_read as usize) * channels;
                            match encoding {
                                SampleEncoding::Float32 => {
                                    let float_slice = std::slice::from_raw_parts(
                                        data_ptr as *const f32,
                                        total_samples,
                                    );
                                    for frame in float_slice.chunks(channels) {
                                        let sum: f32 =
                                            frame.iter().map(|&v| sanitize_sample(v)).sum();
                                        let sample = sum / (channels as f32);

                                        lp_bass += alpha_bass * (sample - lp_bass);
                                        lp_mid += alpha_mid * (sample - lp_mid);

                                        let bass_sample = lp_bass;
                                        let mid_sample = lp_mid - lp_bass;
                                        let treble_sample = sample - lp_mid;

                                        bass_energy += bass_sample * bass_sample;
                                        mid_energy += mid_sample * mid_sample;
                                        treble_energy += treble_sample * treble_sample;
                                        samples_count += 1;
                                    }
                                }
                                SampleEncoding::Pcm32 => {
                                    let i32_slice = std::slice::from_raw_parts(
                                        data_ptr as *const i32,
                                        total_samples,
                                    );
                                    for frame in i32_slice.chunks(channels) {
                                        let sum: f32 = frame
                                            .iter()
                                            .map(|&v| (v as f32) / 2_147_483_648.0)
                                            .sum();
                                        let sample = sanitize_sample(sum / (channels as f32));

                                        lp_bass += alpha_bass * (sample - lp_bass);
                                        lp_mid += alpha_mid * (sample - lp_mid);

                                        let bass_sample = lp_bass;
                                        let mid_sample = lp_mid - lp_bass;
                                        let treble_sample = sample - lp_mid;

                                        bass_energy += bass_sample * bass_sample;
                                        mid_energy += mid_sample * mid_sample;
                                        treble_energy += treble_sample * treble_sample;
                                        samples_count += 1;
                                    }
                                }
                                SampleEncoding::Pcm16 => {
                                    let i16_slice = std::slice::from_raw_parts(
                                        data_ptr as *const i16,
                                        total_samples,
                                    );
                                    for frame in i16_slice.chunks(channels) {
                                        let sum: f32 =
                                            frame.iter().map(|&v| (v as f32) / 32768.0).sum();
                                        let sample = sanitize_sample(sum / (channels as f32));

                                        lp_bass += alpha_bass * (sample - lp_bass);
                                        lp_mid += alpha_mid * (sample - lp_mid);

                                        let bass_sample = lp_bass;
                                        let mid_sample = lp_mid - lp_bass;
                                        let treble_sample = sample - lp_mid;

                                        bass_energy += bass_sample * bass_sample;
                                        mid_energy += mid_sample * mid_sample;
                                        treble_energy += treble_sample * treble_sample;
                                        samples_count += 1;
                                    }
                                }
                            }
                        }

                        let _ = capture_client.ReleaseBuffer(frames_read);
                        packet_size = capture_client.GetNextPacketSize().unwrap_or(0);
                    }

                    let is_playing = if let Ok(state) = crate::media_controller::get_media_state() {
                        state.status == crate::media_controller::PlaybackStatus::Playing
                    } else {
                        false
                    };

                    // Normalización dinámica AGC + transitorios; fallback suave si está reproduciendo sin señal
                    let (b_val, m_val, t_val) = if samples_count > 0 {
                        let count_f = samples_count as f32;
                        let b_rms = (bass_energy / count_f).sqrt();
                        let m_rms = (mid_energy / count_f).sqrt();
                        let t_rms = (treble_energy / count_f).sqrt();

                        if b_rms > 0.002 || m_rms > 0.002 || t_rms > 0.002 {
                            silent_playing_ticks = 0;
                            (
                                bass_norm.process(b_rms),
                                mid_norm.process(m_rms),
                                treble_norm.process(t_rms),
                            )
                        } else if is_playing {
                            silent_playing_ticks = silent_playing_ticks.saturating_add(1);
                            if silent_playing_ticks >= 6 {
                                compute_fallback_bands(&mut fallback_phase)
                            } else {
                                (
                                    bass_norm.process(b_rms),
                                    mid_norm.process(m_rms),
                                    treble_norm.process(t_rms),
                                )
                            }
                        } else {
                            silent_playing_ticks = 0;
                            (
                                bass_norm.decay_to_zero(),
                                mid_norm.decay_to_zero(),
                                treble_norm.decay_to_zero(),
                            )
                        }
                    } else if is_playing {
                        silent_playing_ticks = silent_playing_ticks.saturating_add(1);
                        if silent_playing_ticks >= 4 {
                            compute_fallback_bands(&mut fallback_phase)
                        } else {
                            (
                                bass_norm.decay_to_zero(),
                                mid_norm.decay_to_zero(),
                                treble_norm.decay_to_zero(),
                            )
                        }
                    } else {
                        silent_playing_ticks = 0;
                        (
                            bass_norm.decay_to_zero(),
                            mid_norm.decay_to_zero(),
                            treble_norm.decay_to_zero(),
                        )
                    };

                    // Emitir continuamente a ~35 Hz sin bloquearse por packet_size == 0
                    if last_emit.elapsed() >= emit_interval {
                        last_emit = Instant::now();
                        emit_bands(&app_handle, b_val, m_val, t_val);
                    }

                    std::thread::sleep(Duration::from_millis(15));
                }

                let _ = client.Stop();
                CoTaskMemFree(Some(format_ptr as _));
                Ok(())
            }
        })();

        if capture_result.is_err() {
            // Durante reconexión de dispositivo (ej. AUDCLNT_E_DEVICE_INVALIDATED),
            // seguir emitiendo fallback a ~35 Hz por ~600ms antes de reintentar
            for _ in 0..20 {
                if !IS_VISUALIZER_RUNNING.load(Ordering::SeqCst) {
                    break;
                }
                let is_playing = crate::media_controller::get_media_state()
                    .map(|s| s.status == crate::media_controller::PlaybackStatus::Playing)
                    .unwrap_or(false);
                let (b, m, t) = if is_playing {
                    compute_fallback_bands(&mut fallback_phase)
                } else {
                    (
                        bass_norm.decay_to_zero(),
                        mid_norm.decay_to_zero(),
                        treble_norm.decay_to_zero(),
                    )
                };
                emit_bands(&app_handle, b, m, t);
                std::thread::sleep(Duration::from_millis(28));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_stays_at_zero() {
        let mut norm = DynamicBandNormalizer::new(0.01, 0.78, 0.38);
        for _ in 0..10 {
            assert_eq!(norm.process(0.002), 0.0);
        }
    }

    #[test]
    fn sustained_loud_bass_does_not_pin_at_maximum() {
        let mut norm = DynamicBandNormalizer::new(0.01, 0.78, 0.38);
        let mut last = 0.0;
        // Simular una pista con bajo continuo sostenido (0.35 RMS constante)
        for _ in 0..60 {
            last = norm.process(0.35);
        }
        // Con AGC + transitorios, una señal constante debe estabilizarse bien por debajo de 1.0
        assert!(
            last < 0.75,
            "La señal sostenida no debe quedarse clavada en 1.0 (valor: {})",
            last
        );
    }

    #[test]
    fn transient_kick_spikes_and_decays_quickly() {
        let mut norm = DynamicBandNormalizer::new(0.01, 0.78, 0.38);
        // Base moderada
        for _ in 0..25 {
            norm.process(0.10);
        }
        let before_kick = norm.process(0.10);
        let on_kick = norm.process(0.45);
        // Decaimiento tras 4 ticks de retorno a base
        let mut after_kick = on_kick;
        for _ in 0..4 {
            after_kick = norm.process(0.10);
        }

        assert!(on_kick > before_kick + 0.30, "El golpe debe generar un pico claro");
        assert!(
            after_kick < on_kick - 0.25,
            "Las ondas deben bajar rápidamente tras el golpe (pico: {}, después: {})",
            on_kick,
            after_kick
        );
    }

    #[test]
    fn detect_sample_encoding_handles_extensible_subformats() {
        assert_eq!(
            detect_sample_encoding(
                WAVE_FORMAT_EXTENSIBLE_TAG,
                32,
                Some(KSDATAFORMAT_SUBTYPE_IEEE_FLOAT_BYTES)
            ),
            SampleEncoding::Float32
        );
        assert_eq!(
            detect_sample_encoding(
                WAVE_FORMAT_EXTENSIBLE_TAG,
                32,
                Some(KSDATAFORMAT_SUBTYPE_PCM_BYTES)
            ),
            SampleEncoding::Pcm32
        );
        assert_eq!(
            detect_sample_encoding(
                WAVE_FORMAT_EXTENSIBLE_TAG,
                16,
                Some(KSDATAFORMAT_SUBTYPE_PCM_BYTES)
            ),
            SampleEncoding::Pcm16
        );
        assert_eq!(
            detect_sample_encoding(WAVE_FORMAT_PCM_TAG, 32, None),
            SampleEncoding::Pcm32
        );
    }

    #[test]
    fn sanitize_sample_clamps_and_eliminates_non_finite() {
        assert_eq!(sanitize_sample(f32::NAN), 0.0);
        assert_eq!(sanitize_sample(f32::INFINITY), 0.0);
        assert_eq!(sanitize_sample(2.5), 1.0);
        assert_eq!(sanitize_sample(-3.0), -1.0);
        assert_eq!(sanitize_sample(0.42), 0.42);
    }
}
