//! The MIDI input port in the app (the fork's task-261, `docs/midi.md` section 3): bytes fed
//! through the port's seam (`orb_ui::midi_in::FakeInputs`, no device) move the panel and the
//! player as the original's Remote MIDI Control does, Program Synth programs the focused
//! section, a move is recorded in song mode; in screen reader mode a move is said once when the
//! moves stop, a lost port once, and Options > MIDI reads as Options > Audio Output; with the
//! mode off nothing is said.

#[path = "common/a11y.rs"]
mod a11y;

use std::sync::Arc;

use a11y::{AppTree, Frames};
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, Vec2};
use orb_engine::song::Device;
use orb_engine::tables::Tables;
use orb_player::output::Health;
use orb_player::{Audio, CALL_FRAMES};
use orb_ui::app::App;
use orb_ui::keys::KeyMode;
use orb_ui::layout::{PANEL_H, PANEL_W};
use orb_ui::link::Link;
use orb_ui::midi_in::FakeInputs;
use orb_ui::model::Panel;
use orb_ui::screen_reader::ScreenReaderSetting;
use orb_ui::settings::MidiChoice;

const PORT: &str = "Keys";

struct H {
    t: AppTree,
    audio: Audio,
    inputs: Arc<FakeInputs>,
    /// The time stamp of the next message.
    ms: u64,
}

impl H {
    /// An app on a player with the input "Keys" open, Remote MIDI Control on channel 1.
    fn new(sr: bool) -> H {
        let samples = Some(rbm::standard::builtin_samples());
        let (link, audio) = Link::new(Arc::new(Tables::new()), samples.clone());
        let mut app = App::with_link(Panel::new(), link, None);
        app.samples = samples;
        app.audio_health = Some(Health::started());
        app.settings.screen_reader = if sr {
            ScreenReaderSetting::On
        } else {
            ScreenReaderSetting::Off
        };
        app.new_now();
        let inputs = FakeInputs::new(&[PORT, "Pads"]);
        app.set_midi_inputs(inputs.clone());
        app.settings.midi = MidiChoice {
            port: Some(PORT.into()),
            channel: 0,
            remote: true,
        };
        app.start_midi();
        assert_eq!(app.midi_port(), Some(PORT));
        let mut h = H {
            t: AppTree {
                frames: Frames::new(Vec2::new(PANEL_W, PANEL_H)),
                app,
            },
            audio,
            inputs,
            ms: 0,
        };
        h.run(4);
        h
    }

    /// `n` frames, each after two engine calls.
    fn run(&mut self, n: usize) {
        let mut out = vec![0i16; 2 * CALL_FRAMES];
        for _ in 0..n {
            for _ in 0..2 {
                self.audio.render_i16(&mut out);
            }
            self.t.frame(vec![]);
        }
    }

    /// Bytes from the port, then a frame that applies them and two that show them.
    fn midi(&mut self, bytes: &[u8]) {
        self.ms += 10;
        self.inputs.feeder(PORT).unwrap().send(self.ms, bytes);
        self.run(3);
    }

    /// Frames for more than the speech's pause (0.3 s at 16 ms a frame).
    fn pause(&mut self) {
        self.run(25);
    }

    fn panel(&self) -> &Panel {
        &self.t.app.panel
    }

    fn serial(&self) -> u64 {
        self.t.app.announcer.serial()
    }

    fn said(&self) -> String {
        self.t.app.announcer.text().unwrap_or_default().to_string()
    }
}

