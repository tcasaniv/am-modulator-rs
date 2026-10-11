#[cfg(test)]
mod tests {
    use am_modulator::*;
    use std::f32::consts::PI;

    #[test]
    fn test_dsb_fc_envelope() {
        let audio: Vec<f32> = (0..1000)
            .map(|i| (2.0 * PI * 1000.0 * i as f32 / 48000.0).sin())
            .collect();

        let mod_index = 0.8;
        let iq = am_modulate_iq(&audio, 48000, 288000, mod_index, AmMode::DsbFc, 0.0);
        assert!(!iq.is_empty());

        // En DSB-FC sin offset, Q debe ser 0.0 e I debe ser no negativo
        for &(i, q) in &iq {
            assert_eq!(q, 0.0);
            assert!(i >= 0.0, "I no debe ser negativo en DSB-FC con m <= 1.0");
        }
    }

    #[test]
    fn test_dsb_sc_suppressed_carrier() {
        let audio = vec![0.0f32; 500]; // Señal nula
        let iq = am_modulate_iq(&audio, 44100, 44100, 1.0, AmMode::DsbSc, 0.0);
        assert_eq!(iq.len(), 500);

        // Sin señal de audio y portadora suprimida, la salida debe ser 0
        for &(i, q) in &iq {
            assert_eq!(i, 0.0);
            assert_eq!(q, 0.0);
        }
    }

    #[test]
    fn test_ssb_hilbert_quadrature() {
        let audio: Vec<f32> = (0..2000)
            .map(|i| (2.0 * PI * 1000.0 * i as f32 / 48000.0).sin())
            .collect();

        let usb = am_modulate_iq(&audio, 48000, 48000, 1.0, AmMode::SsbUsb, 0.0);
        let lsb = am_modulate_iq(&audio, 48000, 48000, 1.0, AmMode::SsbLsb, 0.0);

        assert_eq!(usb.len(), 2000);
        assert_eq!(lsb.len(), 2000);

        // En SSB, la componente Q debe tener energía (no ser toda cero)
        let q_energy: f32 = usb.iter().map(|&(_, q)| q * q).sum();
        assert!(q_energy > 1.0, "La componente de cuadratura Q debe tener energía no nula");
    }

    #[test]
    fn test_real_audio_am_carrier() {
        let audio = vec![1.0f32; 1000];
        let modulated = am_modulate_real_audio(&audio, 44100, 2400.0, 0.8);
        assert_eq!(modulated.len(), 1000);

        for &s in &modulated {
            assert!(s.abs() <= 1.0, "La muestra debe estar acotada a [-1.0, 1.0]");
        }
    }

    #[test]
    fn test_write_and_read_audio_wav() {
        let temp_dir = std::env::temp_dir();
        let wav_path = temp_dir.join("test_am_audio_output.wav");

        let samples = vec![0.0f32, 0.5, -0.5, 0.2];
        write_audio_wav(&wav_path, &samples, 11025).unwrap();

        let reader = hound::WavReader::open(&wav_path).unwrap();
        let spec = reader.spec();
        assert_eq!(spec.channels, 1);
        assert_eq!(spec.sample_rate, 11025);
        assert_eq!(spec.bits_per_sample, 16);

        let _ = std::fs::remove_file(wav_path);
    }
}
