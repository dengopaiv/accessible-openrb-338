//! The app's MIDI 1.0 input port (task-261): the original's one MIDI input (`docs/midi.md`
//! sections 1 and 3), on Windows through WinMM, the API every
//! MIDI 1.0 driver and Windows' MIDI 2.0 service offer to a MIDI 1.0 program. It is the app's and
//! not orb-player's: its queue is a mutex, and orb-player's sources hold no lock
//! (`crates/orb-player/tests/no_alloc.rs`).
//!
//! A [`Port`] is opened by its name in the system's list ([`Inputs::list`]); its callback puts
//! each message's bytes, with WinMM's time stamp in milliseconds, in a queue that the UI drains
//! ([`Port::drain`]) and feeds to [`orb_player::midi`]. A waker ([`Port::set_waker`]) asks the UI
//! for a frame when bytes arrive, so a MIDI move shows while nothing else repaints.
//!
//! WinMM does not tell a program that a port went away (a USB controller unplugged): the port
//! simply stops sending. The caller looks at the list once a second and takes a port the list no
//! longer names as lost.
//!
//! The seam: [`FakeInputs`] lists names the test sets and opens ports whose bytes a [`Feeder`]
//! pushes as the callback does, so tests drive the whole path without a device.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use orb_player::midi::Timed;

/// What wakes the UI when bytes arrive (the app's: a repaint request).
type Waker = Box<dyn Fn() + Send + Sync>;

/// The queue the callback fills and the UI drains.
#[derive(Default)]
struct Shared {
    queue: Mutex<Vec<Timed<Vec<u8>>>>,
    waker: Mutex<Option<Waker>>,
}

impl Shared {
    fn push(&self, time: u64, bytes: &[u8]) {
        if let Ok(mut q) = self.queue.lock() {
            q.push(Timed {
                time,
                event: bytes.to_vec(),
            });
        }
        if let Ok(w) = self.waker.lock()
            && let Some(w) = w.as_ref()
        {
            w();
        }
    }
}

/// An open MIDI input port. Dropping it closes the port.
pub struct Port {
    name: String,
    shared: Arc<Shared>,
    #[cfg(windows)]
    handle: Option<winmm::Handle>,
}

impl Port {
    /// The port's name, as the system lists it.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Calls `waker` (from the driver's thread) whenever bytes arrive.
    pub fn set_waker(&self, waker: impl Fn() + Send + Sync + 'static) {
        if let Ok(mut w) = self.shared.waker.lock() {
            *w = Some(Box::new(waker));
        }
    }

    /// Moves the bytes received since the last call to `out`, in arrival order, each message
    /// with its time stamp (milliseconds since the port opened).
    pub fn drain(&self, out: &mut Vec<Timed<Vec<u8>>>) {
        if let Ok(mut q) = self.shared.queue.lock() {
            out.append(&mut q);
        }
    }

    /// A port that no device feeds, and the [`Feeder`] that feeds it.
    pub fn for_test(name: &str) -> (Port, Feeder) {
        let shared = Arc::new(Shared::default());
        let port = Port {
            name: name.to_string(),
            shared: shared.clone(),
            #[cfg(windows)]
            handle: None,
        };
        (port, Feeder(shared))
    }
}

impl Drop for Port {
    fn drop(&mut self) {
        #[cfg(windows)]
        if let Some(h) = self.handle.take() {
            winmm::close(h);
        }
    }
}

/// Pushes bytes into a test port as a device's driver would.
#[derive(Clone)]
pub struct Feeder(Arc<Shared>);

impl Feeder {
    /// One message (or any bytes) at `time` milliseconds.
    pub fn send(&self, time: u64, bytes: &[u8]) {
        self.0.push(time, bytes);
    }
}

/// The system's MIDI inputs: their names and opening one.
pub trait Inputs: Send + Sync {
    /// The names of the inputs, in the system's order.
    fn list(&self) -> Vec<String>;
    /// Opens the first input named `name`.
    fn open(&self, name: &str) -> Result<Port, String>;
}

/// The inputs of WinMM (none off Windows).
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemInputs;

impl Inputs for SystemInputs {
    fn list(&self) -> Vec<String> {
        #[cfg(windows)]
        {
            winmm::list().into_iter().map(|(_, n)| n).collect()
        }
        #[cfg(not(windows))]
        {
            Vec::new()
        }
    }