/// Remote MIDI Control through the port moves the panel and the player, on the chosen channel
/// only and only when on; with the mode off nothing is said.
#[test]
fn remote_control_through_the_port_moves_the_panel() {
    let mut h = H::new(false);
    let before = h.serial();
    // a 303 knob, the 808's shared-slot switch, a mixer fader, the delay steps
    h.midi(&[0xB0, 25, 100, 46, 127, 14, 90, 100, 127]);
    assert_eq!(h.panel().value("tb303_1.cutoff"), Some(100));
    assert_eq!(h.panel().value("tr808.slot3_switch"), Some(1));
    assert_eq!(h.panel().value("mixer2.level"), Some(90));
    assert_eq!(h.panel().value("delay.steps"), Some(32));
    // the player has them: the panel shows the engine's values
    let s = *h.t.app.link.as_mut().unwrap().player().snapshot();
    assert_eq!(s.live[Device::Tb303_1 as usize].as_slice()[3], 100);
    assert_eq!(s.mixer.channels[1].level, 90);
    // a toggle note twice
    let on = h.panel().value("delay.on").unwrap();
    h.midi(&[0x90, 75, 100]);
    assert_eq!(h.panel().value("delay.on"), Some(1 - on));
    h.midi(&[0x90, 75, 100, 0x80, 75, 0]);
    assert_eq!(h.panel().value("delay.on"), Some(on));
    // pattern selection: 808 bank C (41), pattern 4 (46) = C4
    h.midi(&[0x90, 41, 100, 0x90, 46, 100]);
    assert_eq!(h.panel().rows[2].pattern, 19);
    // another channel does nothing; the channel chosen does
    h.midi(&[0xB1, 25, 7]);
    assert_eq!(h.panel().value("tb303_1.cutoff"), Some(100));
    h.t.app.settings.midi.channel = 1;
    h.midi(&[0xB1, 25, 7]);
    assert_eq!(h.panel().value("tb303_1.cutoff"), Some(7));
    // Remote MIDI Control off: the bytes are dropped
    h.t.app.settings.midi.remote = false;
    h.midi(&[0xB1, 25, 50]);
    assert_eq!(h.panel().value("tb303_1.cutoff"), Some(7));
    h.pause();
    assert_eq!(h.serial(), before, "nothing is said with the mode off");
}

/// Program Synth from Keyboard by MIDI (`docs/standard_midi_mapping.md` section 7): the focus
/// notes choose the section, the notes press its buttons as the panel's keys do.
#[test]
fn program_synth_notes_program_the_focused_section() {
    let mut h = H::new(false);
    h.t.app.key_mode = KeyMode::Synth;
    // 303-1 (focus note 65): pitch key D# (note 15) on the edit step 1, then Octave up (26)
    h.midi(&[0x90, 65, 100, 0x90, 15, 100, 0x80, 15, 0, 0x90, 26, 100]);
    assert_eq!(h.panel().focus, 0);
    let s = h.panel().synth[0].step(h.panel().edit_pattern(0));
    assert_eq!((s.note, s.up), (3, true));
    // Back (30) from step 1 wraps to step 16, as the panel's Back
    h.midi(&[0x90, 30, 100]);
    assert_eq!(h.panel().synth[0].edit, 15);
    // the 808 (67): instrument SD (note 30), its step 5 (note 16) on, then off
    h.midi(&[0x90, 67, 100, 0x90, 30, 100, 0x90, 16, 100]);
    assert_eq!((h.panel().focus, h.panel().inst808), (2, 2));
    assert!(h.panel().steps808[2][4]);
    h.midi(&[0x90, 16, 100]);
    assert!(!h.panel().steps808[2][4]);
    // the 909 (68): BD (29), step 1 (12) as a click sets it (the next of off, on, accent)
    h.midi(&[0x90, 68, 100, 0x90, 29, 100]);
    assert_eq!(h.panel().inst909, 1);
    let was = h.panel().steps909[1][0];
    h.midi(&[0x90, 12, 100]);
    assert_eq!(h.panel().steps909[1][0], (was + 1) % 3);
    // the keyboard mode notes: 96 Select Patterns, saved with the app's mode
    h.midi(&[0x90, 96, 100]);
    assert_eq!(h.t.app.key_mode, KeyMode::Patterns);
    assert_eq!(h.t.app.settings.keyboard_mode, KeyMode::Patterns);
    h.midi(&[0x90, 19, 100]);
    assert_eq!(
        h.panel().rows[0].pattern,
        2,
        "note 19 selects pattern A3 now"
    );
}

