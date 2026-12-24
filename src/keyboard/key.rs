// SPDX-License-Identifier: GPL-3.0-or-later

//! Key codes and key events supplied by the host frontend.

use alloc::string::String;

use corvnox_types::Modifiers;

/// Event phase for a key event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KeyEventKind {
    /// Key pressed.
    #[default]
    Press,
    /// Key auto-repeated.
    Repeat,
    /// Key released.
    Release,
}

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

/// Key event supplied by a windowing/console frontend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    /// Logical key.
    pub code: KeyCode,
    /// Modifier state.
    pub modifiers: Modifiers,
    /// Event phase.
    pub kind: KeyEventKind,
    /// Committed/associated text (e.g. IME or layout text).
    pub text: Option<String>,
    /// Shifted key for alternate-key reporting (Kitty `flag 4`).
    pub shifted: Option<KeyCode>,
    /// Base layout key for alternate-key reporting (Kitty `flag 4`).
    pub base: Option<KeyCode>,
}

impl KeyEvent {
    /// Creates a press event with the given key and modifiers.
    #[must_use]
    pub fn new(code: KeyCode, modifiers: Modifiers) -> Self {
        Self {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            text: None,
            shifted: None,
            base: None,
        }
    }

    /// Creates a press event for a character.
    #[must_use]
    pub fn char(ch: char, modifiers: Modifiers) -> Self {
        Self::new(KeyCode::Char(ch), modifiers)
    }
}
