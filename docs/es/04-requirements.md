# corvnox-input — requisitos

[English](../en/04-requirements.md) | Español

## Alcance

Un codificador puro y determinista de eventos de entrada del host. Solo produce bytes; la E/S de PTY, la traducción de mapas de teclado, el seguimiento/parseo de modos y la confirmación de política pertenecen al host/sesión. Este hito implementa el codificador, la instantánea de modos, la pila Kitty acotada y las pruebas de integración.

## Requisitos funcionales

Actual (implementado y probado):

- FR-I1 `no_std + alloc`, sin `unsafe`; sin dependencias de SO, E/S, reloj ni pantalla; solo `corvnox-types` git de `corvnox/libs`.
- FR-I2 `InputEncoder` posee `InputModes`; los codificadores agregan a un `Vec<u8>` del llamador y nunca hacen E/S ni mutan modos.
- FR-I3 La codificación de teclado elige Kitty si está habilitado con flags distintos de cero, luego `modifyOtherKeys` para caracteres aceptados, luego legacy xterm/VT.
- FR-I4 Tabla legacy: caracteres con Alt/Ctrl y mapeo de control con reemplazo por `text`, edición/navegación, cursor aplicación, F1-F12, keypad normal/aplicación; release ignorado.
- FR-I5 Formato `modifyOtherKeys` `CSI 27;mod;code~` con nivel limitado a 2.
- FR-I6 Formato Kitty `CSI key[:shifted:base];mods[:event][;text]u`, flags 1/2/4/8/16, press/repeat/release, teclas alternas y texto asociado; pila push/pop/set/reset con capacidad 16.
- FR-I7 Ratón X10/VT200, SGR, urxvt y píxel con filtrado por modo de movimiento/release y bits de modificadores; `false` si no se reporta o si las coordenadas legacy están fuera de rango.
- FR-I8 Pegado con tope de 1 MiB y envoltura opcional con corchetes; foco entrada/salida condicionado a `focus_events`; IME solo como bytes UTF-8.
- FR-I9 `InputError` (`TooLarge` en desborde de pegado; `Unsupported` definido para uso futuro).

Objetivo/no implementado: adaptador de mapas de teclado del SO/XKB, preedit de IME, respuestas de consulta Kitty, sanitización/protección CR-LF-ESC de pegado, codificación legacy UTF-8 de ratón y parseo de modos desde flujos de bytes.

## Requisitos no funcionales

- Determinismo: sin relojes, aleatoriedad, entorno, sistema de archivos, red ni estado global; la salida depende solo de los modos y el evento entregado.
- Seguridad: `#![forbid(unsafe_code)]`; sin `unwrap`/`expect`/panic en la librería; aritmética comprobada o saturante y `try_from`/`get` para límites; errores tipados.
- Dependencias: solo `corvnox-types`; sin crates de terceros.
- Entorno: toolchain `1.100.0`, edición 2024, MSRV `1.100`, `no_std + alloc`; CI ejecuta fmt, clippy `-D warnings` y pruebas.
- Documentación: API pública documentada en el código; docs bilingües EN/ES en paridad, cada archivo <=100 líneas con enlaces válidos.

## Requisitos de seguridad

- La codificación no tiene efectos secundarios: sin portapapeles, archivos, procesos, PTY, pantalla ni red, y sin autoridad ambiental.
- Conversiones de botón/coordenadas acotadas: el ratón legacy devuelve `false` cuando x/y en base 1 superan 223 o falla la conversión a byte; el pegado rechaza cargas sobre `MAX_PASTE_BYTES` antes de agregar nada; la pila Kitty está limitada a 16.
- Eventos inválidos/no soportados se ignoran sin riesgo (`false` o salida vacía); `F(n)` desconocido y dígitos de keypad > 9 se descartan; `Unsupported` queda reservado.
- El host debe aplicar la [protección de pegado del modelo de seguridad](../../../docs/es/40-standards/02-security-model.md) antes de codificar cuando corresponda; aquí no se sanitiza el pegado.

## Límites de recursos

| Límite | Valor | Fuente |
|---|---|---|
| Carga de pegado | `MAX_PASTE_BYTES = 1_048_576` (1 MiB); mayor -> `TooLarge` | `paste.rs` |
| Pila de flags Kitty | 16 entradas; expulsa la más antigua; pop vacío/excesivo desactiva | `modes.rs` |
| Flags/modificadores Kitty | flags 1/2/4/8/16; mods `1 +` bits Shift1 Alt2 Ctrl4 Super8 Hyper16 Meta32 Caps64 Num128 | `modes.rs`, `keyboard/kitty.rs` |
| Nivel `modifyOtherKeys` | limitado 0..=2 | `modes.rs` |
| Coordenadas ratón legacy | x/y codificados > 223 devuelve `false` (col/row base cero >= 223) | `mouse/encode.rs` |
| Coordenadas píxel | `u32` saturante + 1, mínimo 1; píxel ausente -> `false` | `mouse/encode.rs` |
| Coordenadas desde celdas | `usize` -> `u32` saturante, + 1, mínimo 1 | `mouse/encode.rs` |

## Cobertura de pruebas

- `cargo test --workspace`: 26 pruebas de integración en diez archivos, 0 unitarias.
- Cubierto: carácter/Ctrl/Alt/text legacy, cursor/modos aplicación, F-keys (incluidas inválidas), keypad normal/aplicación completo, release; `modifyOtherKeys` niveles 0/1/2, recorte, formato/modificadores, exclusión Caps/Num, release/repeat, fallback; pila/tope/set/reset Kitty, pop parcial/expulsión, texto por defecto, flags 1/2/4/8/16, campos alternos, texto asociado, tipos de evento, códigos funcionales/keypad, bits bloqueo/modificador, fallback deshabilitado/flags cero; SGR press/release/rueda/modificadores, filtrado por modo, precedencia límite legacy/urxvt/píxel, `mouse_utf8` reservado; pegado tope exacto/+1, con/sin corchetes, foco e IME.
- Fuzz smoke determinista (`tests/fuzz.rs`) y objetivo cargo-fuzz (`fuzz/fuzz_input.rs`) existen; benchmarks base en `00-index`. Quedan `InputError::Unsupported`, comparación con terminales y XKB.

## Trabajo futuro

1. Integrar XKB/mapa de teclado en el borde del host y decidir la propiedad de la protección de pegado (sanitizar/confirmar antes de `encode_paste`).
2. Agregar fuzz/propiedades para pánicos, límites y salida determinista; cablear `cargo-deny`, `cargo-semver-checks` y chequeos de docs en CI.
3. Revisar `InputError::Unsupported`, manejo de consultas Kitty en la capa de modos y política de codificación píxel/UTF-8 con fixtures.