/// A MIDI move in song mode with Record on is recorded like a mouse move (`docs/midi.md`
/// section 1): the panel's own message, the engine's record hook.
#[test]
fn a_midi_move_is_recorded_in_song_mode() {
    let mut h = H::new(false);
    h.t.app.panel.press("transport.mode", 0.0);
    h.run(2);
    // Record (71) and Play (69) by MIDI too
    h.midi(&[0x90, 71, 100, 0x90, 69, 100]);
    assert!(h.panel().transport.recording && h.panel().transport.playing);
    for k in 0..8u8 {
        h.midi(&[0xB0, 25, 20 + 10 * k]);
        h.run(10);
    }
    // Stop (70) turns Record off, which merges the recording
    h.midi(&[0x90, 70, 100]);
    h.run(3);
    assert!(!h.panel().transport.recording);
    let link = h.t.app.link.as_ref().unwrap();
    let rec = link.recorded_tracks().expect("the merge's tracks");
    let cutoff: Vec<u8> = rec[Device::Tb303_1 as usize]
        .iter()
        .filter(|e| e.ctrl == 3)
        .map(|e| e.value)
        .collect();
    assert!(cutoff.len() >= 2, "{cutoff:?}");
    assert!(cutoff.contains(&90), "{cutoff:?}");
}

/// Screen reader mode: a move is said once, with the control's name and its new value, when
/// the moves stop for 0.3 s; the controls of a burst each once, in the order they first moved,
/// also while the song plays.
#[test]
fn a_midi_move_is_said_once_when_the_moves_stop() {
    let mut h = H::new(true);
    h.t.app.panel.press("transport.play", 0.0);
    h.run(3);
    let before = h.serial();
    // a knob turned in many steps, then the master fader, then the knob again
    for v in [10u8, 30, 50, 70] {
        h.midi(&[0xB0, 25, v]);
    }
    h.midi(&[0xB0, 7, 100]);
    h.midi(&[0xB0, 25, 90]);
    assert_eq!(h.serial(), before, "nothing while the moves go on");
    // about 0.2 s after the last move (the frame that applied it, two more, then ten, at
    // 16 ms a frame): still nothing
    h.run(10);
    assert_eq!(h.serial(), before, "nothing before the 0.3 s pause");
    h.pause();
    assert_eq!(h.serial(), before + 1, "one message: {}", h.said());
    let said = h.said();
    let cutoff = said.find("303-1 Cutoff: ").expect(&said);
    let master = said.find("Master").expect(&said);
    assert!(cutoff < master, "in the order they first moved: {said}");
    assert_eq!(said.matches("Cutoff").count(), 1, "{said}");
    // the knob's new value, in its unit (the screen reader's speech)
    let speech = h.t.app.speech();
    let want = orb_ui::a11y::names::control_value_text(h.panel(), "tb303_1.cutoff", 90, speech);
    assert!(said.contains(&want), "{said} / {want}");
    // nothing more while nothing moves
    h.pause();
    assert_eq!(h.serial(), before + 1);
    // a pattern, a toggle and the row focus
    h.midi(&[0x90, 19, 100, 0x90, 75, 100, 0x90, 66, 100]);
    h.pause();
    let said = h.said();
    assert!(said.starts_with("303-1 pattern A3"), "{said}");
    assert!(said.contains("Delay"), "{said}");
    assert!(said.ends_with("Row focus: 303-2"), "{said}");
}

