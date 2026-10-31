# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-10-30

### Added
- High-performance amplitude modulation (AM) engine synthesizing baseband I/Q and real carrier audio signals.
- Multi-mode AM transmission support:
  - **DSB-FC (Double Sideband Full Carrier)**: Standard commercial AM with configurable modulation index $m$.
  - **DSB-SC (Double Sideband Suppressed Carrier)**: Power-efficient carrier-free AM modulation.
  - **SSB-USB (Single Sideband Upper Sideband)**: Hilbert transform FIR filter phase-shift modulation for amateur radio HF.
  - **SSB-LSB (Single Sideband Lower Sideband)**: Lower sideband synthesis with Blackman-windowed Hilbert filter.
- Audio subcarrier synthesis (e.g., 2400 Hz amplitude-modulated subcarrier for NOAA APT satellite transmissions).
- Real-time linear resampling matching arbitrary SDR sample rates.
- Input decoders for lossless WAV and compressed MP3 audio files.
- SDR Exporters:
  - 2-channel stereo WAV I/Q files (16-bit PCM).
  - Mono real-carrier WAV audio files.
  - Raw interleaved float32 binary files.
  - Direct stdout streaming (`int8` HackRF, `int16`, `float32`).
- Multi-target compilation support:
  - Standalone command-line interface (`am-cli`).
  - Native Rust crate (`am_modulator`).
  - WebAssembly module (`wasm32-unknown-unknown` with `wasm-bindgen`).
  - C dynamic library (`cdylib` / `.dll` / `.so`).
- Automated test suite validating DSB-FC, DSB-SC, Hilbert FIR, and SSB demodulation phase properties.
