# corvnox-input — uso

[English](../en/03-usage.md) | Español

El paquete es `corvnox-input`; su única dependencia es `corvnox-types` desde `https://github.com/corvnox/libs`. Agregá ambos al `Cargo.toml` del consumidor (`git = "https://github.com/corvnox/input"` y `git = "https://github.com/corvnox/libs", package = "corvnox-types"`).

## Teclas legacy y modo cursor aplicación

```rust
use corvnox_input::{InputEncoder, InputModes, KeyCode, KeyEvent};
use corvnox_types::Modifiers;
fn main() {
    let enc = InputEncoder::new(InputModes::new());
    let mut out = Vec::new();
    enc.encode_key(&KeyEvent::char('a', Modifiers::CTRL), &mut out);
    assert_eq!(out, &[1]);
    out.clear(); enc.encode_key(&KeyEvent::new(KeyCode::Up, Modifiers::empty()), &mut out);
    assert_eq!(out, b"\x1b[A");
    let mut modes = InputModes::new();
    modes.application_cursor_keys = true;
    let enc = InputEncoder::new(modes);
    out.clear(); enc.encode_key(&KeyEvent::new(KeyCode::Up, Modifiers::empty()), &mut out);
    assert_eq!(out, b"\x1bOA");
}
```

## Teclado Kitty: push flags, codificar, pop

```rust
use corvnox_input::{InputEncoder, InputModes, KeyEvent, KITTY_ALL_KEYS_AS_ESCAPES, KITTY_DISAMBIGUATE, KITTY_REPORT_EVENT_TYPES};
use corvnox_types::Modifiers;
fn main() {
    let mut enc = InputEncoder::new(InputModes::new());
    enc.modes_mut().kitty_push(KITTY_DISAMBIGUATE);
    let mut out = Vec::new();
    enc.encode_key(&KeyEvent::char('a', Modifiers::CTRL), &mut out);
    assert_eq!(out, b"\x1b[97;5u");
    enc.modes_mut().kitty_push(KITTY_ALL_KEYS_AS_ESCAPES | KITTY_REPORT_EVENT_TYPES);
    out.clear(); enc.encode_key(&KeyEvent::char('a', Modifiers::empty()), &mut out);
    assert_eq!(out, b"\x1b[97;1:1u");
    enc.modes_mut().kitty_pop(1); assert_eq!(enc.modes().kitty_flags(), KITTY_DISAMBIGUATE);
    enc.modes_mut().kitty_pop(1); assert!(!enc.modes().kitty_enabled());
}
```

## Ratón SGR

```rust
use corvnox_input::{InputEncoder, InputModes, MouseButton, MouseEvent, MouseEventKind, MouseMode};
use corvnox_types::{CellPos, Modifiers};
fn main() {
    let mut modes = InputModes::new();
    modes.mouse_mode = MouseMode::Normal;
    modes.mouse_sgr = true;
    let enc = InputEncoder::new(modes);
    let mut out = Vec::new();
    let press = MouseEvent::new(
        MouseEventKind::Press, MouseButton::Left, CellPos::new(0, 0), Modifiers::empty());
    assert!(enc.encode_mouse(&press, &mut out)); assert_eq!(out, b"\x1b[<0;1;1M");
    let release = MouseEvent::new(
        MouseEventKind::Release, MouseButton::Left, CellPos::new(0, 0), Modifiers::empty());
    out.clear(); assert!(enc.encode_mouse(&release, &mut out));
    assert_eq!(out, b"\x1b[<0;1;1m");
}
```

## Pegado, foco y confirmación de IME

```rust
use corvnox_input::{InputEncoder, InputError, InputModes, MAX_PASTE_BYTES};
fn main() {
    let mut modes = InputModes::new();
    modes.bracketed_paste = true;
    modes.focus_events = true;
    let enc = InputEncoder::new(modes);
    let mut out = Vec::new();
    assert_eq!(enc.encode_paste("hi\n", &mut out), Ok(()));
    assert_eq!(out, b"\x1b[200~hi\n\x1b[201~");
    out.clear(); let big = vec![b'a'; MAX_PASTE_BYTES + 1];
    assert_eq!(enc.encode_paste_bytes(&big, &mut out), Err(InputError::TooLarge));
    assert!(out.is_empty());
    assert!(enc.encode_focus(true, &mut out));
    assert_eq!(out, b"\x1b[I");
    out.clear();
    assert!(enc.encode_focus(false, &mut out));
    assert_eq!(out, b"\x1b[O");
    out.clear();
    enc.encode_ime_commit("日本", &mut out);
    assert_eq!(out, "日本".as_bytes());
}
```

## Notas de comportamiento

- `KeyEvent::new`/`char` crean eventos press sin `text`, `shifted` ni `base`. Los modos se leen con `modes()` y se cambian con `modes_mut()`.
- `encode_mouse`/`encode_focus` devuelven `false` y no agregan nada si no se reporta. El pegado sobredimensionado devuelve `TooLarge` sin tocar `out`; los bytes de pegado no se sanitizan; `mouse_utf8` es reservado y el modo píxel requiere `pixel`.
