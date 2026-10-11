use am_modulator::{
    am_modulate_iq, am_modulate_real_audio, load_audio_file, normalize, write_audio_wav,
    write_iq_raw_f32, write_iq_stdout_float32, write_iq_stdout_int16, write_iq_stdout_int8,
    write_iq_wav, AmMode, DEFAULT_AUDIO_CARRIER_FREQ, DEFAULT_MODULATION_INDEX,
    DEFAULT_SDR_SAMPLE_RATE,
};
use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum StdoutFormat {
    /// Muestras entrelazadas int16 LE (para GNU Radio / SatDump / SDR)
    Int16,
    /// Muestras entrelazadas int8 (para hackrf_transfer -t -)
    Int8,
    /// Muestras entrelazadas float32 LE (para GNU Radio / SoapySDR)
    Float32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum ModeArg {
    /// Doble banda lateral con portadora completa (AM comercial convencional DSB-FC)
    DsbFc,
    /// Doble banda lateral con portadora suprimida (DSB-SC)
    DsbSc,
    /// Banda lateral única superior (SSB - USB)
    Usb,
    /// Banda lateral única inferior (SSB - LSB)
    Lsb,
}

#[derive(Parser, Debug)]
#[command(
    name = "am-cli",
    author = "APT-Tx / SDR Contributors",
    version,
    about = "Modulador de Amplitud (AM) de alto rendimiento en Rust para señales SDR y audio con portadora (WAV/MP3 a I/Q o WAV)"
)]
struct Args {
    /// Ruta del archivo de audio de entrada (.wav o .mp3)
    #[arg(short = 'i', long = "input", required = true)]
    input: PathBuf,

    /// Ruta de salida para archivo WAV con señal I/Q (2 canales, 16-bit PCM para SDR)
    #[arg(short = 'o', long = "out-iq-wav", value_name = "IQ_WAV_FILE")]
    out_iq_wav: Option<PathBuf>,

    /// Ruta de salida para archivo de audio WAV mono modulado con portadora real audible/RF
    #[arg(short = 'w', long = "out-audio-wav", value_name = "AUDIO_WAV_FILE")]
    out_audio_wav: Option<PathBuf>,

    /// Ruta de salida para archivo binario RAW I/Q (float32 entrelazado)
    #[arg(long = "out-iq-raw", value_name = "IQ_RAW_FILE")]
    out_iq_raw: Option<PathBuf>,

    /// Emitir muestras I/Q por stdout para transmisión directa por SDR (HackRF, etc.)
    #[arg(long)]
    stdout: bool,

    /// Formato de muestras para la salida por stdout
    #[arg(long, value_enum, default_value = "int16")]
    stdout_format: StdoutFormat,

    /// Tasa de muestreo de la señal SDR I/Q en Hz (ej. 288000, 1000000, 2400000)
    #[arg(short = 's', long = "sdr-rate", default_value_t = DEFAULT_SDR_SAMPLE_RATE)]
    sdr_rate: u32,

    /// Índice de modulación m (entre 0.0 y 1.0, por defecto: 0.8)
    #[arg(short = 'm', long = "mod-index", default_value_t = DEFAULT_MODULATION_INDEX)]
    mod_index: f32,

    /// Modo de modulación AM: dsb-fc (predeterminado), dsb-sc, usb, lsb
    #[arg(long, value_enum, default_value = "dsb-fc")]
    mode: ModeArg,

    /// Frecuencia de portadora para audio WAV mono en Hz (por defecto: 2400.0)
    #[arg(short = 'c', long = "carrier-freq", default_value_t = DEFAULT_AUDIO_CARRIER_FREQ)]
    carrier_freq: f32,

    /// Desplazamiento de frecuencia portadora (IF offset) para señal SDR I/Q en Hz
    #[arg(long = "offset", default_value_t = 0.0)]
    offset: f32,

    /// Factor de ganancia/amplitud de audio (por defecto: 1.0)
    #[arg(short = 'g', long = "gain", default_value_t = 1.0)]
    gain: f32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let am_mode = match args.mode {
        ModeArg::DsbFc => AmMode::DsbFc,
        ModeArg::DsbSc => AmMode::DsbSc,
        ModeArg::Usb => AmMode::SsbUsb,
        ModeArg::Lsb => AmMode::SsbLsb,
    };

