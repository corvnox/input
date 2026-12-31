// SPDX-License-Identifier: GPL-3.0-or-later

//! Input mode snapshot fields and defaults.

use alloc::collections::VecDeque;

use crate::mouse::MouseMode;

use super::flags::MAX_MODIFY_OTHER_KEYS;

/// Modes relevant to deterministic input encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputModes {
    /// Application cursor key mode (`DECCKM ?1`).
    pub application_cursor_keys: bool,
    /// Application keypad mode (`DECKPAM`).
    pub application_keypad: bool,
    /// Bracketed paste mode (`?2004`).
    pub bracketed_paste: bool,
    /// Focus in/out events (`?1004`).
    pub focus_events: bool,
    /// Mouse tracking mode.
    pub mouse_mode: MouseMode,
    /// SGR mouse coordinates (`?1006`).
    pub mouse_sgr: bool,
    /// urxvt mouse coordinates (`?1015`).
    pub mouse_urxvt: bool,
    /// UTF-8 mouse coordinates (`?1005`) — reserved; legacy encoding still emits bytes.
    pub mouse_utf8: bool,
    /// Pixel mouse coordinates (`?1016`).
    pub mouse_pixel: bool,
    modify_other_keys: u8,
    pub(super) kitty_enabled: bool,
    pub(super) kitty_flags: u16,
    pub(super) kitty_stack: VecDeque<u16>,
}

impl Default for InputModes {
    fn default() -> Self {
        Self {
            application_cursor_keys: false,
            application_keypad: false,
            bracketed_paste: false,
            focus_events: false,
            mouse_mode: MouseMode::Off,
            mouse_sgr: false,
            mouse_urxvt: false,
            mouse_utf8: false,
            mouse_pixel: false,
            modify_other_keys: 0,
            kitty_enabled: false,
            kitty_flags: 0,
            kitty_stack: VecDeque::new(),
        }
    }
}

impl InputModes {
    /// Creates fresh default modes.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the configured `modifyOtherKeys` level (0..=2).
    #[must_use]
    pub fn modify_other_keys(&self) -> u8 {
        self.modify_other_keys
    }

    /// Sets the `modifyOtherKeys` level (values above 2 are clamped to 2).
    pub fn set_modify_other_keys(&mut self, level: u8) {
        self.modify_other_keys = level.min(MAX_MODIFY_OTHER_KEYS);
    }
}
