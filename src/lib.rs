// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic terminal input encoding for Corvnox Terminal.
//!
//! No OS, I/O, clock, screen or third-party dependencies: the caller owns the
//! [`InputModes`] snapshot and writes encoded bytes to the PTY master.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod encoder;
mod error;
mod focus;
mod ime;
mod keyboard;
mod modes;
mod mouse;
mod paste;

pub use encoder::InputEncoder;
pub use error::InputError;
pub use keyboard::{KeyCode, KeyEvent, KeyEventKind, KeypadKey};
pub use modes::{
    InputModes, KITTY_ALL_KEYS_AS_ESCAPES, KITTY_ALTERNATE_KEYS, KITTY_ASSOCIATED_TEXT,
    KITTY_DISAMBIGUATE, KITTY_REPORT_EVENT_TYPES,
};
pub use mouse::{MouseButton, MouseEvent, MouseEventKind, MouseMode};
pub use paste::MAX_PASTE_BYTES;
