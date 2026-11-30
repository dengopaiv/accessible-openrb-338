//! Options > MIDI... (the fork's task-261): the window of the MIDI input, the original's MIDI
//! preferences (`docs/midi.md` section 2) that orb has: the input port, the remote channel,
//! Remote MIDI Control on or off, and the keyboard mode (the Options menu's, one setting with
//! it). Quick Mapping and Sync to MIDI Clock are not here yet: they need the original's code
//! read in IDA (the fork's TASK-263, which waits for IDA on this PC).
//!
//! A change applies at once and is saved ([`App::midi_choose`]). Screen reader mode: the window
//! is read as Options > Audio Output (task-234, task-248): named combo boxes whose description
//! says Alt+Down opens the list, Escape on an open list closes it and keeps the focus on the box,
//! one announcement per change; Remote MIDI Control is a check box, whose state the screen
//! reader says itself.

use egui::{self, Context, Key, Modifiers, RichText};

use crate::a11y::window as win;
use crate::app::{App, Win, focus_into_window};
use crate::audio_window::{ComboSpec, ListNav, audio_combo};
use crate::keys::KeyMode;
use crate::layout::DIALOG_MARGIN;
use crate::palette::INK_DIM;
use crate::settings::MidiChoice;

/// The Port list's entry for no input.
pub const NO_PORT: &str = "None";

/// The keyboard modes in the Keyboard mode list's order, with their entries.
const MODES: [(KeyMode, &str); 2] = [
    (KeyMode::Patterns, "Select Patterns"),
    (KeyMode::Synth, "Program Synth"),
];

/// What the window knows: the inputs (read when it opens and when the Port list opens, never
/// on every frame) and the highlight of the open list.
#[derive(Default)]
pub struct MidiUi {
    ports: Vec<String>,
    nav: ListNav,
}

/// What a pick in the window changes.
enum Pick {
    Port(Option<String>),
    Channel(u8),
    Remote(bool),
    Mode(KeyMode),
}

/// The id of the window of an open (`App::midi_serial`).
pub fn midi_window_id(serial: u32) -> egui::Id {
    egui::Id::unique(("orb_midi_window", serial))
}

/// What is said after a change from `old` to `new`: "Port: NAME" (or "Port: None") and
/// "Channel: 2"; `None` when neither changed (Remote MIDI Control is a check box: the screen
/// reader says its state).
pub fn change_text(old: &MidiChoice, new: &MidiChoice) -> Option<String> {
    let mut v = Vec::new();
    if old.port != new.port {
        v.push(format!("Port: {}", new.port.as_deref().unwrap_or(NO_PORT)));
    }
    if old.channel != new.channel {
        v.push(format!("Channel: {}", new.channel + 1));
    }
    (!v.is_empty()).then(|| v.join(". "))
}

impl App {
    /// Options > MIDI...
    pub fn show_midi(&mut self) {
        if !self.midi_open {
            self.midi_serial += 1;
            self.midi_ui.ports = self.midi_inputs();
        } else {
            self.raise_window(self.midi_id());
        }
        self.midi_open = true;
    }

    /// The id of the window now (for tests).
    pub fn midi_id(&self) -> egui::Id {
        midi_window_id(self.midi_serial)
    }

    /// Whether the window is open.
    pub fn midi_is_open(&self) -> bool {
        self.midi_open
    }

    /// Applies `new` at once: a new port is opened (the old one closed), the choice saved, the
    /// change said. A port that cannot be opened is said on the status line and the choice
    /// keeps no port. The port is opened only when it changes: a lost port is opened again only
    /// by choosing it in the Port list ([`App::midi_choose_port`]).
    pub fn midi_choose(&mut self, new: MidiChoice) {
        let reopen = new.port != self.settings.midi.port;
        self.midi_apply_choice(new, reopen);
    }

    /// The user chose `port` in the Port list: it is opened, also when it is the saved one that
    /// was lost or could not be opened.
    pub fn midi_choose_port(&mut self, port: Option<String>) {
        let new = MidiChoice {
            port,
            ..self.settings.midi.clone()
        };
        self.midi_apply_choice(new, true);
    }

    fn midi_apply_choice(&mut self, new: MidiChoice, reopen: bool) {
        let old = self.settings.midi.clone();
        let mut new = new;
        let mut failed = None;
        if reopen && let Err(e) = self.midi_open(new.port.as_deref()) {
            failed = new
                .port
                .take()
                .map(|n| format!("MIDI input {n} cannot be opened: {e}"));
        }
        // a port opened again is said as a change too
        let again = reopen && new.port.is_some() && new.port == old.port;
        let said = if again {
            Some(format!("Port: {}", new.port.as_deref().unwrap_or(NO_PORT)))
        } else {
            change_text(&old, &new)
        };
        self.settings.set_midi(new);
        if let Err(e) = self.settings.save() {
            self.fail(e);
        }
        match failed {
            Some(f) => self.set_status(f),
            None => {
                if let Some(t) = said {
                    self.announce(t);
                }
            }
        }
    }

    /// The keyboard mode chosen in the window: the Options menu's, announced and saved.
    pub fn midi_choose_mode(&mut self, m: KeyMode) {
        self.set_key_mode(m);
    }

