// SPDX-License-Identifier: GPL-3.0-or-later

//! Key codes and key events supplied by the host frontend.

mod code;
mod event;
mod keypad_key;
mod kind;

pub use code::KeyCode;
pub use event::KeyEvent;
pub use keypad_key::KeypadKey;
pub use kind::KeyEventKind;
