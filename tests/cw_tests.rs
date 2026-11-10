use cw_modulator::*;

#[test]
fn test_text_to_morse_translation() {
    let morse = text_to_morse("SOS");
    assert_eq!(morse, "... --- ...");

    let hello = text_to_morse("CQ CQ");
    assert_eq!(hello, "-.-. --.-   -.-. --.-");
}

#[test]
fn test_cw_envelope_generation() {
    let cfg = CwConfig {
        wpm: 20.0,
        sample_rate: 10000,
        tone_freq_hz: 700.0,
        rise_fall_ms: 5.0,
        carrier_freq_hz: 0.0,
    };
    let env = synthesis::generate_cw_envelope("E", &cfg); // 1 dit
    assert!(!env.is_empty());
    let max = env.iter().cloned().fold(0.0f32, f32::max);
    assert!((max - 1.0).abs() < 1e-4);
}

#[test]
fn test_cw_audio_and_iq() {
    let cfg = CwConfig {
        wpm: 25.0,
        sample_rate: 8000,
        tone_freq_hz: 800.0,
        rise_fall_ms: 4.0,
        carrier_freq_hz: 1000.0,
    };
    let audio = generate_cw_audio("TEST", &cfg);
    let iq = generate_cw_iq("TEST", &cfg);
    assert_eq!(audio.len(), iq.len());
}