    /// Draws the window when it is open. Escape and the close button close it.
    pub fn midi_ui(&mut self, ctx: &Context) {
        if !self.midi_open {
            return;
        }
        let sr = self.screen_reader_mode();
        let list_open = sr && egui::Popup::is_any_open(ctx);
        if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.midi_open = false;
            return;
        }
        let due = self.window_focus_due(Win::Midi);
        let id = midi_window_id(self.midi_serial);
        let mut open = true;
        let mut pick: Option<Pick> = None;
        let mut refresh = false;
        let choice = self.settings.midi.clone();
        let open_port = self.midi_port().map(str::to_string);
        let mode = self.key_mode;
        let ports = self.midi_ui.ports.clone();
        let mut nav = std::mem::take(&mut self.midi_ui.nav);
        let screen = ctx.content_rect();
        egui::Window::new("MIDI")
            .id(id)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(screen.center())
            .max_width(screen.width() - 2.0 * DIALOG_MARGIN)
            .show(ctx, |ui| {
                focus_into_window(ui, due);
                win::window(ui, sr, id, "MIDI");
                egui::Grid::new("midi_settings")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        // Port: None, then the system's inputs
                        ui.label("Port");
                        let missing = choice.port.as_ref().is_some_and(|p| !ports.contains(p));
                        // a saved port that is not open (lost, or refused at the start) is
                        // not selected, so choosing it opens it again
                        let is_open = choice.port.is_some() && open_port == choice.port;
                        let text = match &choice.port {
                            None => NO_PORT.to_string(),
                            Some(p) if missing => format!("{p} (not connected)"),
                            Some(p) if !is_open => format!("{p} (not open)"),
                            Some(p) => p.clone(),
                        };
                        let mut labels = vec![NO_PORT.to_string()];
                        labels.extend(ports.iter().cloned());
                        let selected = match &choice.port {
                            None => Some(0),
                            Some(_) if !is_open => None,
                            Some(p) => ports.iter().position(|x| x == p).map(|i| i + 1),
                        };
                        let spec = ComboSpec {
                            salt: "midi_port",
                            name: "Port",
                            text,
                            labels,
                            selected,
                        };
                        let out = audio_combo(ui, sr, &mut nav, &spec, &|i| {
                            Some(Pick::Port(i.checked_sub(1).map(|p| ports[p].clone())))
                        });
                        pick = out.chosen.or(pick.take());
                        refresh |= out.opened;
                        ui.end_row();
                        // Channel 1..16
                        ui.label("Channel");
                        let spec = ComboSpec {
                            salt: "midi_channel",
                            name: "Channel",
                            text: (choice.channel + 1).to_string(),
                            labels: (1..=16).map(|c: u8| c.to_string()).collect(),
                            selected: Some(choice.channel.min(15) as usize),
                        };
                        let out =
                            audio_combo(ui, sr, &mut nav, &spec, &|i| Some(Pick::Channel(i as u8)));
                        pick = out.chosen.or(pick.take());
                        ui.end_row();
                        // Remote MIDI Control
                        ui.label("");
                        let mut remote = choice.remote;
                        if ui.checkbox(&mut remote, "Remote MIDI Control").changed() {
                            pick = Some(Pick::Remote(remote));
                        }
                        ui.end_row();
                        // Keyboard mode (the Options menu's)
                        ui.label("Keyboard mode");
                        let spec = ComboSpec {
                            salt: "midi_mode",
                            name: "Keyboard mode",
                            text: MODES
                                .iter()
                                .find(|(m, _)| *m == mode)
                                .map_or("", |(_, t)| t)
                                .to_string(),
                            labels: MODES.iter().map(|(_, t)| t.to_string()).collect(),
                            selected: MODES.iter().position(|(m, _)| *m == mode),
                        };
                        let out =
                            audio_combo(ui, sr, &mut nav, &spec, &|i| Some(Pick::Mode(MODES[i].0)));
                        pick = out.chosen.or(pick.take());
                        ui.end_row();
                    });
                ui.add_space(6.0);
                win::line(
                    ui,
                    sr,
                    RichText::new(
                        "Remote MIDI Control uses the Standard Mapping on the channel above. \
                         Quick Mapping and Sync to MIDI Clock are not available yet.",
                    )
                    .color(INK_DIM),
                    true,
                    None,
                );
            });
        self.midi_ui.nav = nav;
        if !open {
            self.midi_open = false;
        }
        if refresh {
            self.midi_ui.ports = self.midi_inputs();
        }
        match pick {
            Some(Pick::Port(p)) => self.midi_choose_port(p),
            Some(Pick::Channel(c)) => self.midi_choose(MidiChoice {
                channel: c,
                ..choice
            }),
            Some(Pick::Remote(r)) => self.midi_choose(MidiChoice {
                remote: r,
                ..choice
            }),
            Some(Pick::Mode(m)) if m != mode => self.midi_choose_mode(m),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_says_the_port_and_the_channel() {
        let old = MidiChoice::default();
        assert_eq!(change_text(&old, &old), None);
        let port = MidiChoice {
            port: Some("Keys".into()),
            ..old.clone()
        };
        assert_eq!(change_text(&old, &port).as_deref(), Some("Port: Keys"));
        assert_eq!(change_text(&port, &old).as_deref(), Some("Port: None"));
        let ch = MidiChoice {
            channel: 9,
            ..old.clone()
        };
        assert_eq!(change_text(&old, &ch).as_deref(), Some("Channel: 10"));
        // Remote MIDI Control is a check box: not said by the app
        let remote = MidiChoice {
            remote: true,
            ..old.clone()
        };
        assert_eq!(change_text(&old, &remote), None);
        assert_eq!(
            crate::midi_input::key_mode_text(KeyMode::Synth),
            "Program synth from keyboard"
        );
    }
}
