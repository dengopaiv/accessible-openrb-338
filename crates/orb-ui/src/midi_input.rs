//! The MIDI input port in the app (the fork's task-261, `docs/midi.md` section 3): the port
//! ([`crate::midi_in`]), Remote MIDI Control through the Standard Mapping
//! ([`orb_player::midi`]) moving the panel as a mouse does, and what screen reader mode says of
//! it.
//!
//! Every frame ([`App::midi_poll`]) the port's bytes go through the mapping when Remote MIDI
//! Control is on: the player's commands through [`crate::link::Link::send`] (the panel's own
//! messages, so the engine's record hook records them in song mode with Record on, as the
//! original's), the view's changes (the shown bank, the row focus, the drum instrument, the
//! keyboard mode, the Program Synth presses) on the panel at once. With Remote MIDI Control off
//! the bytes are dropped. The port's callback asks for a frame when bytes arrive, so a move shows
//! while nothing else repaints.
//!
//! Screen reader mode (the user's rule of 2026-11-30): a control moved by MIDI is said with its
//! name and new value once the moves stop for [`SPEAK_AFTER`], also while the song plays; the
//! controls of one burst each once, in the order they first moved, as one message. A control
//! that has the focus is left to the screen reader, which says its own value. With the mode off
//! nothing is said.
//!
//! A lost port (the list no longer names it, looked at every [`CHECK_EVERY`]) is closed and said
//! once, "MIDI input NAME was lost", on the status line; it is not opened again when it comes
//! back (the user's rule of 2026-11-30, as for audio devices): the user chooses it again in
//! Options > MIDI, or the next start opens the saved port by name.

use std::sync::Arc;
use std::time::Duration;

use crate::midi_in::{FakeInputs, Inputs, Port};
use orb_engine::song::Device;
use orb_player::midi::{self, Action, Program, StandardMapping, Timed};

use crate::a11y::{announce, grid, hit_id_of, names, step303};
use crate::app::App;
use crate::keys::KeyMode;
use crate::model::Panel;

/// How long the moves must stop before the moved controls are said (seconds).
pub const SPEAK_AFTER: f64 = 0.3;
/// How often an open port is looked for in the system's list (seconds).
pub const CHECK_EVERY: f64 = 1.0;

/// What the screen reader is to say of a MIDI move, once the moves stop.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Said {
    /// A knob, fader, switch or toggle of the layout, by its id.
    Control(String),
    /// A row's selected pattern.
    Pattern(usize),
    /// A row's shown bank.
    Bank(usize),
    /// The row focus.
    Focus,
    /// The 808's (true) or the 909's selected instrument.
    Instrument(bool),
    KeyMode,
    Playing,
    Recording,
    Position,
    /// A text made when the move was applied (a Program Synth press: what it did then).
    Text(String),
}

/// The port and the mapping.
pub struct MidiIn {
    inputs: Arc<dyn Inputs>,
    port: Option<Port>,
    /// The port has its waker.
    woken: bool,
    mapping: StandardMapping,
    bytes: Vec<Timed<Vec<u8>>>,
    actions: Vec<Timed<Action>>,
    /// When the port was last looked for in the list (egui time).
    checked: Option<f64>,
    /// What is to be said, in the order it first moved, and the time of the last move.
    said: Vec<Said>,
    last_move: f64,
    /// The layout id of each device controller (`link::controls` reversed).
    ids: std::collections::HashMap<(Device, u8), String>,
}

impl Default for MidiIn {
    /// No system inputs (the program switches to WinMM's, `App::use_system_services`).
    fn default() -> Self {
        MidiIn {
            inputs: Arc::new(FakeInputs::default()),
            port: None,
            woken: false,
            mapping: StandardMapping::new(),
            bytes: Vec::new(),
            actions: Vec::new(),
            checked: None,
            said: Vec::new(),
            last_move: 0.0,
            ids: crate::link::controls()
                .into_iter()
                .map(|(id, k)| (k, id))
                .collect(),
        }
    }
}

impl MidiIn {
    fn set_port(&mut self, p: Option<Port>) {
        self.port = p;
        self.woken = false;
        self.checked = None;
    }

