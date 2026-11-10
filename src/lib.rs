pub mod morse_table;
pub mod output;
pub mod synthesis;

pub use morse_table::{char_to_morse, text_to_morse};
pub use output::{write_audio_wav, write_iq_raw_f32, write_iq_wav};
pub use synthesis::{
    generate_cw_audio, generate_cw_iq, CwConfig,
};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn text_to_cw_audio_wasm(
    text: &str,
    wpm: f32,
    tone_freq_hz: f32,
    sample_rate: u32,
) -> Vec<f32> {
    let config = CwConfig {
        wpm,
        sample_rate,
        tone_freq_hz,
        rise_fall_ms: 5.0,
        carrier_freq_hz: 0.0,
    };
    generate_cw_audio(text, &config)
}
