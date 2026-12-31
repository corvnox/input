// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty keyboard flag constants and mode limits.

/// Kitty keyboard flag: disambiguate escape codes.
pub const KITTY_DISAMBIGUATE: u16 = 1;
/// Kitty keyboard flag: report press/repeat/release event types.
pub const KITTY_REPORT_EVENT_TYPES: u16 = 2;
/// Kitty keyboard flag: report alternate (shifted/base) keys.
pub const KITTY_ALTERNATE_KEYS: u16 = 4;
/// Kitty keyboard flag: report all keys as escape codes.
pub const KITTY_ALL_KEYS_AS_ESCAPES: u16 = 8;
/// Kitty keyboard flag: report associated text code points.
pub const KITTY_ASSOCIATED_TEXT: u16 = 16;

pub(super) const MAX_KITTY_STACK: usize = 16;
pub(super) const MAX_MODIFY_OTHER_KEYS: u8 = 2;