    /// Notes `s` to be said, after the moves stop.
    fn moved(&mut self, s: Said, now: f64) {
        self.last_move = now;
        if matches!(s, Said::Text(_)) || !self.said.contains(&s) {
            self.said.push(s);
        }
    }
}

/// The orb-ui keyboard mode as the mapping's.
fn mapping_mode(m: KeyMode) -> midi::KeyMode {
    match m {
        KeyMode::Synth => midi::KeyMode::Synth,
        KeyMode::Patterns => midi::KeyMode::Patterns,
    }
}

/// The row 0..=3 of a pattern section's device.
fn row_of(d: Device) -> Option<usize> {
    midi::ROWS.iter().position(|&r| r == d)
}

/// The words of the keyboard mode, as the Options menu's announcement says them.
pub fn key_mode_text(m: KeyMode) -> &'static str {
    match m {
        KeyMode::Synth => "Program synth from keyboard",
        KeyMode::Patterns => "Select patterns from keyboard",
    }
}

/// The spoken text of a layout control's value: a knob's or fader's in the speech style, a
/// switch's word, a toggle's on or off; `None` for an id the layout does not have.
fn control_text(panel: &Panel, id: &str, speech: names::Speech) -> Option<String> {
    let controls = crate::layout::controls();
    let rank = |k: &str| match k {
        "knob" | "fader" => 0,
        "switch" | "hswitch" | "vswitch" => 1,
        "toggle" | "radio" => 2,
        _ => 3,
    };
    let c = controls
        .iter()
        .filter(|c| c.id == id)
        .min_by_key(|c| rank(&c.kind))?;
    let section = names::section_name(&c.section).unwrap_or("");
    let name = names::name(c)?;
    let value = names::value_text(panel, c, speech)
        .unwrap_or_else(|| if panel.toggle_on(id) { "on" } else { "off" }.to_string());
    // "Delay on: on", not "Delay Delay on: on"
    if name.starts_with(section) {
        return Some(format!("{name}: {value}"));
    }
    Some(
        format!("{section} {name}: {value}")
            .trim_start()
            .to_string(),
    )
}

impl App {
    /// The system's MIDI inputs from now on (the program's: WinMM; tests: a
    /// [`FakeInputs`]).
    pub fn set_midi_inputs(&mut self, inputs: Arc<dyn Inputs>) {
        self.midi.inputs = inputs;
    }

    /// The names of the system's MIDI inputs now.
    pub fn midi_inputs(&self) -> Vec<String> {
        self.midi.inputs.list()
    }

    /// The name of the open port.
    pub fn midi_port(&self) -> Option<&str> {
        self.midi.port.as_ref().map(Port::name)
    }

    /// The start of the program: the saved port opened by its name (a port that cannot be
    /// opened is said on the status line and stays saved, so the next start tries it again).
    pub fn start_midi(&mut self) {
        self.key_mode = self.settings.keyboard_mode;
        let Some(name) = self.settings.midi.port.clone() else {
            return;
        };
        match self.midi.inputs.open(&name) {
            Ok(p) => self.midi.set_port(Some(p)),
            Err(e) => self.set_status(format!("MIDI input {name} cannot be opened: {e}")),
        }
    }

    /// Opens `name` (closing the open port first; `None`: no port). The error when it cannot
    /// be opened.
    pub(crate) fn midi_open(&mut self, name: Option<&str>) -> Result<(), String> {
        self.midi.set_port(None);
        let Some(name) = name else {
            return Ok(());
        };
        let p = self.midi.inputs.open(name)?;
        self.midi.set_port(Some(p));
        Ok(())
    }

    /// One frame of the port: the lost-port check, the bytes through the mapping, the speech.
    pub(crate) fn midi_poll(&mut self, ctx: &egui::Context, now: f64) {
        if let Some(p) = &self.midi.port {
            if !self.midi.woken {
                let c = ctx.clone();
                p.set_waker(move || c.request_repaint());
                self.midi.woken = true;
            }
            let due = self
                .midi
                .checked
                .is_none_or(|t| now - t >= CHECK_EVERY || now < t);
            if due {
                self.midi.checked = Some(now);
                let name = p.name().to_string();
                if !self.midi.inputs.list().contains(&name) {
                    // the bytes it sent before it went are still applied
                    self.midi_apply(now);
                    self.midi.set_port(None);
                    self.set_status(format!("MIDI input {name} was lost"));
                }
            }
            ctx.request_repaint_after(Duration::from_secs_f64(CHECK_EVERY));
        }
        self.midi_apply(now);
        self.midi_speak(ctx, now);
    }

