# corvnox-input — specification

English | [Español](../es/01-specification.md)

## RFMT module map

`src/lib.rs` is entry only: `#![no_std]`, `extern crate alloc`, module wiring, explicit re-exports. Behavior lives in responsibility files/folders: `src/encoder.rs` (`InputEncoder`), `src/modes.rs` (`InputModes`, Kitty constants, stack), `src/error.rs` (`InputError`), `src/paste.rs` (paste and `MAX_PASTE_BYTES`), `src/focus.rs`, `src/ime.rs`. `src/keyboard/`: `mod.rs` protocol selection, `key.rs` (`KeyEvent`/`KeyCode`/`KeyEventKind`/`KeypadKey`), `legacy.rs`, `modify.rs`, `kitty.rs`, `num.rs` (decimal formatting). `src/mouse/`: `mod.rs` wiring, `event.rs` (`MouseEvent`/`MouseButton`/`MouseEventKind`/`MouseMode`), `encode.rs` (routing and bits).

## Public API

- `InputEncoder`: `new(InputModes)`, `modes()`, `modes_mut()`, `encode_key(&KeyEvent, &mut Vec<u8>)`, `encode_mouse(&MouseEvent, &mut Vec<u8>) -> bool`, `encode_paste(&str, &mut Vec<u8>) -> Result<(), InputError>`, `encode_paste_bytes(&[u8], &mut Vec<u8>) -> Result<(), InputError>`, `encode_focus(bool, &mut Vec<u8>) -> bool`, `encode_ime_commit(&str, &mut Vec<u8>)`; derives `Clone`, `Debug`, `Default`.
- `InputModes`: fields `application_cursor_keys`, `application_keypad`, `bracketed_paste`, `focus_events`, `mouse_mode`, `mouse_sgr`, `mouse_urxvt`, `mouse_utf8` (reserved), `mouse_pixel`; `new()`, `modify_other_keys()`, `set_modify_other_keys(level)` (clamped to 2), `kitty_enabled()`, `kitty_flags()`, `kitty_stack_len()`, `kitty_push(flags)`, `kitty_pop(count)`, `kitty_set(flags, mode)`, `kitty_reset()`. Defaults all off/zero.
- Kitty constants: `KITTY_DISAMBIGUATE=1`, `KITTY_REPORT_EVENT_TYPES=2`, `KITTY_ALTERNATE_KEYS=4`, `KITTY_ALL_KEYS_AS_ESCAPES=8`, `KITTY_ASSOCIATED_TEXT=16`.
- Keyboard: `KeyEvent { code, modifiers, kind, text, shifted, base }` with `new(code, modifiers)` and `char(ch, modifiers)` (both `Press`, no text); `KeyCode`: `Char`, editing/navigation keys, `F(1..=12)`, `Keypad(KeypadKey)`; `KeypadKey`: digits 0..=9, `Decimal`, `Divide`, `Multiply`, `Subtract`, `Add`, `Enter`, `Equals`.
- Mouse: `MouseEvent { kind, button, position, pixel, modifiers }` with `new(kind, button, position, modifiers)` (`pixel: None`); `MouseMode`: `Off`, `X10`, `Normal`, `ButtonEvent`, `AnyEvent`; `MouseButton`: `Left`, `Middle`, `Right`, `None`, `WheelUp/Down/Left/Right`; `MouseEventKind`: `Press`, `Release`, `Motion`.
- `InputError`: `TooLarge`, `Unsupported`; implements `Display` and `core::error::Error` (currently only `TooLarge` is returned).

## Encoding policy: keyboard

Selection order: Kitty only when `kitty_enabled()` and `kitty_flags() != 0`; then `modifyOtherKeys` when level > 0 and accepted (character with modifiers outside Caps/Num Lock); otherwise legacy. Kitty ignores `Release` unless flag 2 is set.

