# corvnox-input

Deterministic input encoding library for Corvnox Terminal. It converts host key,
mouse, paste, focus, and IME events into PTY bytes using legacy xterm/VT
encodings, `modifyOtherKeys`, the Kitty keyboard protocol, and mouse protocols
(X10/VT200/SGR/urxvt/pixel). The caller owns the `InputModes` snapshot and writes
the encoded bytes to the PTY master.

## Layout (RFMT)

- `src/keyboard/` — key types, legacy encoding, `modifyOtherKeys`, Kitty keyboard.
- `src/mouse/` — mouse events and mode/protocol encoding.
- `src/paste.rs`, `src/focus.rs`, `src/ime.rs` — paste, focus, IME commits.
- `src/encoder.rs`, `src/error.rs`, `src/modes.rs` — `InputEncoder`, `InputError`,
  `InputModes` plus the bounded Kitty keyboard stack.
- [docs/](docs/README.md) — bilingual (EN/ES) documentation.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## License

GPL-3.0-or-later. See `LICENSE` and `NOTICE`.
