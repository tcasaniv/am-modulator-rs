use std::f32::consts::PI;

pub const DEFAULT_SDR_SAMPLE_RATE: u32 = 288_000;
pub const DEFAULT_MODULATION_INDEX: f32 = 0.8;
pub const DEFAULT_AUDIO_CARRIER_FREQ: f32 = 2400.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmMode {
    /// AM comercial convencional: Doble banda lateral con portadora completa (DSB-FC)
    DsbFc,
    /// Doble banda lateral con portadora suprimida (DSB-SC)
    DsbSc,
    /// Banda lateral única superior (SSB - USB)
    SsbUsb,
    /// Banda lateral única inferior (SSB - LSB)
    SsbLsb,
}

/// Diseña un filtro FIR Hilbert de orden impar N para calcular la señal analítica (defasaje de 90 grados)
fn hilbert_fir(n_taps: usize) -> Vec<f32> {
    assert!(n_taps % 2 == 1, "n_taps debe ser impar");
    let mid = (n_taps / 2) as isize;
    let mut taps = vec![0.0f32; n_taps];

    for (i, tap) in taps.iter_mut().enumerate().take(n_taps) {
        let k = i as isize - mid;
        if k % 2 != 0 {
            // h[k] = 2 / (pi * k)
            let ideal = 2.0 / (PI * k as f32);
            // Ventana Blackman
            let w = 0.42
                - 0.5 * (2.0 * PI * i as f32 / (n_taps - 1) as f32).cos()
                + 0.08 * (4.0 * PI * i as f32 / (n_taps - 1) as f32).cos();
            *tap = ideal * w;
        } else {
            *tap = 0.0;
        }
    }
    taps
}

/// Aplica la transformada de Hilbert a la señal de entrada, devolviendo la componente en cuadratura Q
fn compute_hilbert(input: &[f32], taps: &[f32]) -> Vec<f32> {
    let n = input.len();
    let mut out = vec![0.0f32; n];

    for i in 0..n {
        let mut sum = 0.0f32;
        for (j, &h) in taps.iter().enumerate() {
            if i >= j {
                sum += h * input[i - j];
            }
        }
        out[i] = sum;
    }
    out
}

/// Modula una señal de audio a señal I/Q analítica en banda base compleja (AM)
///
/// Parámetros:
/// - `audio_samples`: Muestras de audio normalizadas en [-1.0, 1.0]
/// - `audio_rate`: Tasa de muestreo original del audio
/// - `sdr_sample_rate`: Tasa de muestreo del SDR
/// - `mod_index`: Índice de modulación m (ej. 0.8 a 1.0)
/// - `mode`: Modo de modulación AM (DSB-FC, DSB-SC, SSB USB, SSB LSB)
/// - `carrier_offset`: Desplazamiento de frecuencia portadora en Hz (0.0 para DC directa)
pub fn am_modulate_iq(
    audio_samples: &[f32],
    audio_rate: u32,
    sdr_sample_rate: u32,
    mod_index: f32,
    mode: AmMode,
    carrier_offset: f32,
) -> Vec<(f32, f32)> {
    if audio_samples.is_empty() {
        return Vec::new();
    }

    // Remuestreo a tasa SDR
    let duration = audio_samples.len() as f64 / audio_rate as f64;
    let n_sdr = (duration * sdr_sample_rate as f64).round() as usize;
    if n_sdr == 0 {
        return Vec::new();
    }

    let src_len = audio_samples.len();
    let ratio = (src_len - 1) as f64 / ((n_sdr - 1).max(1) as f64);
    let mut resampled = Vec::with_capacity(n_sdr);

    for j in 0..n_sdr {
        let src_pos = j as f64 * ratio;
        let src_idx = src_pos.floor() as usize;
        let frac = (src_pos - src_idx as f64) as f32;

        let a1 = audio_samples[src_idx];
        let a2 = if src_idx + 1 < src_len {
            audio_samples[src_idx + 1]
        } else {
            a1
        };
        let audio_val = (a1 + frac * (a2 - a1)).clamp(-1.0, 1.0);
        resampled.push(audio_val);
    }

    let mut iq_samples = Vec::with_capacity(n_sdr);
    let m = mod_index.clamp(0.0, 2.0);

    match mode {
        AmMode::DsbFc => {
            // I = 0.5 * (1 + m * x), Q = 0 (escalado para evitar clipping de amplitud)
            let scale = 0.5 / (1.0 + m).max(1.0);
            for (n, &x) in resampled.iter().enumerate() {
                let env = (1.0 + m * x) * scale;
                if carrier_offset != 0.0 {
                    let phase = 2.0 * PI * carrier_offset * n as f32 / sdr_sample_rate as f32;
                    iq_samples.push((env * phase.cos(), env * phase.sin()));
                } else {
                    iq_samples.push((env, 0.0));
                }
            }
        }
        AmMode::DsbSc => {
            // I = m * x, Q = 0
            let scale = 0.5;
            for (n, &x) in resampled.iter().enumerate() {
                let val = m * x * scale;
                if carrier_offset != 0.0 {
                    let phase = 2.0 * PI * carrier_offset * n as f32 / sdr_sample_rate as f32;
                    iq_samples.push((val * phase.cos(), val * phase.sin()));
                } else {
                    iq_samples.push((val, 0.0));
                }
            }
        }
        AmMode::SsbUsb | AmMode::SsbLsb => {
            let filter_taps = hilbert_fir(65);
            let delay = filter_taps.len() / 2;
            let q_hilbert = compute_hilbert(&resampled, &filter_taps);

            let is_usb = mode == AmMode::SsbUsb;
            let scale = 0.5;

            for n in 0..n_sdr {
                let delayed_x = if n >= delay {
                    resampled[n - delay]
                } else {
                    resampled[0]
                };
                let q_val = if is_usb {
                    q_hilbert[n]
                } else {
                    -q_hilbert[n]
                };

                let i_base = delayed_x * scale;
                let q_base = q_val * scale;

                if carrier_offset != 0.0 {
                    let phase = 2.0 * PI * carrier_offset * n as f32 / sdr_sample_rate as f32;
                    let cos_p = phase.cos();
                    let sin_p = phase.sin();
                    let i_rot = i_base * cos_p - q_base * sin_p;
                    let q_rot = i_base * sin_p + q_base * cos_p;
                    iq_samples.push((i_rot, q_rot));
                } else {
                    iq_samples.push((i_base, q_base));
                }
            }
        }
    }

    iq_samples
}

/// Genera una señal de audio real mono (PCM) modulada en AM sobre una frecuencia portadora específica
/// (por ejemplo, subportadora de 2400 Hz como en satélites APT)
pub fn am_modulate_real_audio(
    audio_samples: &[f32],
    audio_rate: u32,
    carrier_freq: f32,
    mod_index: f32,
) -> Vec<f32> {
    if audio_samples.is_empty() {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(audio_samples.len());
    let m = mod_index.clamp(0.0, 1.0);
    let scale = 1.0 / (1.0 + m).max(1.0);

    for (n, &x) in audio_samples.iter().enumerate() {
        let phase = 2.0 * PI * carrier_freq * n as f32 / audio_rate as f32;
        let env = (1.0 + m * x.clamp(-1.0, 1.0)) * scale;
        out.push(env * phase.cos());
    }

    out
}
