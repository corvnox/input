// SPDX-License-Identifier: GPL-3.0-or-later

//! Key event encoding: Kitty keyboard protocol, modifyOtherKeys and legacy.

mod dispatch;
pub(crate) mod key;
mod keypad;
mod kitty;
mod legacy;
mod modifiers;
mod modify;
pub(crate) mod num;

pub(crate) use dispatch::encode;
pub use key::{KeyCode, KeyEvent, KeyEventKind, KeypadKey};
pub(crate) use modifiers::{has_alt, has_ctrl, legacy_modifier_param};
pub(crate) use num::push_u32;