    fn open(&self, name: &str) -> Result<Port, String> {
        // the name's WinMM device id, read now: an id is the device's place among all the
        // devices, also those whose capabilities could not be read, and it can change when a
        // device comes or goes
        #[cfg(windows)]
        let found = winmm::list().into_iter().find(|(_, n)| n == name);
        #[cfg(not(windows))]
        let found: Option<(u32, String)> = None;
        let Some((id, _)) = found else {
            return Err("it is not connected".into());
        };
        #[cfg(windows)]
        {
            let shared = Arc::new(Shared::default());
            let handle = winmm::open(id, shared.clone())?;
            Ok(Port {
                name: name.to_string(),
                shared,
                handle: Some(handle),
            })
        }
        #[cfg(not(windows))]
        {
            let _ = id;
            Err("MIDI input is Windows only".into())
        }
    }
}

/// The test seam: the names a test sets, and ports fed by [`Feeder`]s.
#[derive(Default)]
pub struct FakeInputs {
    names: Mutex<Vec<String>>,
    feeders: Mutex<HashMap<String, Feeder>>,
    /// The names that refuse to open.
    refused: Mutex<Vec<String>>,
}

impl FakeInputs {
    pub fn new(names: &[&str]) -> Arc<FakeInputs> {
        let f = FakeInputs::default();
        f.set_names(names);
        Arc::new(f)
    }

    /// The list from now on (a name left out is a port unplugged).
    pub fn set_names(&self, names: &[&str]) {
        if let Ok(mut n) = self.names.lock() {
            *n = names.iter().map(|s| s.to_string()).collect();
        }
    }

    /// `name` refuses to open from now on.
    pub fn refuse(&self, name: &str) {
        if let Ok(mut r) = self.refused.lock() {
            r.push(name.to_string());
        }
    }

    /// The feeder of the port last opened as `name`.
    pub fn feeder(&self, name: &str) -> Option<Feeder> {
        self.feeders.lock().ok()?.get(name).cloned()
    }
}

impl Inputs for FakeInputs {
    fn list(&self) -> Vec<String> {
        self.names.lock().map(|n| n.clone()).unwrap_or_default()
    }

    fn open(&self, name: &str) -> Result<Port, String> {
        if !self.list().iter().any(|n| n == name) {
            return Err("it is not connected".into());
        }
        if self
            .refused
            .lock()
            .is_ok_and(|r| r.iter().any(|n| n == name))
        {
            return Err("it is in use by another program".into());
        }
        let (port, feeder) = Port::for_test(name);
        if let Ok(mut f) = self.feeders.lock() {
            f.insert(name.to_string(), feeder);
        }
        Ok(port)
    }
}

/// The bytes of a WinMM short message (`MIM_DATA`'s `dwParam1`: the status in the low byte,
/// then the data bytes): as many as the status takes.
pub fn short_message_bytes(packed: u32) -> Vec<u8> {
    let b = packed.to_le_bytes();
    let n = 1 + orb_player::midi::data_len(b[0]);
    b[..n].to_vec()
}

#[cfg(windows)]
mod winmm {
    //! The few WinMM calls the port needs (`mmeapi.h`), declared here as the app declares its
    //! other system calls.
    use std::ffi::c_void;
    use std::sync::Arc;

    use super::Shared;

    #[repr(C)]
    struct MidiInCapsW {
        mid: u16,
        pid: u16,
        driver_version: u32,
        name: [u16; 32],
        support: u32,
    }

    #[link(name = "winmm")]
    unsafe extern "system" {
        fn midiInGetNumDevs() -> u32;
        fn midiInGetDevCapsW(id: usize, caps: *mut MidiInCapsW, size: u32) -> u32;
        fn midiInOpen(
            handle: *mut *mut c_void,
            id: u32,
            callback: usize,
            instance: usize,
            flags: u32,
        ) -> u32;
        fn midiInStart(handle: *mut c_void) -> u32;
        fn midiInStop(handle: *mut c_void) -> u32;
        fn midiInReset(handle: *mut c_void) -> u32;
        fn midiInClose(handle: *mut c_void) -> u32;
    }

    const CALLBACK_FUNCTION: u32 = 0x0003_0000;
    /// `MIM_DATA`: a short message, `dwParam1` the packed bytes, `dwParam2` the time in ms.
    const MIM_DATA: u32 = 0x3C3;

    /// An open input and the queue its callback holds a reference to.
    pub struct Handle {
        raw: *mut c_void,
        shared: *const Shared,
    }

    // the handle is used only to stop and close the input, which WinMM allows from any thread
    unsafe impl Send for Handle {}

    /// The inputs whose capabilities can be read: each with its WinMM device id (its place
    /// among all the devices, the id `midiInOpen` takes) and its name.
    pub fn list() -> Vec<(u32, String)> {
        // SAFETY: plain WinMM queries into a local struct of the size passed
        unsafe {
            (0..midiInGetNumDevs())
                .filter_map(|i| {
                    let mut caps: MidiInCapsW = std::mem::zeroed();
                    let size = std::mem::size_of::<MidiInCapsW>() as u32;
                    (midiInGetDevCapsW(i as usize, &mut caps, size) == 0).then(|| {
                        let end = caps.name.iter().position(|&c| c == 0).unwrap_or(32);
                        (i, String::from_utf16_lossy(&caps.name[..end]))
                    })
                })
                .collect()
        }
    }

