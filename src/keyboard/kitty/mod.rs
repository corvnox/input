// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty keyboard protocol encoding.

mod codes;
mod encode;
mod modifiers;
mod resolve;

pub(super) use encode::encode;
