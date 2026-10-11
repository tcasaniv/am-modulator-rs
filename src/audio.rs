use std::fs::File;
use std::path::Path;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

#[derive(Debug, Clone)]
pub struct AudioData {
    /// Muestras de audio normalizadas en [-1.0, 1.0] (mono)
    pub samples: Vec<f32>,
    /// Frecuencia de muestreo original del audio (Hz)
    pub sample_rate: u32,
    /// Canales originales antes del downmix
    pub original_channels: usize,
}

/// Carga un archivo de audio (WAV o MP3), lo convierte a mono y normaliza a [-1.0, 1.0]
pub fn load_audio_file<P: AsRef<Path>>(path: P) -> Result<AudioData, Box<dyn std::error::Error>> {
    let path = path.as_ref();
    let file = File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let meta_opts = MetadataOptions::default();
    let fmt_opts = FormatOptions::default();

    let probed = symphonia::default::get_probe().format(&hint, mss, &fmt_opts, &meta_opts)?;
    let mut format = probed.format;

    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or("No se encontró ninguna pista de audio válida en el archivo")?;

    let track_id = track.id;
    let sample_rate = track
        .codec_params
        .sample_rate
        .ok_or("No se pudo determinar la tasa de muestreo del audio")?;

    let dec_opts = DecoderOptions::default();
    let mut decoder = symphonia::default::get_codecs().make(&track.codec_params, &dec_opts)?;

    let mut mono_samples = Vec::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;
    let mut original_channels = 1;

    loop {
        let packet = match format.next_packet() {
            Ok(pkt) => pkt,
            Err(SymphoniaError::IoError(ref err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(SymphoniaError::IoError(_)) => break,
            Err(err) => return Err(Box::new(err)),
        };

        if packet.track_id() != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(decoded) => {
                let spec = *decoded.spec();
                original_channels = spec.channels.count();

                if sample_buf.is_none() {
                    sample_buf = Some(SampleBuffer::<f32>::new(decoded.capacity() as u64, spec));
                }

                if let Some(buf) = sample_buf.as_mut() {
                    buf.copy_interleaved_ref(decoded);
                    let n_ch = spec.channels.count();
                    for frame in buf.samples().chunks_exact(n_ch) {
                        let mono: f32 = frame.iter().sum::<f32>() / n_ch as f32;
                        mono_samples.push(mono);
                    }
                }
            }
            Err(SymphoniaError::DecodeError(_)) => {
                // Error recuperable en frame de audio corrupto, continuar decodificando
                continue;
            }
            Err(SymphoniaError::IoError(_)) => break,
            Err(err) => return Err(Box::new(err)),
        }
    }

    if mono_samples.is_empty() {
        return Err("El archivo de audio está vacío o no contiene muestras legibles".into());
    }

    Ok(AudioData {
        samples: mono_samples,
        sample_rate,
        original_channels,
    })
}

/// Remuestrea muestras de audio linealmente desde `src_rate` hacia `dst_rate`
pub fn resample_linear(input: &[f32], src_rate: u32, dst_rate: u32) -> Vec<f32> {
    if input.is_empty() || src_rate == dst_rate {
        return input.to_vec();
    }

    let duration = input.len() as f64 / src_rate as f64;
    let n_dst = (duration * dst_rate as f64).round() as usize;

    if n_dst == 0 {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(n_dst);
    let ratio = (input.len() - 1) as f64 / ((n_dst - 1).max(1) as f64);

    for j in 0..n_dst {
        let src_pos = j as f64 * ratio;
        let idx = src_pos.floor() as usize;
        let frac = (src_pos - idx as f64) as f32;

        let s1 = input[idx];
        let s2 = if idx + 1 < input.len() { input[idx + 1] } else { s1 };
        out.push(s1 + frac * (s2 - s1));
    }

    out
}

/// Normaliza el volumen del audio al rango pico especificado (por defecto 1.0)
pub fn normalize(samples: &mut [f32], target_peak: f32) {
    if samples.is_empty() {
        return;
    }

    let max_peak = samples.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
    if max_peak > 1e-6 {
        let gain = target_peak / max_peak;
        for s in samples.iter_mut() {
            *s *= gain;
        }
    }
}
