# corvnox-input — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

`corvnox-input` es un codificador de entrada determinista para Corvnox Terminal.
Convierte eventos de teclado, ratón, pegado, foco y confirmación de IME del host
en bytes para una PTY usando codificaciones legacy xterm/VT, `modifyOtherKeys`, el
protocolo de teclado Kitty y protocolos de ratón (X10/VT200/SGR/urxvt/pixel).

El crate es `no_std + alloc`, prohíbe `unsafe` (`#![forbid(unsafe_code)]`) y no
tiene dependencias de SO, E/S, reloj, portapapeles, pantalla ni parseo de estado
de terminal. El llamador posee la instantánea de modos, entrega los eventos y
escribe los bytes codificados en el máster de la PTY.

## Modelo de propiedad

- `InputModes` es una instantánea de los modos que afectan la codificación: flags
  de cursor y teclado numérico en modo aplicación, pegado con corchetes, eventos
  de foco, modo/flags de ratón, nivel de `modifyOtherKeys` y la pila acotada de
  flags del teclado Kitty.
- `InputEncoder` posee `InputModes`. `encode_key`, `encode_mouse`, `encode_paste`,
  `encode_paste_bytes`, `encode_focus` y `encode_ime_commit` agregan a un
  `Vec<u8>` del llamador sin E/S ni mutación de modos; usa `modes_mut()` para
  cambios de modo.
- Ratón y foco devuelven `bool` (`false` cuando no se reporta; sin bytes); el
  pegado devuelve `Result<(), InputError>` para el tope de tamaño.

## Estado

Primer hito: un crate raíz `corvnox-input` (v0.1.0, edición 2024, MSRV/toolchain
1.100.0), una dependencia `corvnox-types` de `corvnox/libs` y 26 pruebas de integración en
diez archivos (0 unitarias).

Implementado: tabla legacy/VT de teclas, fallback `modifyOtherKeys`, codificación
Kitty con flags 1/2/4/8/16 y pila acotada de 16 entradas, enrutamiento de ratón
X10/VT200/SGR/urxvt/pixel, pegado con corchetes y tope de 1 MiB, eventos de foco
y confirmaciones de IME. No implementado: mapas de teclado del SO/XKB, preedit de
IME, portapapeles o sanitización de pegado, parseo de estado de terminal y
respuestas a consultas del teclado Kitty.

## Mapa de documentación

1. [Especificación](01-specification.md) — mapa RFMT, API pública, políticas de
   codificación, no objetivos.
2. [Compilación](02-build.md) — toolchain, fuentes de dependencias, comandos, CI,
   pruebas, RFMT.
3. [Uso](03-usage.md) — ejemplos Rust con la API real.
4. [Requisitos](04-requirements.md) — requisitos, límites, cobertura, trabajo
   futuro.

## Benchmarks

Base con `cargo bench` (optimizado, corrida local): codificación de teclas
53,7M eventos/s; pegado 62 GiB/s (en memoria). El fuzz smoke determinista es
`tests/fuzz.rs`; el objetivo `cargo-fuzz` es `fuzz/fuzz_input.rs`.

## Licencia

- Código: `GPL-3.0-or-later`; ver [`../../LICENSE`](../../LICENSE) y
  [`../../NOTICE`](../../NOTICE).
- Los fragmentos de código de estos documentos heredan `GPL-3.0-or-later`.
- Estándar RFMT:
  [`../../../docs/es/40-standards/05-code-structure.md`](../../../docs/es/40-standards/05-code-structure.md).
