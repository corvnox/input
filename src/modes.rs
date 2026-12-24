// SPDX-License-Identifier: GPL-3.0-or-later

//! Input mode snapshot and bounded Kitty keyboard stack.

use alloc::collections::VecDeque;

use crate::mouse::MouseMode;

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

const MAX_KITTY_STACK: usize = 16;
const MAX_MODIFY_OTHER_KEYS: u8 = 2;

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
    kitty_enabled: bool,
    kitty_flags: u16,
    kitty_stack: VecDeque<u16>,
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

    /// Returns whether the Kitty keyboard protocol has been activated.
    #[must_use]
    pub fn kitty_enabled(&self) -> bool {
        self.kitty_enabled
    }

    /// Returns the current Kitty keyboard flags.
    #[must_use]
    pub fn kitty_flags(&self) -> u16 {
        self.kitty_flags
    }

    /// Returns the number of saved Kitty flag states.
    #[must_use]
    pub fn kitty_stack_len(&self) -> usize {
        self.kitty_stack.len()
    }

    /// Handles `CSI > flags u`: pushes the previous flags and applies `flags`.
    ///
    /// The stack is bounded to 16 entries; the oldest entry is evicted first.
    pub fn kitty_push(&mut self, flags: u16) {
        if self.kitty_stack.len() >= MAX_KITTY_STACK {
            let _ = self.kitty_stack.pop_front();
        }
        self.kitty_stack.push_back(self.kitty_flags);
        self.kitty_flags = flags;
        self.kitty_enabled = true;
    }

    /// Handles `CSI < n u`: pops `count` saved flag states.
    ///
    /// Popping past an empty stack resets the protocol to disabled/zero flags.
    pub fn kitty_pop(&mut self, count: usize) {
        for _ in 0..count {
            if let Some(previous) = self.kitty_stack.pop_back() {
                self.kitty_flags = previous;
                if !self.kitty_enabled && previous == 0 {
                    break;
                }
            } else {
                self.kitty_flags = 0;
                self.kitty_enabled = false;
                break;
            }
        }
        if self.kitty_stack.is_empty() {
            self.kitty_enabled = false;
            self.kitty_flags = 0;
        }
    }

    /// Handles `CSI = flags ; mode u`.
    ///
    /// `mode` 1 sets/clears all bits, 2 sets bits, 3 clears bits; other modes
    /// are ignored. The protocol becomes active when flags are applied.
    pub fn kitty_set(&mut self, flags: u16, mode: u8) {
        match mode {
            1 => self.kitty_flags = flags,
            2 => self.kitty_flags |= flags,
            3 => self.kitty_flags &= !flags,
            _ => return,
        }
        self.kitty_enabled = true;
    }

    /// Resets Kitty protocol state (stack, flags, enabled) while leaving other modes.
    pub fn kitty_reset(&mut self) {
        self.kitty_stack.clear();
        self.kitty_flags = 0;
        self.kitty_enabled = false;
    }
}