/// A lost port is said once and not opened again when it comes back; with the mode off the
/// status line shows it and nothing is said.
#[test]
fn a_lost_port_is_said_once_and_not_reopened() {
    for sr in [true, false] {
        let mut h = H::new(sr);
        let before = h.serial();
        h.inputs.set_names(&["Pads"]);
        // the list is looked at once a second
        h.run(70);
        assert_eq!(h.t.app.midi_port(), None);
        let want = "MIDI input Keys was lost";
        assert_eq!(h.t.app.status.as_deref(), Some(want));
        assert_eq!(h.serial(), before + u64::from(sr), "sr {sr}");
        if sr {
            assert_eq!(h.said(), want);
        }
        // it comes back: still closed, nothing said, the choice still saved
        h.inputs.set_names(&[PORT, "Pads"]);
        h.run(70);
        assert_eq!(h.t.app.midi_port(), None);
        assert_eq!(h.serial(), before + u64::from(sr));
        assert_eq!(h.t.app.settings.midi.port.as_deref(), Some(PORT));
        // Options > MIDI shows it as not open; choosing it opens it again
        h.t.app.show_midi();
        h.run(3);
        if sr {
            let port =
                h.t.tree()
                    .by_role(Role::ComboBox)
                    .find(|(_, n)| a11y::name(n) == Some("Port"))
                    .and_then(|(_, n)| a11y::value(n).map(str::to_string));
            assert_eq!(port.as_deref(), Some("Keys (not open)"));
        }
        h.t.app.midi_choose_port(Some(PORT.into()));
        assert_eq!(h.t.app.midi_port(), Some(PORT));
        assert_eq!(h.serial(), before + 2 * u64::from(sr));
        if sr {
            assert_eq!(h.said(), "Port: Keys");
        }
    }
}

/// The start opens the saved port by name; a port that is not there is said on the status
/// line and stays saved.
#[test]
fn the_start_opens_the_saved_port_by_name() {
    let mut a = AppTree::new();
    let inputs = FakeInputs::new(&["Pads", PORT]);
    a.app.set_midi_inputs(inputs.clone());
    a.app.settings.midi.port = Some(PORT.into());
    a.app.settings.keyboard_mode = KeyMode::Patterns;
    a.app.start_midi();
    assert_eq!(a.app.midi_port(), Some(PORT));
    assert_eq!(a.app.key_mode, KeyMode::Patterns, "the saved keyboard mode");
    let mut b = AppTree::new();
    b.app.set_midi_inputs(FakeInputs::new(&["Pads"]));
    b.app.settings.midi.port = Some(PORT.into());
    b.app.start_midi();
    assert_eq!(b.app.midi_port(), None);
    assert_eq!(
        b.app.status.as_deref(),
        Some("MIDI input Keys cannot be opened: it is not connected")
    );
    assert_eq!(b.app.settings.midi.port.as_deref(), Some(PORT));
    // no saved port: none is opened (the original opens the first that opens)
    let mut c = AppTree::new();
    c.app.set_midi_inputs(FakeInputs::new(&["Pads"]));
    c.app.start_midi();
    assert_eq!(c.app.midi_port(), None);
}

fn app(sr: bool) -> AppTree {
    let mut h = AppTree::new();
    h.app.settings.screen_reader = if sr {
        ScreenReaderSetting::On
    } else {
        ScreenReaderSetting::Off
    };
    h.app.set_midi_inputs(FakeInputs::new(&[PORT, "Pads"]));
    h.frame(vec![]);
    h
}

fn settle(a: &mut AppTree) {
    for _ in 0..3 {
        a.frame(vec![]);
    }
}

fn combos(a: &AppTree) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = a
        .tree()
        .by_role(Role::ComboBox)
        .map(|(_, n)| {
            (
                a11y::name(n).unwrap_or_default().to_string(),
                a11y::value(n).unwrap_or_default().to_string(),
            )
        })
        .collect();
    v.sort();
    v
}

fn focused_name(a: &AppTree) -> String {
    let n = a.tree().focused().expect("a focus");
    a11y::name(n)
        .or(a11y::value(n))
        .unwrap_or_default()
        .to_string()
}

