//! The computer keyboard (docs/ui_spec.md section 10, mapping decided in task-054): keys by
//! their physical US position as the manual pictures them, whatever the layout. The window
//! gives each key press as an egui key; this module maps it to what the panel does.
//!
//! egui 0.37 cannot tell a numpad key from the key it shares a name with (egui-winit maps
//! `Numpad4` and `Digit4` both to `Key::Num4`, `NumpadEnter` to `Enter`, `NumpadSubtract` to
//! `Minus`, `NumpadDivide` to `Slash`; `NumpadMultiply` gives no key at all). On Windows the
//! window's message hook knows which key it was (`numpad.rs`, task-225) and `map` gets it as
//! its `numpad` flag: a numpad key has the original's numpad meaning in every mode and focus.
//! The main keyboard's keys that the original keeps on the same codes are resolved by the mode
//! and the focus, see [`map`].

use egui::Key;

/// The Options menu's keyboard mode (docs/ui_spec.md section 10): one setting, two values, for
/// the computer keys and MIDI. The default is Select Patterns, the original's (mode 11,
/// `sub_41C210` 0x41C272; the user's decision of 2026-11-30, the fork's task-261: upstream's
/// default was Program Synth).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyMode {
    /// "Program Synth from Keyboard" (Ctrl/Cmd+F): the focused row's synth and tap keys.
    Synth,
    /// "Select Patterns from Keyboard" (Ctrl/Cmd+G): the four rows' pattern buttons.
    #[default]
    Patterns,
}

/// What a key does to the panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// The same as a mouse down on the trigger, toggle or grid button of this layout id.
    Press(String),
    /// A repeat or wind button (tempo, bar, rewind, fast forward): a step at the key press, then
    /// the held-button schedule. The layout id of the arrow.
    Arrow(&'static str),
    /// Space: Play if stopped, Stop otherwise.
    PlayStop,
    /// Numpad 1 / 2: locate to the loop start (false) or the loop end (true).
    Locate(bool),
    /// Up / Down: the focus moves by -1 / +1 row, wrapping.
    Focus(i32),
    /// Tab (false) / Shift+Tab (true) on a 303: the playing step becomes a note / a rest.
    Tap303(bool),
    /// A drum tap key: instrument 0 (AC) to 11 of the focused drum machine.
    TapDrum(usize),
}

/// The 303 pitch keys, `C F V G B N J M K , L . /` = notes 0..=12.
const PITCH: [Key; 13] = [
    Key::C,
    Key::F,
    Key::V,
    Key::G,
    Key::B,
    Key::N,
    Key::J,
    Key::M,
    Key::K,
    Key::Comma,
    Key::L,
    Key::Period,
    Key::Slash,
];

/// The drum tap keys, `A S D F G H J K L ; '` = instruments 1..=11.
const DRUM: [Key; 11] = [
    Key::A,
    Key::S,
    Key::D,
    Key::F,
    Key::G,
    Key::H,
    Key::J,
    Key::K,
    Key::L,
    Key::Semicolon,
    Key::Quote,
];

/// The pattern keys of the four rows: `1`..`8`, `Q`..`I`, `A`..`K`, `Z`..`,`.
const PATTERN: [[Key; 8]; 4] = [
    [
        Key::Num1,
        Key::Num2,
        Key::Num3,
        Key::Num4,
        Key::Num5,
        Key::Num6,
        Key::Num7,
        Key::Num8,
    ],
    [
        Key::Q,
        Key::W,
        Key::E,
        Key::R,
        Key::T,
        Key::Y,
        Key::U,
        Key::I,
    ],
    [
        Key::A,
        Key::S,
        Key::D,
        Key::F,
        Key::G,
        Key::H,
        Key::J,
        Key::K,
    ],
    [
        Key::Z,
        Key::X,
        Key::C,
        Key::V,
        Key::B,
        Key::N,
        Key::M,
        Key::Comma,
    ],
];

/// The key an event stands for: its physical position, else (a platform that does not report
/// it, or a scancode egui does not know) the logical key, which then follows the layout.
pub fn position(key: Key, physical: Option<Key>) -> Key {
    physical.unwrap_or(key)
}

