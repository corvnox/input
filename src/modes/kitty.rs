// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty keyboard stack state transitions.

use super::flags::MAX_KITTY_STACK;
use super::input::InputModes;

impl InputModes {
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
