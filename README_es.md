# cw-modulator (Español)

[![Crates.io](https://img.shields.io/crates/v/cw-modulator.svg)](https://crates.io/crates/cw-modulator)
[![Documentation](https://docs.rs/cw-modulator/badge.svg)](https://docs.rs/cw-modulator)
[![Licencia: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

Generador de código Morse internacional (telegrafía CW / Continuous Wave) y modulador en cuadratura I/Q de alta pureza espectral con rampa coseno alzado anti-clicks en Rust para Radio Definida por Software (SDR) y Radioafición.

## Características
- **Diccionario:** Tabla completa ITU de caracteres Morse internacional y signos de procedimiento (prosigns).
- **Temporización:** Estándar de París ($50 \text{ dits} = 1 \text{ palabra}$).
- **Envolvente Anti-Clicks:** Conformación de pulso con flancos suaves coseno alzado que eliminan armónicos indeseados y chasquidos de conmutación en RF.
- **Salidas:** Audio audible (tono sidetone), portadora CW en banda base I/Q o frecuencia intermedia.
- **CLI:** Herramienta de línea de comandos `cw-cli`.
- **WebAssembly:** Compatible con `wasm32-unknown-unknown`.

## Licencia
GPL-3.0-or-later. Desarrollado como parte de [Signals SDR](https://github.com/tcasaniv/signals-sdr).
