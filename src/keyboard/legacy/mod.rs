// SPDX-License-Identifier: GPL-3.0-or-later

//! Legacy xterm/VT key encoding.

mod chars;
mod encode;
mod functions;

pub(super) use encode::encode;