/// Options > MIDI in screen reader mode: a Dialog named MIDI, the focus on Port, named combo
/// boxes with their values and the hint, the check box, one announcement per change, Escape on
/// an open list keeps the focus on its box, the next Escape closes the window.
#[test]
fn options_midi_reads_as_audio_output() {
    let mut a = app(true);
    a.app.show_midi();
    settle(&mut a);
    assert!(a.app.midi_is_open());
    let dialogs: Vec<String> = a
        .tree()
        .by_role(Role::Dialog)
        .map(|(_, n)| a11y::name(n).unwrap_or_default().to_string())
        .collect();
    assert_eq!(dialogs, ["MIDI"]);
    assert_eq!(
        combos(&a),
        [
            ("Channel".to_string(), "1".to_string()),
            ("Keyboard mode".to_string(), "Select Patterns".to_string()),
            ("Port".to_string(), "None".to_string()),
        ]
    );
    for (_, n) in a.tree().by_role(Role::ComboBox) {
        assert_eq!(n.description(), Some("Alt+Down opens the list"));
    }
    let check: Vec<_> = a.tree().by_name("Remote MIDI Control").collect();
    assert_eq!(check.len(), 1);
    assert_eq!(a11y::role(check[0].1), Role::CheckBox);
    assert_eq!(focused_name(&a), "Port");
    // Down on the closed box chooses the next port at once: opened, said once
    let n = a.app.announcer.serial();
    a.key(Key::ArrowDown);
    settle(&mut a);
    assert_eq!(a.app.midi_port(), Some(PORT));
    assert_eq!(a.app.settings.midi.port.as_deref(), Some(PORT));
    assert_eq!(a.app.announcer.serial(), n + 1);
    assert_eq!(a.app.announcer.text(), Some("Port: Keys"));
    // the Channel box: Enter opens the list, Escape closes it and keeps the focus
    a.key(Key::Tab);
    assert_eq!(focused_name(&a), "Channel");
    a.key(Key::Enter);
    settle(&mut a);
    assert!(a.tree().by_role(Role::ListBox).next().is_some());
    a.key(Key::ArrowDown);
    a.key(Key::Escape);
    settle(&mut a);
    assert!(a.tree().by_role(Role::ListBox).next().is_none());
    assert!(a.app.midi_is_open());
    assert_eq!(focused_name(&a), "Channel");
    assert_eq!(a.app.settings.midi.channel, 0, "Escape keeps the choice");
    a.key(Key::ArrowDown);
    assert_eq!(a.app.settings.midi.channel, 1);
    assert_eq!(a.app.announcer.text(), Some("Channel: 2"));
    // the keyboard mode is the Options menu's
    a.key(Key::Tab);
    a.key(Key::Tab);
    assert_eq!(focused_name(&a), "Keyboard mode");
    a.key(Key::ArrowDown);
    assert_eq!(a.app.key_mode, KeyMode::Synth);
    assert_eq!(a.app.announcer.text(), Some("Program synth from keyboard"));
    // Escape closes the window
    a.key(Key::Escape);
    settle(&mut a);
    assert!(!a.app.midi_is_open());
}

/// A port that refuses to open is said on the status line and the choice keeps no port.
#[test]
fn a_port_that_cannot_be_opened_is_said() {
    let mut a = app(true);
    let inputs = FakeInputs::new(&[PORT]);
    inputs.refuse(PORT);
    a.app.set_midi_inputs(inputs);
    a.app.midi_choose(MidiChoice {
        port: Some(PORT.into()),
        ..Default::default()
    });
    let want = "MIDI input Keys cannot be opened: it is in use by another program";
    assert_eq!(a.app.status.as_deref(), Some(want));
    assert_eq!(a.app.announcer.text(), Some(want));
    assert_eq!(a.app.settings.midi.port, None);
    assert_eq!(a.app.midi_port(), None);
}

/// With the mode off the window is egui's: a Window, no Dialog, no named combo boxes, and
/// nothing is said when a choice changes.
#[test]
fn with_the_mode_off_options_midi_is_a_plain_window() {
    let mut a = app(false);
    a.app.show_midi();
    settle(&mut a);
    assert!(a.tree().by_role(Role::Dialog).next().is_none());
    assert!(
        a.tree()
            .by_role(Role::Window)
            .any(|(_, n)| a11y::name(n) == Some("MIDI"))
    );
    assert!(a.tree().by_name("Port").next().is_none());
    let n = a.app.announcer.serial();
    a.app.midi_choose(MidiChoice {
        port: Some(PORT.into()),
        channel: 4,
        remote: true,
    });
    assert_eq!(a.app.midi_port(), Some(PORT));
    assert_eq!(a.app.announcer.serial(), n);
    a.key(Key::Escape);
    settle(&mut a);
    assert!(!a.app.midi_is_open());
}
