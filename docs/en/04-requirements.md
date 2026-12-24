# corvnox-input — requirements

English | [Español](../es/04-requirements.md)

## Scope

A pure, deterministic encoder for host input events. It produces bytes only; PTY
I/O, keymap translation, terminal mode tracking/parsing, and policy confirmation
belong to the host/session. This milestone implements the encoder, mode snapshot,
bounded Kitty stack, and integration tests below.

## Functional requirements

Current (implemented and tested):

- FR-I1 `no_std + alloc`, `unsafe`-free crate; no OS/I/O/clock/screen deps; only
  git `corvnox-types` from `corvnox/libs`.
- FR-I2 `InputEncoder` owns `InputModes`; encoders append to a caller `Vec<u8>`
  and never perform I/O or mutate modes.
- FR-I3 Key encoding selects Kitty when enabled with nonzero flags, then
  `modifyOtherKeys` for accepted character events, then legacy xterm/VT.
- FR-I4 Legacy key table: characters with Alt/Ctrl control mapping and
  text-override, editing/navigation keys, application cursor mode, F1-F12,
  keypad normal/application modes; release ignored.
- FR-I5 `modifyOtherKeys` format `CSI 27;mod;code~` with level clamped to 2.
- FR-I6 Kitty format `CSI key[:shifted:base];mods[:event][;text]u`, flags
  1/2/4/8/16, press/repeat/release, alternate keys and associated text; stack
  push/pop/set/reset with capacity 16.
- FR-I7 Mouse routing for X10/VT200, SGR, urxvt, and pixel coordinates with
  mode-based motion/release filtering and modifier bits; returns `false` when not
  reported or legacy coordinates are out of range.
- FR-I8 Paste with 1 MiB cap and optional bracketed wrapping; focus in/out gated
  by `focus_events`; IME commit as UTF-8 bytes only.
- FR-I9 `InputError` (`TooLarge` on paste overflow; `Unsupported` defined for
  future use).

Target/not implemented: OS keymap/XKB adapter, IME preedit, Kitty query replies,
paste sanitization/CR-LF-ESC protection, UTF-8 legacy mouse encoding, and
terminal mode parsing from byte streams.

## Non-functional requirements

- Determinism: no clocks, randomness, environment, filesystem, network, or global
  state; output depends only on modes and the supplied event.
- Safety: `#![forbid(unsafe_code)]`; no `unwrap`/`expect`/panic in library code;
  checked or saturating arithmetic and `try_from`/`get` for bounds; typed errors.
- Dependencies: only `corvnox-types`; no third-party crates.
- Environment: toolchain `1.100.0`, edition 2024, MSRV `1.100`, `no_std + alloc`;
  CI runs fmt, clippy `-D warnings`, and tests.
- Documentation: public API documented in source; bilingual EN/ES docs kept in
  parity, each file <=100 lines with valid links.

## Security requirements

- Encoding is side-effect free: no clipboard, filesystem, process, PTY, screen, or
  network access, and no ambient authority.
- Button/coordinate conversions are bounded: legacy mouse returns `false` when
  1-based x/y exceed 223 or byte conversion fails; paste refuses payloads over
  `MAX_PASTE_BYTES` before appending anything; Kitty stack is capped at 16.
- Malformed/unsupported events are ignored safely (`false` or empty output);
  unknown `F(n)` and keypad digits > 9 are dropped; `Unsupported` is reserved.
- The host must enforce
  [security model](../../../docs/en/40-standards/02-security-model.md) paste
  protection before encoding when required; this crate does not sanitize paste.

## Resource bounds

| Bound | Value | Source |
|---|---|---|
| Paste payload | `MAX_PASTE_BYTES = 1_048_576` (1 MiB); larger -> `TooLarge` | `paste.rs` |
| Kitty flag stack | 16 entries; oldest evicted first; empty/past-empty pop disables | `modes.rs` |
| Kitty flags/modifiers | flags 1/2/4/8/16; mods `1 +` bits Shift1 Alt2 Ctrl4 Super8 Hyper16 Meta32 Caps64 Num128 | `modes.rs`, `keyboard/kitty.rs` |
| `modifyOtherKeys` level | clamped 0..=2 | `modes.rs` |
| Legacy mouse coordinates | encoded x/y > 223 returns `false` (zero-based col/row >= 223) | `mouse/encode.rs` |
| Mouse pixel coordinates | `u32` saturating + 1, minimum 1; missing pixel -> `false` | `mouse/encode.rs` |
| Coordinates from cells | `usize` -> `u32` saturating, + 1, minimum 1 | `mouse/encode.rs` |

## Testing coverage

- `cargo test --workspace`: 26 integration tests across ten files, 0 unit tests.
- Covered: legacy char/Ctrl/Alt/text, cursor/app modes, F-keys (incl. invalid),
  keypad normal/app all keys, release; `modifyOtherKeys` levels 0/1/2, clamping,
  format/modifiers, Caps/Num exclusion, release/repeat, fallback; Kitty stack/
  cap/set/reset, partial pop/eviction, default text, flags 1/2/4/8/16, alternate
  fields, associated text, event types, functional/keypad codes, lock/modifier
  bits, disabled/zero-flag fallback; SGR press/release/wheel/modifiers, mode
  filtering, legacy limit/urxvt/pixel precedence, reserved `mouse_utf8`; paste
  cap exact/+1, bracketed/raw, focus gating, IME commit.
- Deterministic fuzz smoke (`tests/fuzz.rs`) and cargo-fuzz target
  (`fuzz/fuzz_input.rs`) exist; benchmarks baseline is in `00-index`.
  `InputError::Unsupported`, differential checks and XKB remain pending.

## Future work

1. Add XKB/keymap integration at the host edge and decide paste protection
   ownership (sanitize/confirm before `encode_paste`).
2. Add fuzz/property tests for panics, bounds, and deterministic output; wire
   `cargo-deny`, `cargo-semver-checks`, and docs checks into CI.
3. Revisit `InputError::Unsupported` usage, Kitty query handling in the mode
   layer, and pixel/UTF-8 mouse encoding policy with fixtures.
