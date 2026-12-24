# corvnox-input — especificación

[English](../en/01-specification.md) | Español

## Mapa de módulos RFMT

`src/lib.rs` es solo entrada: `#![no_std]`, `extern crate alloc`, cableado de módulos, reexportaciones explícitas. El comportamiento vive en archivos/carpetas por responsabilidad: `src/encoder.rs` (`InputEncoder`), `src/modes.rs` (`InputModes`, constantes y pila Kitty), `src/error.rs` (`InputError`), `src/paste.rs` (pegado y `MAX_PASTE_BYTES`), `src/focus.rs`, `src/ime.rs`. `src/keyboard/`: `mod.rs` selección de protocolo, `key.rs` (`KeyEvent`/`KeyCode`/`KeyEventKind`/`KeypadKey`), `legacy.rs`, `modify.rs`, `kitty.rs`, `num.rs` (formato decimal). `src/mouse/`: `mod.rs` cableado, `event.rs` (`MouseEvent`/`MouseButton`/`MouseEventKind`/`MouseMode`), `encode.rs` (enrutamiento y bits).

## API pública

- `InputEncoder`: `new(InputModes)`, `modes()`, `modes_mut()`, `encode_key(&KeyEvent, &mut Vec<u8>)`, `encode_mouse(&MouseEvent, &mut Vec<u8>) -> bool`, `encode_paste(&str, &mut Vec<u8>) -> Result<(), InputError>`, `encode_paste_bytes(&[u8], &mut Vec<u8>) -> Result<(), InputError>`, `encode_focus(bool, &mut Vec<u8>) -> bool`, `encode_ime_commit(&str, &mut Vec<u8>)`; deriva `Clone`, `Debug`, `Default`.
- `InputModes`: campos `application_cursor_keys`, `application_keypad`, `bracketed_paste`, `focus_events`, `mouse_mode`, `mouse_sgr`, `mouse_urxvt`, `mouse_utf8` (reservado), `mouse_pixel`; `new()`, `modify_other_keys()`, `set_modify_other_keys(level)` (limitado a 2), `kitty_enabled()`, `kitty_flags()`, `kitty_stack_len()`, `kitty_push(flags)`, `kitty_pop(count)`, `kitty_set(flags, mode)`, `kitty_reset()`. Defaults todos apagados/cero.
- Constantes Kitty: `KITTY_DISAMBIGUATE=1`, `KITTY_REPORT_EVENT_TYPES=2`, `KITTY_ALTERNATE_KEYS=4`, `KITTY_ALL_KEYS_AS_ESCAPES=8`, `KITTY_ASSOCIATED_TEXT=16`.
- Teclado: `KeyEvent { code, modifiers, kind, text, shifted, base }` con `new(code, modifiers)` y `char(ch, modifiers)` (ambos `Press`, sin texto); `KeyCode`: `Char`, teclas de edición/navegación, `F(1..=12)`, `Keypad(KeypadKey)`; `KeypadKey`: dígitos 0..=9, `Decimal`, `Divide`, `Multiply`, `Subtract`, `Add`, `Enter`, `Equals`.
- Ratón: `MouseEvent { kind, button, position, pixel, modifiers }` con `new(kind, button, position, modifiers)` (`pixel: None`); `MouseMode`: `Off`, `X10`, `Normal`, `ButtonEvent`, `AnyEvent`; `MouseButton`: `Left`, `Middle`, `Right`, `None`, `WheelUp/Down/Left/Right`; `MouseEventKind`: `Press`, `Release`, `Motion`.
- `InputError`: `TooLarge`, `Unsupported`; implementa `Display` y `core::error::Error` (hoy solo se devuelve `TooLarge`).

## Política de codificación: teclado

Orden de selección: Kitty solo si `kitty_enabled()` y `kitty_flags() != 0`; luego `modifyOtherKeys` si nivel > 0 y lo acepta (carácter con modificadores fuera de Caps/Num Lock); si no, legacy. Kitty ignora `Release` salvo que el flag 2 esté activo.

