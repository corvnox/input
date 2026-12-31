// SPDX-License-Identifier: GPL-3.0-or-later

//! Key event payload.

use alloc::string::String;

use corvnox_types::Modifiers;

use super::code::KeyCode;
use super::kind::KeyEventKind;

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
