// SPDX-License-Identifier: GPL-3.0-or-later

//! Logical key identity.

use super::keypad_key::KeypadKey;

/// Logical key identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyCode {
    /// A Unicode character key.
    Char(char),
    /// Escape key.
    Escape,
    /// Enter/Return key.
    Enter,
    /// Tab key.
    Tab,
    /// Backspace key.
    Backspace,
    /// Shift+Tab / BackTab.
    BackTab,
    /// Insert key.
    Insert,
    /// Delete key.
    Delete,
    /// Home key.
    Home,
    /// End key.
    End,
    /// Page Up key.
    PageUp,
    /// Page Down key.
    PageDown,
    /// Arrow Up.
    Up,
    /// Arrow Down.
    Down,
    /// Arrow Left.
    Left,
    /// Arrow Right.
    Right,
    /// Function key F1..=F12 (other values are ignored safely).
    F(u8),
    /// Keypad key.
    Keypad(KeypadKey),
}