    /// The port's bytes through the mapping, when Remote MIDI Control is on.
    fn midi_apply(&mut self, now: f64) {
        let mut bytes = std::mem::take(&mut self.midi.bytes);
        bytes.clear();
        if let Some(p) = &self.midi.port {
            p.drain(&mut bytes);
        }
        if bytes.is_empty() || !self.settings.midi.remote || self.link.is_none() {
            self.midi.bytes = bytes;
            return;
        }
        let mapping = &mut self.midi.mapping;
        mapping.channel = self.settings.midi.channel;
        mapping.mode = mapping_mode(self.key_mode);
        mapping.focus = self.panel.focus as u8;
        for r in 0..4 {
            mapping.set_bank(r, self.panel.rows[r].bank);
        }
        if let Some(link) = &mut self.link
            && link.caught_up()
        {
            mapping.follow(link.player().snapshot());
        }
        let mut actions = std::mem::take(&mut self.midi.actions);
        actions.clear();
        for t in &bytes {
            mapping.feed(t.time, &t.event, &mut actions);
        }
        self.midi.bytes = bytes;
        let sr = self.screen_reader_mode();
        for a in &actions {
            self.midi_action(a.event, sr, now);
        }
        self.midi.actions = actions;
    }

    /// One action of the mapping: its command to the player, its view change on the panel, and
    /// what is to be said of it.
    fn midi_action(&mut self, a: Action, sr: bool, now: f64) {
        if let Some(c) = a.command()
            && let Some(link) = &mut self.link
        {
            link.send([c]);
        }
        let said = match a {
            Action::DeviceParam { device, ctrl, .. } => match (row_of(device), ctrl) {
                (Some(r), 1) => Some(Said::Pattern(r)),
                _ => self
                    .midi
                    .ids
                    .get(&(device, ctrl))
                    .cloned()
                    .map(Said::Control),
            },
            Action::MixerGlobal { id: 0, .. } => Some(Said::Control("master.fader".into())),
            Action::MixerGlobal { id, value } => {
                // the insert switch that changed: the one turned on, else the one that was on
                let (base, was) = if id == 1 {
                    (2, self.panel.comp_id)
                } else {
                    (1, self.panel.pcf_id)
                };
                let which = if value != 0 { value } else { was };
                let kind = if id == 1 { "comp" } else { "pcf" };
                match which {
                    0 => None,
                    1 if id == 1 => Some(Said::Control("master.comp".into())),
                    w => Some(Said::Control(format!("mixer{}.{kind}", w - base + 1))),
                }
            }
            Action::MixerChannel { channel, field, .. } => {
                let f = ["mute", "level", "pan", "delay", "dist"][field.min(4) as usize];
                Some(Said::Control(format!("mixer{}.{f}", channel + 1)))
            }
            Action::Shuffle(_) => Some(Said::Control("transport.shuffle".into())),
            Action::Play | Action::Stop => Some(Said::Playing),
            Action::Record(_) => Some(Said::Recording),
            Action::Locate(_) => Some(Said::Position),
            Action::Bank { row, bank } => {
                let r = (row as usize).min(3);
                self.panel.rows[r].bank = bank.min(3);
                Some(Said::Bank(r))
            }
            Action::Focus(r) => {
                self.panel.focus = (r as usize).min(3);
                Some(Said::Focus)
            }
            Action::Instrument { device, index } => {
                let is808 = device == Device::Tr808;
                self.panel
                    .select_instrument(is808, (index as usize).min(11));
                Some(Said::Instrument(is808))
            }
            Action::KeyMode(m) => {
                let m = match m {
                    midi::KeyMode::Synth => KeyMode::Synth,
                    midi::KeyMode::Patterns => KeyMode::Patterns,
                };
                self.key_mode = m;
                self.settings.set_keyboard_mode(m);
                if let Err(e) = self.settings.save() {
                    self.fail(e);
                }
                Some(Said::KeyMode)
            }
            Action::Program(p) => self.midi_program(p, now),
        };
        if sr && let Some(s) = said {
            self.midi.moved(s, now);
        }
    }

