use std::f32::consts::PI;

#[derive(Debug, Clone)]
pub struct CwConfig {
    pub wpm: f32,             // Palabras por minuto estándar París (ej. 20 WPM)
    pub sample_rate: u32,     // Tasa de muestreo (ej. 48000 Hz)
    pub tone_freq_hz: f32,    // Frecuencia sidetone de audio (ej. 700 Hz)
    pub rise_fall_ms: f32,    // Tiempo de rampa coseno alzado (ej. 5.0 ms)
    pub carrier_freq_hz: f32, // Desplazamiento IF en portadora CW (0.0 = banda base)
}

impl Default for CwConfig {
    fn default() -> Self {
        Self {
            wpm: 20.0,
            sample_rate: 48000,
            tone_freq_hz: 700.0,
            rise_fall_ms: 5.0,
            carrier_freq_hz: 0.0,
        }
    }
}

/// Genera la envolvente analógica suave (0.0 a 1.0) con rampa coseno alzado anti-clicks
pub fn generate_cw_envelope(text: &str, config: &CwConfig) -> Vec<f32> {
    // Estándar de París: 1 palabra = 50 unidades 'dit'
    // dit_duration = 1200 / wpm (en milisegundos)
    let dit_secs = 1.2 / config.wpm.max(1.0);
    let dah_secs = 3.0 * dit_secs;
    let intra_char_space_secs = dit_secs; // Espacio entre dits/dahs del mismo carácter
    let inter_char_space_secs = 3.0 * dit_secs; // Espacio entre letras
    let inter_word_space_secs = 7.0 * dit_secs; // Espacio entre palabras

    let mut envelope = Vec::new();
    let ramp_samples = ((config.rise_fall_ms / 1000.0) * (config.sample_rate as f32)).round().max(1.0) as usize;

    let words: Vec<&str> = text.split_whitespace().collect();
    for (w_idx, &word) in words.iter().enumerate() {
        let chars: Vec<char> = word.chars().collect();
        for (c_idx, &c) in chars.iter().enumerate() {
            if let Some(morse) = crate::morse_table::char_to_morse(c) {
                let symbols: Vec<char> = morse.chars().collect();
                for (s_idx, &sym) in symbols.iter().enumerate() {
                    let duration = if sym == '.' { dit_secs } else { dah_secs };
                    let total_samples = (duration * (config.sample_rate as f32)).round() as usize;

                    // Pulso con flancos coseno alzado (Raised-Cosine edges)
                    let active_ramp = ramp_samples.min(total_samples / 2);
                    for n in 0..total_samples {
                        let level = if n < active_ramp {
                            0.5 * (1.0 - ((n as f32) * PI / (active_ramp as f32)).cos())
                        } else if n >= total_samples - active_ramp {
                            let rem = total_samples - 1 - n;
                            0.5 * (1.0 - ((rem as f32) * PI / (active_ramp as f32)).cos())
                        } else {
                            1.0
                        };
                        envelope.push(level);
                    }

                    // Silencio entre elementos del mismo carácter
                    if s_idx + 1 < symbols.len() {
                        let space_samples = (intra_char_space_secs * (config.sample_rate as f32)).round() as usize;
                        envelope.resize(envelope.len() + space_samples, 0.0);
                    }
                }

                // Silencio entre caracteres
                if c_idx + 1 < chars.len() {
                    let space_samples = (inter_char_space_secs * (config.sample_rate as f32)).round() as usize;
                    envelope.resize(envelope.len() + space_samples, 0.0);
                }
            }
        }

        // Silencio entre palabras
        if w_idx + 1 < words.len() {
            let space_samples = (inter_word_space_secs * (config.sample_rate as f32)).round() as usize;
            envelope.resize(envelope.len() + space_samples, 0.0);
        }
    }

    envelope
}

/// Genera señal de audio mono para escucha sidetone (ej. 700 Hz)
pub fn generate_cw_audio(text: &str, config: &CwConfig) -> Vec<f32> {
    let envelope = generate_cw_envelope(text, config);
    let mut audio = Vec::with_capacity(envelope.len());
    let phase_inc = 2.0 * PI * config.tone_freq_hz / (config.sample_rate as f32);

    for (idx, &env) in envelope.iter().enumerate() {
        let phase = (idx as f32) * phase_inc;
        audio.push(env * phase.sin());
    }
    audio
}

/// Genera señal I/Q analítica para transmisión CW en radiofrecuencia (SDR)
pub fn generate_cw_iq(text: &str, config: &CwConfig) -> Vec<(f32, f32)> {
    let envelope = generate_cw_envelope(text, config);
    let mut iq = Vec::with_capacity(envelope.len());
    let phase_inc = 2.0 * PI * config.carrier_freq_hz / (config.sample_rate as f32);

    for (idx, &env) in envelope.iter().enumerate() {
        if config.carrier_freq_hz.abs() > 1e-4 {
            let phase = (idx as f32) * phase_inc;
            iq.push((env * phase.cos(), env * phase.sin()));
        } else {
            // Portadora pura en banda base
            iq.push((env, 0.0));
        }
    }
    iq
}
