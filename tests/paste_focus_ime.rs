// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputEncoder, InputError, InputModes, MAX_PASTE_BYTES};

#[test]
fn paste_bracketed_and_raw_with_cap() {
    let mut modes = InputModes::new();
    let encoder = InputEncoder::new(modes.clone());
    let mut out = Vec::new();
    encoder.encode_paste("hi\nthere", &mut out).expect("paste");
    assert_eq!(out, b"hi\nthere");
    modes.bracketed_paste = true;
    let encoder = InputEncoder::new(modes);
    out.clear();
    encoder.encode_paste("hi", &mut out).expect("paste");
    assert_eq!(out, b"\x1b[200~hi\x1b[201~");

    let oversized = vec![b'a'; MAX_PASTE_BYTES + 1];
    out.clear();
    assert_eq!(
        encoder.encode_paste_bytes(&oversized, &mut out),
        Err(InputError::TooLarge)
    );
    assert!(out.is_empty());
    let exact = vec![b'a'; MAX_PASTE_BYTES];
    encoder
        .encode_paste_bytes(&exact, &mut out)
        .expect("cap boundary");
    assert!(out.ends_with(b"\x1b[201~"));
}

#[test]
fn focus_and_ime_commit() {
    let modes = InputModes::new();
    let encoder = InputEncoder::new(modes);
    let mut out = Vec::new();
    assert!(!encoder.encode_focus(true, &mut out));
    assert!(out.is_empty());
    let mut modes = InputModes::new();
    modes.focus_events = true;
    let encoder = InputEncoder::new(modes);
    assert!(encoder.encode_focus(true, &mut out));
    assert_eq!(out, b"\x1b[I");
    out.clear();
    assert!(encoder.encode_focus(false, &mut out));
    assert_eq!(out, b"\x1b[O");
    out.clear();
    encoder.encode_ime_commit("日本", &mut out);
    assert_eq!(out, "日本".as_bytes());
}
