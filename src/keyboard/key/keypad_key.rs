// SPDX-License-Identifier: GPL-3.0-or-later

//! Physical/functional keypad keys.

/// Physical/functional keypad keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeypadKey {
    /// Keypad digit 0..=9.
    Digit(u8),
    /// Keypad decimal separator.
    Decimal,
    /// Keypad divide.
    Divide,
    /// Keypad multiply.
    Multiply,
    /// Keypad subtract.
    Subtract,
    /// Keypad add.
    Add,
    /// Keypad enter.
    Enter,
    /// Keypad equals.
    Equals,
}