- Legacy: se ignora `Release`. Alt es `ALT|META`; Ctrl es `CTRL`. Ctrl+carácter mapea `a-z`/`A-Z` a 1..26, `@`/espacio a 0, `[ \ ] ^ _` a 0x1B..0x1F, `?` a 0x7F; Ctrl+carácter no mapeado cae a `text` o al carácter UTF-8. Alt antepone ESC (`Ctrl+Alt` emite ESC y luego control/fallback). Sin Ctrl/Alt, se emite `text` si existe, si no el carácter (Shift no lo altera).
- Teclas legacy: Escape=0x1B, Enter=`\r`, Tab=`\t` (Shift+Tab=`ESC[Z`), BackTab=`ESC[Z`, Backspace=0x7F. Flechas/Home/End: modificadas `ESC[1;mod A/B/C/D/H/F`; sin modificar, cursor aplicación usa `ESC O` + final, si no `ESC [` + final. Insert/Delete/PageUp/PageDown: `ESC[2/3/5/6~` (con `;mod` si hay modificadores).
- F-keys legacy: F1-F4 `ESC O P/Q/R/S` o modificadas `ESC[1;mod P/Q/R/S`; F5-F12 códigos 15,17,18,19,20,21,23,24 con `;mod` opcional antes de `~`; otras F ignoradas. Parámetro modificador legacy = `1 + Shift(1) + (Alt|Meta)(2) + Ctrl(4) + (Super|Hyper)(8)`.
- Teclado numérico legacy: modo aplicación `ESC O` + dígitos `p..y` y `n o j m k M X`; modo normal emite dígitos crudos y `. / * - + \r =`.
- `modifyOtherKeys`: solo `KeyCode::Char`; emite `CSI 27;mod;code~` cuando hay un modificador fuera de Caps/Num Lock (los niveles 1 y 2 no se distinguen más). Modificador = `1 + Shift(1) + Alt(2) + Ctrl(4) + Super/Hyper/Meta(+8 cada uno)`; `Release` se ignora y `Repeat` codifica como `Press`.
- Kitty: tipo de evento 1 press, 2 repeat (solo con reporte de tipos, si no 1), 3 release. `Release` se ignora salvo flag 2. Un carácter escapa si el flag 8 está activo, hay un modificador no textual (`Alt`/`Ctrl`/`Super`/`Hyper`/`Meta`), o el reporte de tipos está activo con evento no press; si no, se emite `text` o el carácter UTF-8 directo. Teclas funcionales/numéricas siempre escapan.
- Formato Kitty: `CSI key[:shifted:base];mods[:event][;text]u`. Los campos alternos aparecen con flag 4 cuando `shifted`/`base` es `Some` (lados faltantes vacíos). `mods = 1 + Shift(1)+Alt(2)+Ctrl(4)+Super(8)+Hyper(16)+Meta(32)+Caps(64)+Num(128)` (saturante). El sufijo de evento aparece con flag 2. El texto aparece con flag 16 solo si `event.text` es `Some`, puntos de código separados por dos puntos.
- Códigos Kitty: Escape 27, Enter 13, Tab/BackTab 9, Backspace 127, Insert 57348..PageDown 57351, Up..Right 57352..57355, Home/End 57356/57357, F1..F12 = 57363+n; keypad 57399+dígito, luego 57409..57415. `F(n)` desconocido/dígitos keypad > 9 se ignoran.
- Pila Kitty: `kitty_push` guarda los flags previos, asigna `flags` directamente, activa el protocolo; capacidad 16, se expulsa el más antiguo primero. `kitty_set` modo 1 reemplaza, 2 hace OR, 3 limpia bits, otros modos ignorados. `kitty_pop(count)` restaura flags guardados; sacar de más o dejar la pila vacía desactiva el protocolo con flags cero. `kitty_reset` limpia solo pila/flags/habilitado.

## Política de codificación: ratón, pegado, foco, IME

- El ratón devuelve `false` (sin bytes) si `mouse_mode` es `Off`; X10/Normal ignoran movimiento; ButtonEvent ignora movimiento con `MouseButton::None`; X10 ignora release.
- Coordenadas de ratón: modo píxel requiere `event.pixel` (`x=px+1`, `y=py+1`), si no `x=col+1`, `y=row+1` (usize->u32 saturante, mínimo 1). Bits de botón: Left 0, Middle 1, Right 2, None 3, WheelUp 64, WheelDown 65, WheelLeft 66, WheelRight 67; movimiento +32, Shift +4, Alt|Meta +8, Ctrl +16.
- Enrutamiento de ratón: urxvt solo si `mouse_urxvt && !mouse_sgr && !mouse_pixel` (`CSI button;x;yM`, botón 3 en release); luego SGR si `mouse_sgr || mouse_pixel` (`CSI < code;x;y M` o `m` en release, coordenadas píxel); si no, legacy X10/VT200 (`ESC[M` + 3 bytes) solo cuando x/y (base 1) <= 223 y las conversiones a byte caben, si no `false`. `mouse_utf8` solo se guarda; no existe codificación legacy UTF-8.
- Pegado: cargas mayores que `MAX_PASTE_BYTES` (1,048,576 bytes) devuelven `InputError::TooLarge` y no agregan nada; el tope exacto se acepta. El pegado con corchetes envuelve en `ESC[200~` / `ESC[201~`; si no, bytes crudos. Sin sanitización ni transformación CR/LF/ESC.
- Foco: `false` si `focus_events` está apagado; si no, emite `ESC[I` (enfocado) o `ESC[O` (desenfocado) y devuelve `true`.
- IME: `encode_ime_commit` agrega bytes UTF-8 sin condición; sin compuerta de modo, sin preedit, sin manejo de texto circundante.

## No objetivos y no implementado

Sin traducción de mapas de teclado del SO/XKB, preedit/candidatos de IME, lectura/escritura de portapapeles, sanitización/confirmación de pegado, parser de estado de terminal, consulta de teclado Kitty (`CSI ? u`) ni emisión de respuestas, E/S de SO/PTY, ni codificación legacy UTF-8 de ratón. `Unsupported` está definido pero no se devuelve hoy.
