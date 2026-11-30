//! The row focus is spoken (TASK-259, docs/accessibility.md 3.2): Ctrl+Up / Ctrl+Down say the row
//! that has it, entering a machine's section that moves it says so once, and with screen reader
//! mode off nothing is said.

#[path = "common/a11y.rs"]
mod a11y;

use a11y::AppTree;
use eframe::egui::{Event, Key, Modifiers};
use orb_ui::screen_reader::ScreenReaderSetting;

fn app(screen_reader: bool) -> AppTree {
    let mut h = AppTree::new();
    h.app.menu = true;
    h.app.settings.screen_reader = if screen_reader {
        ScreenReaderSetting::On
    } else {
        ScreenReaderSetting::Off
    };
    h.frame(vec![]);
    h
}

fn key_event(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers,
    }
}

fn key_with(h: &mut AppTree, key: Key, modifiers: Modifiers) {
    h.frame(vec![key_event(key, true, modifiers)]);
    h.frame(vec![key_event(key, false, modifiers)]);
}

fn said(h: &AppTree) -> Option<String> {
    h.app.announcer.text().map(str::to_string)
}

#[test]
fn ctrl_up_and_down_say_the_row_once_per_press() {
    let mut a = app(true);
    let start = a.app.announcer.serial();
    let mut heard = vec![];
    for key in [
        Key::ArrowDown,
        Key::ArrowDown,
        Key::ArrowDown,
        Key::ArrowDown,
        Key::ArrowUp,
    ] {
        let before = a.app.announcer.serial();
        key_with(&mut a, key, Modifiers::CTRL);
        assert_eq!(
            a.app.announcer.serial(),
            before + 1,
            "one message per press"
        );
        heard.push(said(&a).unwrap());
    }
    assert_eq!(a.app.announcer.serial(), start + 5);
    assert_eq!(
        heard,
        [
            "Row focus: 303-2",
            "Row focus: 808",
            "Row focus: 909",
            "Row focus: 303-1",
            "Row focus: 909",
        ]
    );
}

#[test]
fn entering_a_machines_section_says_the_row_focus_only_when_it_moves() {
    let mut a = app(true);
    assert_eq!(a.app.panel.focus, 0);
    let n = a.app.announcer.serial();
    // F6 to the Transport, then 303-1 (the row focus is there already): nothing said
    a.key(Key::F6);
    a.key(Key::F6);
    assert_eq!(a.app.panel.focus, 0);
    assert_eq!(a.app.announcer.serial(), n, "the row focus was there");
    // the second 303's section moves it
    a.key(Key::F6);
    assert_eq!(a.app.panel.focus, 1);
    assert_eq!(a.app.announcer.serial(), n + 1);
    assert_eq!(said(&a).as_deref(), Some("Row focus"));
    // a frame in the same section adds nothing
    a.frame(vec![]);
    assert_eq!(a.app.announcer.serial(), n + 1);
}

#[test]
fn the_row_focus_is_not_spoken_with_the_mode_off() {
    let mut a = app(false);
    key_with(&mut a, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        a.app.panel.focus, 1,
        "the original's Down moves the row focus"
    );
    assert_eq!(a.app.announcer.serial(), 0);
    // Ctrl+Up / Ctrl+Down: with the mode off they are not the row keys (the plain Up / Down
    // are), so the row focus stays and nothing is said
    key_with(&mut a, Key::ArrowDown, Modifiers::CTRL);
    let after_down = a.app.panel.focus;
    key_with(&mut a, Key::ArrowUp, Modifiers::CTRL);
    let after_up = a.app.panel.focus;
    assert_eq!((after_down, after_up), (CTRL_DOWN_OFF, CTRL_UP_OFF));
    assert_eq!(
        a.app.announcer.serial(),
        0,
        "Ctrl+Up / Ctrl+Down say nothing"
    );
    // entering a machine's section: with the mode off there are no sections to enter
    let before = a.app.panel.focus;
    for _ in 0..4 {
        a.key(Key::F6);
        a.key(Key::Tab);
    }
    assert_eq!(a.app.panel.focus, before, "no section moves the row focus");
    assert_eq!(
        a.app.announcer.serial(),
        0,
        "entering a section says nothing"
    );
}

// where Ctrl+Down and then Ctrl+Up leave the row focus (row 1 after the plain Down) with the
// mode off, pinned from a run: neither moves it, the original's Up / Down are the plain keys
const CTRL_DOWN_OFF: usize = 1;
const CTRL_UP_OFF: usize = 1;
