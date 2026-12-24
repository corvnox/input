// SPDX-License-Identifier: GPL-3.0-or-later

use std::hint::black_box;
use std::time::Instant;

use corvnox_input::{
    InputEncoder, InputModes, KITTY_ALL_KEYS_AS_ESCAPES, KITTY_DISAMBIGUATE, KeyCode, KeyEvent,
};
use corvnox_types::Modifiers;

fn main() {
    let mut modes = InputModes::new();
    modes.kitty_push(KITTY_DISAMBIGUATE | KITTY_ALL_KEYS_AS_ESCAPES);
    modes.application_cursor_keys = true;
    modes.bracketed_paste = true;
    let encoder = InputEncoder::new(modes);
    let events = [
        KeyEvent::char('a', Modifiers::empty()),
        KeyEvent::char('a', Modifiers::CTRL),
        KeyEvent::new(KeyCode::Up, Modifiers::empty()),
        KeyEvent::new(KeyCode::Enter, Modifiers::SHIFT),
        KeyEvent::new(KeyCode::F(5), Modifiers::ALT),
    ];
    let runs = 200_000;
    let mut out = Vec::with_capacity(256);
    let start = Instant::now();
    for _ in 0..runs {
        for event in &events {
            out.clear();
            encoder.encode_key(event, &mut out);
            black_box(out.len());
        }
    }
    let key_elapsed = start.elapsed();
    let key_count = runs * events.len();

    let paste = "paste payload with text\n".repeat(64);
    let start = Instant::now();
    for _ in 0..10_000 {
        out.clear();
        encoder.encode_paste(&paste, &mut out).expect("paste");
        black_box(out.len());
    }
    let paste_elapsed = start.elapsed();
    println!(
        "input_keys: {key_count} events, {:.2} ms, {:.0} events/s",
        key_elapsed.as_secs_f64() * 1000.0,
        key_count as f64 / key_elapsed.as_secs_f64()
    );
    println!(
        "input_paste: {} bytes, {:.2} ms, {:.2} MiB/s",
        paste.len() * 10_000,
        paste_elapsed.as_secs_f64() * 1000.0,
        (paste.len() * 10_000) as f64 / (1024.0 * 1024.0) / paste_elapsed.as_secs_f64()
    );
}
