// SPDX-License-Identifier: GPL-3.0-or-later

//! Input mode snapshot and bounded Kitty keyboard stack.

mod flags;
mod input;
mod kitty;

pub use flags::{
    KITTY_ALL_KEYS_AS_ESCAPES, KITTY_ALTERNATE_KEYS, KITTY_ASSOCIATED_TEXT, KITTY_DISAMBIGUATE,
    KITTY_REPORT_EVENT_TYPES,
};
pub use input::InputModes;
