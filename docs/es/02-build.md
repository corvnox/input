# corvnox-input — compilación

[English](../en/02-build.md) | Español

## Toolchain y ajustes del crate

- `rust-toolchain.toml` fija `channel = "1.100.0"`.
- `Cargo.toml`: paquete `corvnox-input`, versión `0.1.0`, edición `2024`,
  `rust-version = "1.100"`, licencia `GPL-3.0-or-later`.
- `#![no_std]`, `#![forbid(unsafe_code)]`, `extern crate alloc`.
- Lints: `unsafe_code = "forbid"`, `clippy::all` en warn (CI añade `-D warnings`).
- `Cargo.lock` está versionado y fija la dependencia git; sin dependencias de terceros. `deny.toml` permite
  `GPL-3.0-or-later`, ignora paquetes privados, deniega versiones múltiples y
  crates yanked; es configuración de política, no la ejecuta el CI.

## Dependencias (git)

| Dependencia | Fuente | Rol |
|---|---|---|
| `corvnox-types` | `corvnox/libs` | `Modifiers`, `CellPos` |

Dirección: `corvnox-input` -> `corvnox-types`. Se resuelve desde el repositorio
separado `corvnox/libs`; este repositorio es un único paquete raíz, no un
workspace Cargo con miembros.

## Comandos

Desde `input/`:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

`--all`/`--workspace` coinciden con los comandos estándar de Corvnox y operan
sobre el único paquete. Para una comprobación local rápida omití `-- --check` de
`cargo fmt`, o ejecutá `cargo test --workspace <test_name>`.

## CI

`.github/workflows/ci.yml` se ejecuta en pushes a `main` y pull requests:
`ubuntu-latest`, `actions/checkout` (v4.3.1) y `dtolnay/rust-toolchain` fijados
por SHA, toolchain `1.100.0` con `rustfmt` y `clippy`, luego los tres comandos de
arriba. Permiso `contents` de solo lectura. Aún no hay jobs de fuzz, deny, semver
ni bench.

## Estructura de pruebas

Pruebas de integración en `tests/` (0 unitarias en `src/`, 25 pruebas en nueve
archivos):

- `tests/keyboard_legacy.rs` (3) — caracteres/control/Alt/Ctrl legacy,
  edición/cursor/F-keys, modos de keypad, release ignorado.
- `tests/keyboard_legacy_edges.rs` (2) — bordes de Tab/edición/F-keys, tablas
  completas de keypad, F/dígitos keypad inválidos.
- `tests/keyboard_modify.rs` (3) — `modifyOtherKeys` niveles/recorte, formato
  y modificadores, exclusión Caps/Num, release/repeat, fallback legacy.
- `tests/keyboard_kitty.rs` (4) — pila push/pop/set/reset, tope 16 y expulsión,
  texto por defecto vs escape, flags 1/2/4/8/16.
- `tests/keyboard_kitty_edges.rs` (4) — campos alternos/lados faltantes, texto
  asociado, tipos de evento, bits modificador/bloqueo.
- `tests/keyboard_kitty_codes.rs` (2) — códigos funcionales/keypad, códigos
  desconocidos ignorados, fallback deshabilitado o flags cero.
- `tests/mouse.rs` (3) — SGR press/release/rueda/modificadores, enrutamiento de
  modos y límites legacy, urxvt y píxel.
- `tests/mouse_precedence.rs` (2) — precedencia de protocolos, `mouse_utf8`
  reservado, bits botón/modificador, frontera de coordenadas legacy.
- `tests/paste_focus_ime.rs` (2) — pegado con/sin corchetes y frontera de 1 MiB,
  compuerta de foco y confirmación de IME.

## Cabeceras de licencia

Cada archivo fuente empieza con `// SPDX-License-Identifier: GPL-3.0-or-later`.
`LICENSE` (GPLv3) y `NOTICE` de la raíz cubren el código; los fragmentos de código
en los documentos heredan `GPL-3.0-or-later`.

## Agregar un módulo o prueba (RFMT)

Ver [`../../../docs/es/40-standards/05-code-structure.md`](../../../docs/es/40-standards/05-code-structure.md).

- Pon comportamiento en un archivo o carpeta por responsabilidad; `mod.rs`/`lib.rs`
  solo cablean módulos y reexportan explícitamente (sin `pub use *`).
- Mantén archivos cohesivos (objetivo ~100-200 líneas); divide en
  `<responsibility>/<subresponsibility>/...`; nunca agregues `utils.rs`,
  `helpers.rs`, `common.rs` ni `misc.rs`.
- Mantén `pub` mínimo y documenta los elementos públicos; las dependencias apuntan
  solo a conceptos inferiores/pares; sin `unsafe`.
- Agrega pruebas de comportamiento en `tests/` con nombres descriptivos; pruebas
  unitarias privadas pueden quedar tras `#[cfg(test)] mod tests`. Cubre valores
  límite (tope de pegado, tope de pila Kitty, límite de ratón legacy) y entradas
  ignoradas/inválidas.
- Actualiza `docs/en` y `docs/es` en el mismo cambio; mantén cada archivo <=100
  líneas y los enlaces válidos.
