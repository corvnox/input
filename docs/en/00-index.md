# corvnox-input — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

`corvnox-input` is a deterministic input encoder for Corvnox Terminal. It
converts host key, mouse, paste, focus, and IME-commit events into PTY bytes
using legacy xterm/VT encodings, `modifyOtherKeys`, the Kitty keyboard protocol,
and mouse protocols (X10/VT200/SGR/urxvt/pixel).

The crate is `no_std + alloc`, forbids `unsafe` (`#![forbid(unsafe_code)]`), and
has no OS, I/O, clock, clipboard, screen, or terminal-state parsing dependency.
The caller owns the mode snapshot, supplies events, and writes encoded bytes to
the PTY master.

## Ownership model

- `InputModes` is a snapshot of encoding-relevant modes: application cursor and
  keypad flags, bracketed paste, focus events, mouse mode/protocol flags,
  `modifyOtherKeys` level, and the bounded Kitty keyboard flag stack.
- `InputEncoder` owns `InputModes`. `encode_key`, `encode_mouse`, `encode_paste`,
  `encode_paste_bytes`, `encode_focus`, and `encode_ime_commit` append to a
  caller `Vec<u8>` without I/O or mode mutation; use `modes_mut()` for mode
  changes.
- Mouse and focus encoders return `bool` (`false` when not reported; no bytes
  appended); paste returns `Result<(), InputError>` for the size cap.

## Status

First milestone: a single root crate `corvnox-input` (v0.1.0, edition 2024,
MSRV/toolchain 1.100.0), one `corvnox-types` dependency from `corvnox/libs`, and 26
integration tests in ten files (0 unit tests).

Implemented: legacy/VT key table, `modifyOtherKeys` fallback, Kitty keyboard
encoding with flags 1/2/4/8/16 and bounded 16-entry stack, mouse routing for
X10/VT200/SGR/urxvt/pixel, bracketed paste with 1 MiB cap, focus events, and IME
commits. Not implemented: OS keymaps/XKB, IME preedit, clipboard or paste
sanitization, terminal state parsing, and Kitty keyboard query replies.

## Documentation map

1. [Specification](01-specification.md) — RFMT module map, public API, encoding
   policies, non-goals.
2. [Build](02-build.md) — toolchain, dependency sources, commands, CI, tests, RFMT.
3. [Usage](03-usage.md) — Rust examples using the real API.
4. [Requirements](04-requirements.md) — requirements, bounds, coverage, future
   work.

## Benchmarks

`cargo bench` baseline (optimized, local run): key encoding 53.7M events/s;
paste encoding 62 GiB/s (in-memory). The deterministic fuzz smoke test is
`tests/fuzz.rs`; the `cargo-fuzz` target is `fuzz/fuzz_input.rs`.

## License

- Code: `GPL-3.0-or-later`; see [`../../LICENSE`](../../LICENSE) and
  [`../../NOTICE`](../../NOTICE).
- Code snippets in these docs inherit `GPL-3.0-or-later`.
- RFMT standard:
  [`../../../docs/en/40-standards/05-code-structure.md`](../../../docs/en/40-standards/05-code-structure.md).