    unsafe extern "system" fn callback(
        _handle: *mut c_void,
        msg: u32,
        instance: usize,
        param1: usize,
        param2: usize,
    ) {
        if msg == MIM_DATA && instance != 0 {
            // SAFETY: `instance` is the `Arc<Shared>` given to midiInOpen, alive until after
            // midiInClose returns (`close`)
            let shared = unsafe { &*(instance as *const Shared) };
            // a panic must not unwind into the driver's thread (undefined behavior across the
            // system's frames): the message is dropped instead
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let bytes = super::short_message_bytes(param1 as u32);
                shared.push(param2 as u64, &bytes);
            }));
        }
    }

    pub fn open(index: u32, shared: Arc<Shared>) -> Result<Handle, String> {
        let instance = Arc::into_raw(shared);
        let mut raw: *mut c_void = std::ptr::null_mut();
        // SAFETY: the callback has WinMM's signature; `instance` stays valid until `close`
        let err = unsafe {
            midiInOpen(
                &mut raw,
                index,
                callback as *const () as usize,
                instance as usize,
                CALLBACK_FUNCTION,
            )
        };
        if err != 0 {
            // SAFETY: not handed to WinMM: taken back
            drop(unsafe { Arc::from_raw(instance) });
            return Err(open_error(err));
        }
        // SAFETY: an input just opened
        let err = unsafe { midiInStart(raw) };
        let h = Handle {
            raw,
            shared: instance,
        };
        if err != 0 {
            close(h);
            return Err(open_error(err));
        }
        Ok(h)
    }

    pub fn close(h: Handle) {
        // SAFETY: an open input; after midiInClose no callback runs, so the queue's reference
        // can go
        unsafe {
            midiInStop(h.raw);
            midiInReset(h.raw);
            midiInClose(h.raw);
            drop(Arc::from_raw(h.shared));
        }
    }

    /// The reasons WinMM gives for a refused open (`mmsystem.h`).
    fn open_error(err: u32) -> String {
        match err {
            4 => "it is in use by another program".into(),
            2 | 6 => "it is not connected".into(),
            7 => "out of memory".into(),
            e => format!("WinMM error {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_message_has_the_bytes_its_status_takes() {
        assert_eq!(short_message_bytes(0x0064_19B0), [0xB0, 0x19, 0x64]);
        assert_eq!(short_message_bytes(0x0000_05C3), [0xC3, 0x05]);
        assert_eq!(short_message_bytes(0x0000_00F8), [0xF8]);
        assert_eq!(short_message_bytes(0x0000_00FA), [0xFA]);
        assert_eq!(short_message_bytes(0x0000_20F3), [0xF3, 0x20]);
        assert_eq!(short_message_bytes(0x0010_20F2), [0xF2, 0x20, 0x10]);
    }

    #[test]
    fn a_test_port_hands_on_what_is_fed_in_order_and_wakes() {
        use std::sync::atomic::{AtomicU32, Ordering};
        let inputs = FakeInputs::new(&["Keys", "Pads"]);
        assert_eq!(inputs.list(), ["Keys", "Pads"]);
        assert!(inputs.open("Other").is_err());
        let port = inputs.open("Pads").unwrap();
        assert_eq!(port.name(), "Pads");
        let woken = Arc::new(AtomicU32::new(0));
        let w = woken.clone();
        port.set_waker(move || {
            w.fetch_add(1, Ordering::Relaxed);
        });
        let f = inputs.feeder("Pads").unwrap();
        f.send(5, &[0xB0, 7, 100]);
        f.send(9, &[0xF8]);
        assert_eq!(woken.load(Ordering::Relaxed), 2);
        let mut out = vec![];
        port.drain(&mut out);
        assert_eq!(out.len(), 2);
        assert_eq!(
            (out[0].time, out[0].event.as_slice()),
            (5, &[0xB0, 7, 100][..])
        );
        assert_eq!((out[1].time, out[1].event.as_slice()), (9, &[0xF8][..]));
        out.clear();
        port.drain(&mut out);
        assert!(out.is_empty());
        // unplugged: the list no longer names it
        inputs.set_names(&["Keys"]);
        assert!(!inputs.list().iter().any(|n| n == port.name()));
        inputs.refuse("Keys");
        assert!(inputs.open("Keys").is_err());
    }

    /// The system's list can be read on any machine (a machine without MIDI inputs lists none).
    #[test]
    fn the_system_list_can_be_read() {
        let names = SystemInputs.list();
        assert!(names.iter().all(|n| n.len() <= 32 * 3));
    }
}
