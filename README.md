# cw-modulator

[![Crates.io](https://img.shields.io/crates/v/cw-modulator.svg)](https://crates.io/crates/cw-modulator)
[![Documentation](https://docs.rs/cw-modulator/badge.svg)](https://docs.rs/cw-modulator)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

High-performance International Morse Code (CW / Continuous Wave) synthesizer and baseband I/Q modulator with raised-cosine anti-click envelope in Rust for Software Defined Radio (SDR) and Amateur Radio.

[Leer en Español](README_es.md)

## Features
- **Standards:** Full ITU International Morse Code dictionary (letters, numbers, punctuation, prosigns).
- **Timing:** Paris Standard timing ($50 \text{ dits} = 1 \text{ word}$).
- **Spectral Purity:** Raised-cosine envelope shaping (2-8 ms rise/fall) to eliminate RF splatter and harsh "key clicks".
- **Outputs:** Audible sidetone audio WAV, analytic I/Q RF carrier pairs, and raw float32 streams.
- **CLI Tool:** `cw-cli` for generation from terminal.
- **WebAssembly Support:** Compatible with `wasm32-unknown-unknown`.

## CLI Usage

```bash
# Generate CW audio WAV at 20 WPM (700 Hz tone)
cw-cli -w 20 -f 700 -t "CQ CQ CQ DE EA1SDR K" -o cw_audio.wav

# Generate pure RF CW IQ samples for SDR transmission
cw-cli --iq -w 25 -t "SOS" -o cw_carrier.wav
```

## License
GPL-3.0-or-later. Part of the [Signals SDR](https://github.com/tcasaniv/signals-sdr) suite.
