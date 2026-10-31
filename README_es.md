# am-modulator-rs 📻📡🦀

Leer esto en: [English](README.md) | [Español](README_es.md)

[![Crates.io](https://img.shields.io/crates/v/am-modulator.svg)](https://crates.io/crates/am-modulator)
[![Docs.rs](https://docs.rs/am-modulator/badge.svg)](https://docs.rs/am-modulator)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![CI](https://github.com/tcasaniv/am-modulator-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tcasaniv/am-modulator-rs/actions/workflows/ci.yml)

Modulador de **Amplitud (AM)**, generador de subportadora de audio y señal **I/Q en banda base** para SDR de ultra alto rendimiento implementado en **Rust**.

Permite transformar cualquier archivo de audio de entrada (**WAV** o **MP3**) en señales analíticas I/Q para equipos SDR (HackRF, PlutoSDR, LimeSDR, BladeRF, USRP, etc.) o en archivos de audio con subportadora analógica AM (como la subportadora de 2400 Hz utilizada en transmisiones satelitales NOAA APT).

- 🚀 **CLI independiente nativo (`am-cli`)**: Línea de comandos rápida para modular audio a archivo WAV I/Q, audio con portadora real (.wav), archivo binario RAW o streaming en tiempo real vía `stdout` hacia transmisores SDR.
- 📦 **Crate Rust nativo (`am_modulator`)**: Para integrar el pipeline de modulación AM directamente en tus aplicaciones Rust.
- 🌐 **WebAssembly (`wasm32-unknown-unknown`)**: Para navegadores y entornos serverless vía `wasm-bindgen`.
- 🔌 **Librería dinámica C (`cdylib` / `.dll` / `.so`)**: Para llamadas FFI desde Python (`ctypes`/`cffi`), C, C++, Go o C#.

---

## ⚙️ Especificaciones y Modos AM Implementados

1. **Formatos de Entrada Compatibles:**
   - Decodificación 100% nativa en Rust de archivos **WAV** (PCM 8, 16, 24, 32-bit, float) y **MP3** (MPEG-1/2 Audio Layer III).
   - Conversión automática estéreo/multicanal a mono.
   - Normalización de volumen y control de ganancia.

2. **Modos de Modulación AM:**
   - **DSB-FC (Double Sideband Full Carrier)**: AM comercial estándar con portadora completa:
     $$s(t) = A [1 + m \cdot x(t)] \cos(2\pi f_c t)$$
     $$I[n] = A [1 + m \cdot x[n]], \quad Q[n] = 0.0$$
   - **DSB-SC (Double Sideband Suppressed Carrier)**: Doble banda lateral con portadora suprimida para máxima eficiencia energética:
     $$I[n] = A \cdot m \cdot x[n], \quad Q[n] = 0.0$$
   - **SSB (Single Sideband - USB / LSB)**: Banda lateral única (superior o inferior) calculada mediante transformada de Hilbert con filtro FIR de fase lineal de 65 coeficientes y ventana Blackman:
     $$s_{\text{USB}}[n] = x[n - D] + j \hat{x}[n]$$
     $$s_{\text{LSB}}[n] = x[n - D] - j \hat{x}[n]$$

3. **Salida Dual:**
   - **Señal SDR I/Q en banda base**: Compleja analítica con o sin desplazamiento de portadora (*IF offset*).
   - **Audio con portadora real**: Archivo WAV mono con portadora configurable (ej. 2400 Hz para subportadoras satelitales).

4. **Formatos de Salida SDR:**
   - Archivo WAV de 2 canales I/Q (16-bit PCM).
   - Archivo de audio WAV mono con modulación AM analógica (16-bit PCM).
   - Archivo binario RAW float32 interleaved (`[I0, Q0, I1, Q1, ...]`).
   - Streaming por tubería estándar (`stdout`) en `int8` (HackRF), `int16` o `float32`.

---

## 🛠️ Instalación y Compilación

### Requisitos previos
- [Rust & Cargo](https://rustup.rs/) (versión 1.70 o superior)

### 1. Compilar Ejecutable CLI y Librería Nativa Dinámica
```bash
cargo build --release
```

Artefactos generados en `target/release/`:
- **CLI:** `am-cli` (o `am-cli.exe` en Windows)
- **Librería Dinámica C:** `am_modulator.dll` (Windows), `libam_modulator.so` (Linux) o `libam_modulator.dylib` (macOS)

### 2. Compilar para WebAssembly
```bash
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --features wasm --release
```

---

## 🖥️ Uso como CLI

### 1. Modulación Básica a Archivo WAV I/Q para SDR
```bash
# Modular archivo MP3 o WAV a WAV I/Q (288 kHz, AM DSB-FC con índice 0.8)
am-cli -i cancion.mp3 -o cancion_am_iq.wav

# Ajustar índice de modulación al 100% (m = 1.0) y tasa de muestreo a 1 MHz
am-cli -i cancion.wav -o cancion_am_iq.wav --sdr-rate 1000000 -m 1.0
```

### 2. Modulación en Banda Lateral Única (SSB - USB / LSB)
```bash
# Modular voz en USB para radioaficionados en bandas HF
am-cli -i voz.wav -o voz_usb_iq.wav --mode usb --sdr-rate 250000

# Modular en LSB
am-cli -i voz.wav -o voz_lsb_iq.wav --mode lsb --sdr-rate 250000
```

### 3. Generar Audio WAV con Subportadora AM (ej. 2400 Hz estilo APT)
```bash
am-cli -i audio.wav -w audio_am_2400hz.wav --carrier-freq 2400
```

### 4. Transmisión Directa a HackRF vía Tubería (`stdout`)
```bash
# Streaming en tiempo real a HackRF en banda de onda media (AM) o HF
am-cli -i cancion.mp3 --sdr-rate 2000000 --stdout --stdout-format int8 \
  | hackrf_transfer -t - -f 1400000 -s 2000000 -a 1 -x 30
```

---

## 🦀 Uso como Librería Nativa en Rust

Agrega en tu `Cargo.toml`:
```toml
[dependencies]
am-modulator = "0.1"
```

Ejemplo en código Rust:
```rust
use am_modulator::{load_audio_file, am_modulate_iq, write_iq_wav, AmMode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Cargar audio (MP3 o WAV)
    let audio = load_audio_file("audio.mp3")?;

    // 2. Modular en AM DSB-FC a tasa de SDR de 1 MHz y m = 0.85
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

    // 3. Guardar archivo WAV I/Q
    write_iq_wav("salida_am_iq.wav", &iq, sdr_rate)?;

    Ok(())
}
```

---

## 🧪 Pruebas Automatizadas

```bash
cargo test
```

---

## 👤 Autor

**Terry Joel Casani Valencia**
- GitHub: [@tcasaniv](https://github.com/tcasaniv)

---

## 📄 Licencia

Este proyecto está bajo la licencia **GPL-3.0-or-later**. Consulta el archivo [LICENSE](LICENSE) para más detalles.