    if !args.stdout {
        eprintln!("==================================================");
        eprintln!("            AM Audio to SDR I/Q Modulator         ");
        eprintln!("==================================================");
        eprintln!("Audio Entrada:     {}", args.input.display());
        eprintln!("Modo AM:           {:?}", am_mode);
        eprintln!("Índice Modulación: {:.2}", args.mod_index);
        eprintln!("Tasa SDR I/Q:      {} Hz", args.sdr_rate);
        if args.offset != 0.0 {
            eprintln!("Portadora Offset:  {:.1} kHz", args.offset / 1000.0);
        }
        if let Some(ref p) = args.out_iq_wav {
            eprintln!("Salida I/Q WAV:    {}", p.display());
        }
        if let Some(ref p) = args.out_audio_wav {
            eprintln!("Salida Audio WAV:  {} (Portadora: {} Hz)", p.display(), args.carrier_freq);
        }
        if let Some(ref p) = args.out_iq_raw {
            eprintln!("Salida I/Q RAW:    {}", p.display());
        }
        if args.stdout {
            eprintln!("Salida stdout:     activada ({:?})", args.stdout_format);
        }
        eprintln!("--------------------------------------------------");
    }

    let t0 = Instant::now();

    // 1. Cargar archivo de audio (WAV o MP3)
    let audio = load_audio_file(&args.input)?;
    if !args.stdout {
        eprintln!(
            "Audio cargado: {} muestras ({:.2}s a {} Hz, canales originales: {})",
            audio.samples.len(),
            audio.samples.len() as f32 / audio.sample_rate as f32,
            audio.sample_rate,
            audio.original_channels
        );
    }

    // 2. Normalizar y escalar por ganancia
    let mut processed_audio = audio.samples;
    normalize(&mut processed_audio, args.gain.clamp(0.01, 2.0));

    // 3. Generar audio real modulado si fue solicitado
    if let Some(ref audio_wav_path) = args.out_audio_wav {
        let audio_mod = am_modulate_real_audio(
            &processed_audio,
            audio.sample_rate,
            args.carrier_freq,
            args.mod_index,
        );
        write_audio_wav(audio_wav_path, &audio_mod, audio.sample_rate)?;
    }

    // 4. Modular en AM a banda base I/Q
    let iq_samples = am_modulate_iq(
        &processed_audio,
        audio.sample_rate,
        args.sdr_rate,
        args.mod_index,
        am_mode,
        args.offset,
    );

    let t_mod = t0.elapsed();
    if !args.stdout {
        eprintln!(
            "Modulación AM completada en {:.2?}: {} muestras I/Q generadas.",
            t_mod,
            iq_samples.len()
        );
    }

    // 5. Exportar salidas I/Q configuradas
    if let Some(ref wav_path) = args.out_iq_wav {
        write_iq_wav(wav_path, &iq_samples, args.sdr_rate)?;
    }

    if let Some(ref raw_path) = args.out_iq_raw {
        write_iq_raw_f32(raw_path, &iq_samples, args.sdr_rate)?;
    }

    if args.stdout {
        match args.stdout_format {
            StdoutFormat::Int16 => write_iq_stdout_int16(&iq_samples)?,
            StdoutFormat::Int8 => write_iq_stdout_int8(&iq_samples)?,
            StdoutFormat::Float32 => write_iq_stdout_float32(&iq_samples)?,
        }
    } else if args.out_iq_wav.is_none() && args.out_iq_raw.is_none() && args.out_audio_wav.is_none() {
        // Por defecto guardar out_am_iq.wav si no se seleccionó ninguna opción de salida
        let default_path = PathBuf::from("out_am_iq.wav");
        write_iq_wav(&default_path, &iq_samples, args.sdr_rate)?;
    }

    if !args.stdout {
        eprintln!("Proceso finalizado exitosamente.");
    }

    Ok(())
}
