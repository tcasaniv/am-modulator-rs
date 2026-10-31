# am-modulator-rs 📻📡🦀

Read this in: [English](README.md) | [Español](README_es.md)

[![Crates.io](https://img.shields.io/crates/v/am-modulator.svg)](https://crates.io/crates/am-modulator)
[![Docs.rs](https://docs.rs/am-modulator/badge.svg)](https://docs.rs/am-modulator)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![CI](https://github.com/tcasaniv/am-modulator-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tcasaniv/am-modulator-rs/actions/workflows/ci.yml)

Ultra high-performance **Amplitude Modulation (AM)** DSP engine, audio subcarrier generator, and baseband **I/Q signal synthesizer** for Software-Defined Radios (SDR) implemented in **Rust**.

Convert any input audio file (**WAV** or **MP3**) into analytic I/Q signals ready for SDR transmitters (HackRF, PlutoSDR, LimeSDR, BladeRF, USRP) or into standard audio files with analog AM subcarriers (such as the 2400 Hz amplitude-modulated subcarrier used in NOAA APT satellite weather transmissions).

- 🚀 **Standalone Native CLI (`am-cli`)**: Fast command-line tool to synthesize WAV I/Q files, real-carrier WAV audio, raw binary streams, or real-time stdout streams to SDR hardware.
- 📦 **Native Rust Crate (`am_modulator`)**: Integrate multi-mode AM modulation directly into your Rust crates.
- 🌐 **WebAssembly (`wasm32-unknown-unknown`)**: Browser and edge DSP execution via `wasm-bindgen`.
- 🔌 **Dynamic C Library (`cdylib` / `.dll` / `.so`)**: FFI interface for Python (`ctypes`/`cffi`), C, C++, Go, and C#.

---

## ⚙️ Features & AM Modulation Modes

1. **Input Audio Support:**
   - 100% pure Rust audio decoding for **WAV** (PCM 8, 16, 24, 32-bit, float) and **MP3** (MPEG-1/2 Audio Layer III).
   - Automatic stereo-to-mono channel downmixing.
   - Peak volume normalization and gain control.

2. **AM Modulation Schemes:**
   - **DSB-FC (Double Sideband Full Carrier)**: Standard broadcast AM with carrier:
     $$s(t) = A [1 + m \cdot x(t)] \cos(2\pi f_c t)$$
     $$I[n] = A [1 + m \cdot x[n]], \quad Q[n] = 0.0$$
   - **DSB-SC (Double Sideband Suppressed Carrier)**: Power-efficient carrier-suppressed AM:
     $$I[n] = A \cdot m \cdot x[n], \quad Q[n] = 0.0$$
   - **SSB (Single Sideband - USB / LSB)**: Upper or lower sideband computed via 65-tap Blackman-windowed linear-phase FIR Hilbert transformer:
     $$s_{\text{USB}}[n] = x[n - D] + j \hat{x}[n]$$
     $$s_{\text{LSB}}[n] = x[n - D] - j \hat{x}[n]$$

3. **Dual Output Capabilities:**
   - **Baseband SDR I/Q Signal**: Analytic complex signal with optional intermediate frequency (IF) carrier offset.
   - **Real Audio Subcarrier**: Mono WAV audio file synthesized at an arbitrary audio carrier frequency (e.g., 2400 Hz for APT satellite signals).

4. **SDR Output Formats:**
   - 2-channel stereo WAV I/Q file (16-bit PCM).
   - Real-carrier mono WAV audio file (16-bit PCM).
   - Raw interleaved float32 binary file (`[I0, Q0, I1, Q1, ...]`).
   - Direct real-time stdout streaming in `int8` (HackRF), `int16`, or `float32`.

---

## 🛠️ Installation & Building

### Prerequisites
- [Rust & Cargo](https://rustup.rs/) (version 1.70 or later)

### 1. Build CLI and Dynamic C Library
```bash
cargo build --release
```

Artifacts located in `target/release/`:
- **CLI:** `am-cli` (or `am-cli.exe` on Windows)
- **Shared C Library:** `am_modulator.dll` (Windows), `libam_modulator.so` (Linux), or `libam_modulator.dylib` (macOS)

### 2. Build for WebAssembly
```bash
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --features wasm --release
```

---

## 🖥️ CLI Usage

### 1. Standard AM Modulation to WAV I/Q for SDR
```bash
# Modulate MP3 or WAV to WAV I/Q (288 kHz, AM DSB-FC with modulation index m = 0.8)
am-cli -i song.mp3 -o song_am_iq.wav

# Modulate with 100% modulation index (m = 1.0) and 1 MSPS SDR sample rate
am-cli -i song.wav -o song_am_iq.wav --sdr-rate 1000000 -m 1.0
```

### 2. Single Sideband Modulation (SSB - USB / LSB)
```bash
# Modulate voice in USB for HF amateur radio bands
am-cli -i voice.wav -o voice_usb_iq.wav --mode usb --sdr-rate 250000

# Modulate in LSB
am-cli -i voice.wav -o voice_lsb_iq.wav --mode lsb --sdr-rate 250000
```

### 3. Generate Audio WAV with AM Subcarrier (e.g. 2400 Hz APT)
```bash
am-cli -i audio.wav -w audio_am_2400hz.wav --carrier-freq 2400
```

### 4. Direct Streaming to HackRF via stdout Pipe
```bash
# Real-time streaming to HackRF on medium-wave AM broadcast band (1.4 MHz, 2 MSPS)
am-cli -i song.mp3 --sdr-rate 2000000 --stdout --stdout-format int8 \
  | hackrf_transfer -t - -f 1400000 -s 2000000 -a 1 -x 30
```

---

## 🦀 Using as a Rust Crate

Add to your `Cargo.toml`:
```toml
[dependencies]
am-modulator = "0.1"
```

Rust usage example:
```rust
use am_modulator::{load_audio_file, am_modulate_iq, write_iq_wav, AmMode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Load audio (MP3 or WAV)
    let audio = load_audio_file("audio.mp3")?;

    // 2. Modulate in AM DSB-FC at 1 MSPS with modulation index m = 0.85
    let sdr_rate = 1_000_000;
    let mod_index = 0.85;
    let iq = am_modulate_iq(
        &audio.samples,
        audio.sample_rate,
        sdr_rate,
        mod_index,
        AmMode::DsbFc,
        0.0,
    );

    // 3. Save to WAV I/Q file
    write_iq_wav("output_am_iq.wav", &iq, sdr_rate)?;

    Ok(())
}
```

---

## 🧪 Running Tests

```bash
cargo test
```

---

## 👤 Author

**Terry Joel Casani Valencia**
- GitHub: [@tcasaniv](https://github.com/tcasaniv)

---

## 📄 License

This project is licensed under the **GNU General Public License v3.0 or later** ([GPL-3.0-or-later](LICENSE)).