- Legacy: `Release` ignored. Alt is `ALT|META`; Ctrl is `CTRL`. Ctrl+char maps `a-z`/`A-Z` to 1..26, `@`/space to 0, `[ \ ] ^ _` to 0x1B..0x1F, `?` to 0x7F; unmapped Ctrl+char falls back to `text` or the UTF-8 char. Alt prefixes ESC (`Ctrl+Alt` emits ESC then control/fallback bytes). Without Ctrl/Alt, `text` is emitted if present, else the char (Shift does not alter it).
- Legacy keys: Escape=0x1B, Enter=`\r`, Tab=`\t` (Shift+Tab=`ESC[Z`), BackTab=`ESC[Z`, Backspace=0x7F. Arrows/Home/End: modified `ESC[1;mod A/B/C/D/H/F`; unmodified application cursor mode uses `ESC O` + final, else `ESC [` + final. Insert/Delete/PageUp/PageDown: `ESC[2/3/5/6~` (with `;mod` when modified).
- Legacy F-keys: F1-F4 `ESC O P/Q/R/S` or modified `ESC[1;mod P/Q/R/S`; F5-F12 codes 15,17,18,19,20,21,23,24 with optional `;mod` before `~`; other F ignored. Legacy modifier param = `1 + Shift(1) + (Alt|Meta)(2) + Ctrl(4) + (Super|Hyper)(8)`.
- Legacy keypad: application mode `ESC O` + `p..y` digits and `n o j m k M X`; normal mode emits raw digits and `. / * - + \r =`.
- `modifyOtherKeys`: only `KeyCode::Char`; emits `CSI 27;mod;code~` when a modifier outside Caps/Num Lock is set (levels 1 and 2 are not distinguished further). Modifier = `1 + Shift(1) + Alt(2) + Ctrl(4) + Super/Hyper/Meta(+8 each)`; `Release` is ignored and `Repeat` encodes like `Press`.
- Kitty: event type 1 press, 2 repeat (only with event-type reporting, else 1), 3 release. Release ignored unless flag 2. Character escapes when flag 8 is set, a non-text modifier (`Alt`/`Ctrl`/`Super`/`Hyper`/`Meta`) is present, or event-type reporting is on with non-press; else `text` or UTF-8 char is emitted directly. Functional/keypad keys always escape.
- Kitty format: `CSI key[:shifted:base];mods[:event][;text]u`. Alternate fields appear with flag 4 when `shifted`/`base` is `Some` (missing sides empty). `mods = 1 + Shift(1)+Alt(2)+Ctrl(4)+Super(8)+Hyper(16)+Meta(32)+Caps(64)+Num(128)` (saturating). Event suffix appears with flag 2. Text appears with flag 16 only when `event.text` is `Some`, colon-separated code points.
- Kitty codes: Escape 27, Enter 13, Tab/BackTab 9, Backspace 127, Insert 57348..PageDown 57351, Up..Right 57352..57355, Home/End 57356/57357, F1..F12 = 57363+n; keypad 57399+digit, then 57409..57415. Unknown `F(n)`/keypad digits > 9 ignored.
- Kitty stack: `kitty_push` stores previous flags, sets `flags` directly, enables protocol; capacity 16, oldest evicted first. `kitty_set` mode 1 replaces, 2 ORs, 3 clears bits, other modes ignored. `kitty_pop(count)` restores saved flags; popping past empty or leaving the stack empty disables the protocol with zero flags. `kitty_reset` clears stack/flags/enabled only.

## Encoding policy: mouse, paste, focus, IME

- Mouse returns `false` (no bytes) when `mouse_mode` is `Off`; X10/Normal ignore motion; ButtonEvent ignores motion with `MouseButton::None`; X10 ignores release.
- Mouse coordinates: pixel mode requires `event.pixel` (`x=px+1`, `y=py+1`), else `x=col+1`, `y=row+1` (usize->u32 saturating, minimum 1). Button bits: Left 0, Middle 1, Right 2, None 3, WheelUp 64, WheelDown 65, WheelLeft 66, WheelRight 67; motion +32, Shift +4, Alt|Meta +8, Ctrl +16.
- Mouse routing: urxvt only when `mouse_urxvt && !mouse_sgr && !mouse_pixel` (`CSI button;x;yM`, release button 3); then SGR when `mouse_sgr || mouse_pixel` (`CSI < code;x;y M` or `m` on release, pixel coordinates); else legacy X10/VT200 (`ESC[M` + 3 bytes) only when 1-based x/y <= 223 and byte conversions fit, else `false`. `mouse_utf8` is stored only; no UTF-8 legacy encoding exists.
- Paste: payloads larger than `MAX_PASTE_BYTES` (1,048,576 bytes) return `InputError::TooLarge` and append nothing; the exact cap is accepted. Bracketed paste wraps bytes in `ESC[200~` / `ESC[201~`; otherwise raw bytes. No CR/LF/ESC sanitization or transformation.
- Focus: `false` if `focus_events` is off; else emits `ESC[I` (focused) or `ESC[O` (unfocused) and returns `true`.
- IME: `encode_ime_commit` appends UTF-8 bytes unconditionally; no mode gate, no preedit, no surrounding-text handling.

## Non-goals and not implemented

No OS keymap/XKB translation, IME preedit/candidates, clipboard read/write, paste sanitization/confirmation, terminal state parser, Kitty keyboard query (`CSI ? u`) or reply emission, OS/PTY I/O, or UTF-8 legacy mouse encoding. `Unsupported` is defined but not returned today.