/// What the key `k` (a [`position`]) does with `shift` held, in `mode`, with the focus on row
/// `focus` (0..=3: the two 303s, the 808, the 909). `None`: the key does nothing.
///
/// A key the original keeps on two codes (the numpad's and the main keyboard's) is resolved:
/// - digits `1`..`8` select patterns in [`KeyMode::Patterns`] (and then `4 5 7 8 1 2` are no
///   transport keys); in [`KeyMode::Synth`] all digits are the numpad's;
/// - Enter is the 303's Step when a 303 has the focus in Synth mode, else Play;
/// - `/` is the 303's high C there, else the loop switch;
/// - `-` is Note/Pause (303) or AC (drums) in Synth mode, else tempo down.
///
/// `=` is the alias of Note/Pause and AC (the main keyboard's OEM plus key), only in Synth mode.
///
/// `numpad`: the key is on the numpad (`numpad.rs`; `k` is the key egui names it). Then it is
/// the original's numpad code, whatever the mode, the focus and `shift` (`sub_42D1D3`,
/// `sub_492312`, docs/ui_spec.md section 10): `+` `-` tempo up / down, `0` Stop, `1` / `2`
/// locate to the loop start / end, `4` / `5` Rewind / Fast forward, `7` / `8` Bar down / up,
/// Enter Play, `/` Loop. `3`, `6`, `9` and `.` do nothing. (`*`, Record, has no egui key: the
/// app gives it as Insert.)
pub fn map(k: Key, shift: bool, numpad: bool, mode: KeyMode, focus: usize) -> Option<Action> {
    if numpad {
        return map_numpad(k);
    }
    let synth = mode == KeyMode::Synth;
    let is303 = focus < 2;
    let press = |id: &str| Some(Action::Press(id.into()));
    // Always active (the window's handler).
    match k {
        Key::Space => return Some(Action::PlayStop),
        Key::ArrowUp => return Some(Action::Focus(-1)),
        Key::ArrowDown => return Some(Action::Focus(1)),
        Key::Insert => return press("transport.record"),
        // numpad + ; a shifted `=` (`+` on a US keyboard) is no alias of Note/Pause/AC
        Key::Plus => return Some(Action::Arrow("transport.tempo_up")),
        Key::Equals if shift => return Some(Action::Arrow("transport.tempo_up")),
        _ => {}
    }
    if synth {
        // The focused row's synth keys.
        let row = format!("tb303_{}", focus + 1);
        if is303 {
            if let Some(n) = PITCH.iter().position(|&p| p == k) {
                return press(&format!("{row}.key{n}"));
            }
            let name = match k {
                Key::Enter => "step",
                Key::Backspace => "back",
                Key::P => "accent",
                Key::OpenBracket => "slide",
                Key::Semicolon => "down",
                Key::Quote => "up",
                Key::Minus | Key::Equals => "note_pause",
                Key::Tab => return Some(Action::Tap303(shift)),
                _ => "",
            };
            if !name.is_empty() {
                return press(&format!("{row}.{name}"));
            }
        } else {
            if matches!(k, Key::Minus | Key::Equals) {
                return Some(Action::TapDrum(0));
            }
            if let Some(n) = DRUM.iter().position(|&p| p == k) {
                return Some(Action::TapDrum(n + 1));
            }
        }
    } else if let Some((r, b)) = PATTERN
        .iter()
        .enumerate()
        .find_map(|(r, row)| row.iter().position(|&p| p == k).map(|b| (r, b)))
    {
        return press(&format!("pattern{}.pattern{}", r + 1, b + 1));
    }
    // The numpad's transport keys.
    match k {
        Key::Enter => press("transport.play"),
        Key::Num0 => press("transport.stop"),
        Key::Slash => press("transport.loop"),
        Key::Minus => Some(Action::Arrow("transport.tempo_down")),
        Key::Num4 if synth => Some(Action::Arrow("transport.rewind")),
        Key::Num5 if synth => Some(Action::Arrow("transport.ff")),
        Key::Num7 if synth => Some(Action::Arrow("transport.bar_down")),
        Key::Num8 if synth => Some(Action::Arrow("transport.bar_up")),
        Key::Num1 if synth => Some(Action::Locate(false)),
        Key::Num2 if synth => Some(Action::Locate(true)),
        _ => None,
    }
}

/// The original's numpad keys, in every mode (see [`map`]).
fn map_numpad(k: Key) -> Option<Action> {
    let press = |id: &str| Some(Action::Press(id.into()));
    match k {
        Key::Plus => Some(Action::Arrow("transport.tempo_up")),
        Key::Minus => Some(Action::Arrow("transport.tempo_down")),
        Key::Enter => press("transport.play"),
        Key::Num0 => press("transport.stop"),
        Key::Slash => press("transport.loop"),
        Key::Num4 => Some(Action::Arrow("transport.rewind")),
        Key::Num5 => Some(Action::Arrow("transport.ff")),
        Key::Num7 => Some(Action::Arrow("transport.bar_down")),
        Key::Num8 => Some(Action::Arrow("transport.bar_up")),
        Key::Num1 => Some(Action::Locate(false)),
        Key::Num2 => Some(Action::Locate(true)),
        _ => None,
    }
}

