pub mod audio;
pub mod modulation;
pub mod output;

pub use audio::{load_audio_file, normalize, resample_linear, AudioData};
pub use modulation::{
    am_modulate_iq, am_modulate_real_audio, AmMode, DEFAULT_AUDIO_CARRIER_FREQ,
    DEFAULT_MODULATION_INDEX, DEFAULT_SDR_SAMPLE_RATE,
};
pub use output::{
    write_audio_wav, write_iq_raw_f32, write_iq_stdout_float32, write_iq_stdout_int16,
    write_iq_stdout_int8, write_iq_wav,
};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn am_modulate_wasm(
    audio_samples: &[f32],
    audio_rate: u32,
    sdr_sample_rate: u32,
    mod_index: f32,
) -> Vec<f32> {
    let iq = am_modulate_iq(
        audio_samples,
        audio_rate,
        sdr_sample_rate,
        mod_index,
        AmMode::DsbFc,
        0.0,
    );
    let mut interleaved = Vec::with_capacity(iq.len() * 2);
    for (i, q) in iq {
        interleaved.push(i);
        interleaved.push(q);
    }
    interleaved
}
