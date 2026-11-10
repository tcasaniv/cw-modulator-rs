use clap::Parser;
use cw_modulator::{generate_cw_audio, generate_cw_iq, write_audio_wav, write_iq_raw_f32, write_iq_wav, CwConfig};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "cw-cli",
    version = "0.1.0",
    about = "International Morse Code (CW) generator and RF modulator for SDR"
)]
struct Args {
    #[arg(short = 't', long = "text", default_value = "CQ CQ DE SDR")]
    text: String,

    #[arg(short = 'w', long = "wpm", default_value_t = 20.0)]
    wpm: f32,

    #[arg(short = 'f', long = "tone", default_value_t = 700.0)]
    tone_freq_hz: f32,

    #[arg(short = 'r', long = "rate", default_value_t = 48000)]
    sample_rate: u32,

    #[arg(long = "ramp-ms", default_value_t = 5.0)]
    rise_fall_ms: f32,

    #[arg(long = "if-freq", default_value_t = 0.0)]
    carrier_freq_hz: f32,

    #[arg(long = "iq")]
    iq_mode: bool,

    #[arg(short = 'o', long = "output")]
    output: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let config = CwConfig {
        wpm: args.wpm,
        sample_rate: args.sample_rate,
        tone_freq_hz: args.tone_freq_hz,
        rise_fall_ms: args.rise_fall_ms,
        carrier_freq_hz: args.carrier_freq_hz,
    };

    if args.iq_mode {
        let iq = generate_cw_iq(&args.text, &config);
        if args.output.extension().map_or(false, |ext| ext == "wav") {
            write_iq_wav(&args.output, &iq, args.sample_rate)?;
        } else {
            write_iq_raw_f32(&args.output, &iq)?;
        }
        println!("Wrote {} CW IQ samples to {:?}", iq.len(), args.output);
    } else {
        let audio = generate_cw_audio(&args.text, &config);
        write_audio_wav(&args.output, &audio, args.sample_rate)?;
        println!("Wrote {} CW audio samples to {:?}", audio.len(), args.output);
    }

    Ok(())
}