/// What a key does in screen reader mode (task-188, decisions A11Y-D2 and A11Y-D6,
/// docs/ui_spec.md section 10, "Screen reader mode").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SrAction {
    /// What the panel does, as with the mode off (the original's keys, and F5, F9, F11, F12,
    /// Ctrl+Up / Ctrl+Down and Ctrl+Tab / Ctrl+Shift+Tab, which stand for the original's).
    Panel(Action),
    /// Tab (false) / Shift+Tab (true): the next / previous control of the panel.
    Control(bool),
    /// F6 (false) / Shift+F6 (true): the first control of the next / previous section.
    Section(bool),
    /// Space: presses or toggles the focused control, as a screen reader's Click.
    Activate,
    /// F1: Help > Keyboard Shortcuts.
    Help,
}

/// What the key `k` does in screen reader mode, with `shift` and `ctrl` (Ctrl or Cmd) held, in
/// `mode`, with the row `focus` (see [`map`]; `numpad` as there, a numpad key with Ctrl held is
/// nothing). Up, Down, Page Up, Page Down, Home and End change
/// a focused value control (`App::keyboard`, task-187) and are nothing here; Left and Right are
/// kept for the step editor and the grids (task-190, task-191); F2 to F4 for the read-out keys
/// (task-189); F10 is the menu bar's (task-184). Every other key is [`map`]'s.
pub fn map_screen_reader(
    k: Key,
    shift: bool,
    ctrl: bool,
    numpad: bool,
    mode: KeyMode,
    focus: usize,
) -> Option<SrAction> {
    let panel = |a: Option<Action>| a.map(SrAction::Panel);
    let press = |id: &str| Some(SrAction::Panel(Action::Press(id.into())));
    if numpad {
        return if ctrl {
            None
        } else {
            panel(map(k, shift, true, mode, focus))
        };
    }
    if ctrl {
        // the original's Tab / Shift+Tab and Up / Down, moved; other keys are the menu's
        return match k {
            Key::Tab => panel(map(Key::Tab, shift, false, mode, focus)),
            Key::ArrowUp if !shift => Some(SrAction::Panel(Action::Focus(-1))),
            Key::ArrowDown if !shift => Some(SrAction::Panel(Action::Focus(1))),
            _ => None,
        };
    }
    match k {
        Key::Tab => Some(SrAction::Control(shift)),
        Key::F6 => Some(SrAction::Section(shift)),
        Key::F1 => Some(SrAction::Help),
        Key::F5 => Some(SrAction::Panel(Action::PlayStop)),
        Key::F9 => press("transport.record"),
        Key::F11 => press("transport.loop"),
        Key::F12 => press("transport.mode"),
        Key::Space => Some(SrAction::Activate),
        Key::ArrowUp
        | Key::ArrowDown
        | Key::ArrowLeft
        | Key::ArrowRight
        | Key::PageUp
        | Key::PageDown
        | Key::Home
        | Key::End => None,
        _ => panel(map(k, shift, false, mode, focus)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_reader_mode_moves_the_colliding_keys() {
        let sr =
            |k, shift, ctrl, focus| map_screen_reader(k, shift, ctrl, false, KeyMode::Synth, focus);
        assert_eq!(
            sr(Key::Tab, false, false, 0),
            Some(SrAction::Control(false))
        );
        assert_eq!(sr(Key::Tab, true, false, 0), Some(SrAction::Control(true)));
        assert_eq!(
            sr(Key::Tab, false, true, 0),
            Some(SrAction::Panel(Action::Tap303(false)))
        );
        assert_eq!(
            sr(Key::Tab, true, true, 1),
            Some(SrAction::Panel(Action::Tap303(true)))
        );
        assert_eq!(
            sr(Key::Tab, false, true, 2),
            None,
            "no tap on a drum machine"
        );
        assert_eq!(sr(Key::Space, false, false, 0), Some(SrAction::Activate));
        assert_eq!(sr(Key::ArrowUp, false, false, 0), None);
        assert_eq!(
            sr(Key::ArrowUp, false, true, 0),
            Some(SrAction::Panel(Action::Focus(-1)))
        );
        assert_eq!(
            sr(Key::Enter, false, false, 1),
            Some(SrAction::Panel(Action::Press("tb303_2.step".into())))
        );
        assert_eq!(
            sr(Key::Insert, false, false, 3),
            Some(SrAction::Panel(Action::Press("transport.record".into())))
        );
        for k in [Key::F2, Key::F3, Key::F4, Key::F7, Key::F8, Key::F10] {
            assert_eq!(sr(k, false, false, 0), None, "{k:?}");
        }
        assert_eq!(sr(Key::N, false, true, 0), None, "the menu's");
    }

    #[test]
    fn missing_physical_key_falls_back_to_the_logical_one() {
        assert_eq!(position(Key::A, None), Key::A);
        assert_eq!(position(Key::Q, Some(Key::A)), Key::A);
    }

    #[test]
    fn minus_and_equals_are_note_pause_or_ac() {
        for k in [Key::Minus, Key::Equals] {
            assert_eq!(
                map(k, false, false, KeyMode::Synth, 1),
                Some(Action::Press("tb303_2.note_pause".into()))
            );
            assert_eq!(
                map(k, false, false, KeyMode::Synth, 3),
                Some(Action::TapDrum(0))
            );
        }
        assert_eq!(
            map(Key::Minus, false, false, KeyMode::Patterns, 0),
            Some(Action::Arrow("transport.tempo_down"))
        );
        assert_eq!(map(Key::Equals, false, false, KeyMode::Patterns, 0), None);
    }

    #[test]
    fn patterns_mode_digits_select_and_synth_mode_digits_are_the_numpad() {
        assert_eq!(
            map(Key::Num5, false, false, KeyMode::Patterns, 3),
            Some(Action::Press("pattern1.pattern5".into()))
        );
        assert_eq!(
            map(Key::Comma, false, false, KeyMode::Patterns, 0),
            Some(Action::Press("pattern4.pattern8".into()))
        );
        assert_eq!(
            map(Key::Num5, false, false, KeyMode::Synth, 0),
            Some(Action::Arrow("transport.ff"))
        );
    }

    #[test]
    fn numpad_keys_are_the_originals_in_every_mode_and_focus() {
        let arrow = |a| Some(Action::Arrow(a));
        let press = |id: &str| Some(Action::Press(id.into()));
        let table = [
            (Key::Plus, arrow("transport.tempo_up")),
            (Key::Minus, arrow("transport.tempo_down")),
            (Key::Num4, arrow("transport.rewind")),
            (Key::Num5, arrow("transport.ff")),
            (Key::Num7, arrow("transport.bar_down")),
            (Key::Num8, arrow("transport.bar_up")),
            (Key::Num1, Some(Action::Locate(false))),
            (Key::Num2, Some(Action::Locate(true))),
            (Key::Num0, press("transport.stop")),
            (Key::Enter, press("transport.play")),
            (Key::Slash, press("transport.loop")),
            (Key::Num3, None),
            (Key::Num6, None),
            (Key::Num9, None),
            (Key::Period, None),
            (Key::B, None),
        ];
        for (k, want) in table {
            for mode in [KeyMode::Synth, KeyMode::Patterns] {
                for focus in 0..4 {
                    for shift in [false, true] {
                        assert_eq!(map(k, shift, true, mode, focus), want, "{k:?} {mode:?}");
                        let sr = map_screen_reader(k, shift, false, true, mode, focus);
                        assert_eq!(sr, want.clone().map(SrAction::Panel), "sr {k:?}");
                        assert_eq!(map_screen_reader(k, shift, true, true, mode, focus), None);
                    }
                }
            }
        }
    }

    #[test]
    fn main_keyboard_keys_keep_their_meaning() {
        let press = |id: &str| Some(Action::Press(id.into()));
        let m = |k, mode, focus| map(k, false, false, mode, focus);
        // the key right of 0: Note/Pause or AC in Synth mode, tempo down in Patterns mode
        assert_eq!(
            m(Key::Minus, KeyMode::Synth, 0),
            press("tb303_1.note_pause")
        );
        assert_eq!(m(Key::Minus, KeyMode::Synth, 2), Some(Action::TapDrum(0)));
        assert_eq!(
            m(Key::Minus, KeyMode::Patterns, 2),
            Some(Action::Arrow("transport.tempo_down"))
        );
        // main-row digits, Enter and `/`
        assert_eq!(
            m(Key::Num5, KeyMode::Patterns, 0),
            press("pattern1.pattern5")
        );
        assert_eq!(m(Key::Enter, KeyMode::Synth, 1), press("tb303_2.step"));
        assert_eq!(m(Key::Enter, KeyMode::Synth, 3), press("transport.play"));
        assert_eq!(m(Key::Slash, KeyMode::Synth, 0), press("tb303_1.key12"));
        assert_eq!(m(Key::Slash, KeyMode::Patterns, 0), press("transport.loop"));
        // the main keyboard's period is the 303's B pitch key (numpad `.` is nothing)
        assert_eq!(m(Key::Period, KeyMode::Synth, 0), press("tb303_1.key11"));
    }
}
