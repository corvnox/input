# corvnox-input — build

English | [Español](../es/02-build.md)

## Toolchain and crate settings

- `rust-toolchain.toml` pins `channel = "1.100.0"`.
- `Cargo.toml`: package `corvnox-input`, version `0.1.0`, edition `2024`,
  `rust-version = "1.100"`, license `GPL-3.0-or-later`.
- `#![no_std]`, `#![forbid(unsafe_code)]`, `extern crate alloc`.
- Lints: `unsafe_code = "forbid"`, `clippy::all` at warn (CI adds `-D warnings`).
- `Cargo.lock` is committed and pins the git dependency; no third-party dependencies. `deny.toml` allows
  `GPL-3.0-or-later`, ignores private packages, denies multiple versions and
  yanked crates; it is policy configuration, not invoked by CI.

## Dependencies (git)

| Dependency | Source | Role |
|---|---|---|
| `corvnox-types` | `corvnox/libs` | `Modifiers`, `CellPos` |

Direction: `corvnox-input` -> `corvnox-types`. It resolves from the separate
`corvnox/libs` repository; this repository is a single root package, not a workspace.

## Commands

From `input/`:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

`--all`/`--workspace` match Corvnox standard command lines and operate on the
single package. For a quick local check omit `-- --check` from `cargo fmt`, or run
`cargo test --workspace <test_name>`.

## CI

`.github/workflows/ci.yml` runs on pushes to `main` and pull requests:
`ubuntu-latest`, `actions/checkout` (v4.3.1) and `dtolnay/rust-toolchain` pinned
by SHA, toolchain `1.100.0` with `rustfmt` and `clippy`, then the three commands
above. Read-only `contents` permission. No fuzz, deny, semver, or bench job yet.

## Test layout

Integration tests in `tests/` (0 unit tests in `src/`, 11 tests in four files):

- `tests/keyboard_legacy.rs` (3) — characters/control/Alt/Ctrl,
  editing/cursor/F-keys, keypad modes, release ignored.
- `tests/keyboard_kitty.rs` (3) — push/pop/set/reset stack and 16 cap, default
  text vs escape, all-keys/event-types/alternate/text flags.
- `tests/mouse.rs` (3) — SGR press/release/wheel/modifiers, mode routing and
  legacy limits, urxvt and pixel protocols.
- `tests/paste_focus_ime.rs` (2) — bracketed/raw paste and 1 MiB cap boundary,
  focus gating, IME commit.

## License headers

Every source file starts with `// SPDX-License-Identifier: GPL-3.0-or-later`.
Root `LICENSE` (GPLv3) and `NOTICE` cover code; code snippets in docs inherit
`GPL-3.0-or-later`.

## Adding a module or test (RFMT)

See [`../../../docs/en/40-standards/05-code-structure.md`](../../../docs/en/40-standards/05-code-structure.md).

- Put behavior in a responsibility file/folder; `mod.rs`/`lib.rs` only wire
  modules and explicit re-exports (no `pub use *`).
- Keep files cohesive (review target ~100-200 lines); split into
  `<responsibility>/<subresponsibility>/...`; never add `utils.rs`, `helpers.rs`,
  `common.rs`, or `misc.rs`.
- Keep `pub` minimal and document public items; dependencies point to lower/peer
  concepts only; no `unsafe`.
- Add behavior tests under `tests/` with descriptive names; small private unit
  tests may stay in-file behind `#[cfg(test)] mod tests`. Cover boundary values
  (paste cap, Kitty stack cap, legacy mouse limit) and ignored/invalid inputs.
- Update both `docs/en` and `docs/es` in the same change; keep each file <=100
  lines and links valid.