    /// A Program Synth note: the panel's own button or step, as a press of it does.
    fn midi_program(&mut self, p: Program, now: f64) -> Option<Said> {
        let panel = &mut self.panel;
        match p {
            Program::Synth303 { synth, button } => {
                let id = format!("tb303_{}.{button}", synth + 1);
                let before = step303::Before::of(panel);
                panel.press(&id, now);
                let row = announce::row_name(synth as usize);
                step303::press_effect(&before, panel, &id, None)
                    .map(|t| Said::Text(format!("{row} {t}")))
            }
            Program::Step { device, step } => {
                let is808 = device == Device::Tr808;
                let step = (step as usize).min(15);
                if is808 {
                    let on = !panel.steps808[panel.inst808][step];
                    panel.set_step808(step, on);
                } else {
                    let v = panel.step909_new_value(step, Default::default());
                    panel.set_step909(step, v);
                }
                let i = grid::selected(panel, is808);
                let row = announce::row_name(if is808 { 2 } else { 3 });
                Some(Said::Text(format!(
                    "{row} {}",
                    grid::cell_text(panel, is808, i, step)
                )))
            }
            Program::Instrument { device, index } => {
                let is808 = device == Device::Tr808;
                panel.select_instrument(is808, (index as usize).min(11));
                Some(Said::Instrument(is808))
            }
            Program::Flam => {
                panel.press("tr909.flam_button", now);
                Some(Said::Control("tr909.flam_button".into()))
            }
        }
    }

    /// Says what moved, once the moves have stopped for [`SPEAK_AFTER`].
    fn midi_speak(&mut self, ctx: &egui::Context, now: f64) {
        if self.midi.said.is_empty() {
            return;
        }
        let wait = SPEAK_AFTER - (now - self.midi.last_move);
        if wait > 0.0 {
            ctx.request_repaint_after(Duration::from_secs_f64(wait));
            return;
        }
        let focused = ctx.memory(|m| m.focused());
        let said = std::mem::take(&mut self.midi.said);
        let texts: Vec<String> = said
            .iter()
            .filter_map(|s| self.said_text(s, focused))
            .collect();
        if !texts.is_empty() {
            self.announce(texts.join(". "));
        }
    }

    /// The words of one moved thing now; `None` for a control that has egui's focus.
    fn said_text(&self, s: &Said, focused: Option<egui::Id>) -> Option<String> {
        let p = &self.panel;
        let on_off = |b: bool| if b { "on" } else { "off" };
        Some(match s {
            Said::Control(id) => {
                let has_focus = ["knob", "fader", "switch", "hswitch", "vswitch", "toggle"]
                    .iter()
                    .any(|k| focused == Some(hit_id_of(k, id)));
                if has_focus {
                    return None;
                }
                control_text(p, id, self.speech())?
            }
            Said::Pattern(r) => format!(
                "{} pattern {}",
                announce::row_name(*r),
                names::pattern_text(p.rows[*r].pattern)
            ),
            Said::Bank(r) => format!(
                "{} bank {}",
                announce::row_name(*r),
                char::from(b'A' + p.rows[*r].bank.min(3))
            ),
            Said::Focus => format!("Row focus: {}", announce::row_name(p.focus)),
            Said::Instrument(is808) => {
                let r = if *is808 { 2 } else { 3 };
                let i = grid::selected(p, *is808);
                format!(
                    "{} instrument {}",
                    announce::row_name(r),
                    grid::instrument_name(p, *is808, i)
                )
            }
            Said::KeyMode => key_mode_text(self.key_mode).to_string(),
            Said::Playing => if p.transport.playing {
                "Playing"
            } else {
                "Stopped"
            }
            .to_string(),
            Said::Recording => format!("Recording {}", on_off(p.transport.recording)),
            Said::Position => format!("Bar {}", p.display("transport.bar")?),
            Said::Text(t) => t.clone(),
        })
    }
}
