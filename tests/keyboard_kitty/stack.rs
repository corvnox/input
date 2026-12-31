// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{InputModes, KITTY_ALL_KEYS_AS_ESCAPES, KITTY_DISAMBIGUATE};

#[test]
fn kitty_stack_push_pop_set_reset() {
    let mut modes = InputModes::new();
    assert!(!modes.kitty_enabled());
    modes.kitty_push(KITTY_DISAMBIGUATE);
    assert!(modes.kitty_enabled());
    assert_eq!(modes.kitty_flags(), 1);
    modes.kitty_push(KITTY_ALL_KEYS_AS_ESCAPES);
    assert_eq!(modes.kitty_flags(), 8);
    assert_eq!(modes.kitty_stack_len(), 2);
    modes.kitty_pop(1);
    assert_eq!(modes.kitty_flags(), 1);
    assert!(modes.kitty_enabled());
    modes.kitty_pop(1);
    assert_eq!(modes.kitty_flags(), 0);
    assert!(!modes.kitty_enabled());
    modes.kitty_pop(5);
    assert_eq!(modes.kitty_flags(), 0);

    for _ in 0..20 {
        modes.kitty_push(1);
    }
    assert_eq!(modes.kitty_stack_len(), 16);
    modes.kitty_reset();
    assert!(!modes.kitty_enabled());
    assert_eq!(modes.kitty_stack_len(), 0);

    modes.kitty_set(1, 1);
    assert_eq!(modes.kitty_flags(), 1);
    modes.kitty_set(2, 2);
    assert_eq!(modes.kitty_flags(), 3);
    modes.kitty_set(1, 3);
    assert_eq!(modes.kitty_flags(), 2);
    modes.kitty_set(4, 9);
    assert_eq!(modes.kitty_flags(), 2);
}

#[test]
fn kitty_stack_partial_pop_and_eviction() {
    let mut modes = InputModes::new();
    modes.kitty_push(1);
    modes.kitty_push(2);
    modes.kitty_push(4);
    assert_eq!(modes.kitty_stack_len(), 3);
    assert_eq!(modes.kitty_flags(), 4);
    modes.kitty_pop(2);
    assert_eq!(modes.kitty_flags(), 1);
    assert!(modes.kitty_enabled());
    assert_eq!(modes.kitty_stack_len(), 1);
    modes.kitty_pop(3);
    assert_eq!(modes.kitty_flags(), 0);
    assert!(!modes.kitty_enabled());
    assert_eq!(modes.kitty_stack_len(), 0);

    let mut full = InputModes::new();
    full.kitty_push(10);
    for flags in 1..=16 {
        full.kitty_push(flags);
    }
    assert_eq!(full.kitty_stack_len(), 16);
    assert_eq!(full.kitty_flags(), 16);
    full.kitty_pop(15);
    assert_eq!(full.kitty_flags(), 1);
    assert_eq!(full.kitty_stack_len(), 1);
    full.kitty_pop(1);
    assert_eq!(full.kitty_flags(), 0);
    assert!(!full.kitty_enabled());
}
