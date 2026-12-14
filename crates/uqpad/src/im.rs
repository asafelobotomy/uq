//! The input method side: uqpad registers as the seat's input method (input-method-unstable-v2) so
//! the compositor tells it when an app's text field takes or loses the keyboard (text-input-v3:
//! GTK 4, Qt 6, Chromium with Wayland IME, Firefox). It never types through it and never grabs
//! the keyboard, so keys go to the app as before; it only watches, so the shell can bring the
//! on-screen keyboard up while someone is on a controller (or always, by choice).
//!
//! Only one input method can hold a seat. When fcitx5, IBus or another one is already running
//! uqpad doesn't register, and when the compositor says another holds it (`unavailable`) it
//! steps back for good.

use std::os::fd::{AsFd, AsRawFd, RawFd};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2 as Manager,
    zwp_input_method_v2::{self, ZwpInputMethodV2 as InputMethod},
};

/// A text field took or lost the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// On, with its text-input-v3 content purpose (8 = password, 13 = terminal ...).
    On {
        purpose: u32,
    },
    Off,
}

#[derive(Default)]
struct State {
    seat: Option<wl_seat::WlSeat>,
    manager: Option<Manager>,
    /// What the compositor has said since the last `done`.
    pending_active: Option<bool>,
    pending_purpose: u32,
    active: bool,
    purpose: u32,
    unavailable: bool,
    changes: Vec<Field>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for State {
    fn event(
        s: &mut Self,
        reg: &wl_registry::WlRegistry,
        ev: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name, interface, ..
        } = ev
        {
            match interface.as_str() {
                "wl_seat" if s.seat.is_none() => s.seat = Some(reg.bind(name, 1, qh, ())),
                "zwp_input_method_manager_v2" => s.manager = Some(reg.bind(name, 1, qh, ())),
                _ => {}
            }
        }
    }
}
delegate_noop!(State: ignore wl_seat::WlSeat);
delegate_noop!(State: Manager);

impl Dispatch<InputMethod, ()> for State {
    fn event(
        s: &mut Self,
        _: &InputMethod,
        ev: zwp_input_method_v2::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        s.apply(ev);
    }
}

impl State {
    /// One event; state only counts once `done` arrives (the protocol's double-buffering).
    fn apply(&mut self, ev: zwp_input_method_v2::Event) {
        use zwp_input_method_v2::Event as E;
        match ev {
            E::Activate => {
                self.pending_active = Some(true);
                self.pending_purpose = 0;
            }
            E::Deactivate => self.pending_active = Some(false),
            E::ContentType { purpose, .. } => {
                self.pending_purpose = purpose.into();
            }
            E::Done => {
                let active = self.pending_active.take().unwrap_or(self.active);
                let purpose = if active { self.pending_purpose } else { 0 };
                if active != self.active || (active && purpose != self.purpose) {
                    self.changes.push(if active {
                        Field::On { purpose }
                    } else {
                        Field::Off
                    });
                }
                self.active = active;
                self.purpose = purpose;
            }
            E::Unavailable => {
                if self.active {
                    self.changes.push(Field::Off);
                }
                self.active = false;
                self.unavailable = true;
            }
            _ => {}
        }
    }
}

/// uqpad as the seat's input method.
pub struct Watch {
    conn: Connection,
    queue: EventQueue<State>,
    state: State,
    im: Option<InputMethod>,
}

impl Watch {
    /// None when the compositor has no input-method-v2, or there is no seat.
    pub fn connect() -> Option<Watch> {
        let conn = Connection::connect_to_env().ok()?;
        let mut queue = conn.new_event_queue();
        let qh = queue.handle();
        conn.display().get_registry(&qh, ());
        let mut state = State::default();
        queue.roundtrip(&mut state).ok()?;
        let (Some(manager), Some(seat)) = (state.manager.as_ref(), state.seat.as_ref()) else {
            return None;
        };
        let im = manager.get_input_method(seat, &qh, ());
        queue.roundtrip(&mut state).ok()?;
        if state.unavailable {
            tracing::info!(
                "another input method holds the keyboard: no automatic on-screen keyboard"
            );
            im.destroy();
            return None;
        }
        Some(Watch {
            conn,
            queue,
            state,
            im: Some(im),
        })
    }

    pub fn fd(&self) -> RawFd {
        self.conn.as_fd().as_raw_fd()
    }

    /// Read what the compositor sent. None: the connection is gone (stop watching).
    pub fn read(&mut self) -> Option<Vec<Field>> {
        if let Some(guard) = self.queue.prepare_read() {
            guard.read().ok()?;
        }
        self.queue.dispatch_pending(&mut self.state).ok()?;
        self.conn.flush().ok()?;
        if self.state.unavailable
            && let Some(im) = self.im.take()
        {
            tracing::info!(
                "another input method took the keyboard: no automatic on-screen keyboard"
            );
            im.destroy();
            let _ = self.conn.flush();
        }
        Some(std::mem::take(&mut self.state.changes))
    }

    /// Still registered (not displaced by another input method).
    pub fn alive(&self) -> bool {
        self.im.is_some()
    }
}

/// An input method someone runs on purpose (fcitx5, IBus, kime ...): uqpad leaves the seat to it.
pub fn other_running() -> bool {
    const NAMES: [&str; 5] = ["fcitx5", "fcitx", "ibus-daemon", "kime", "maliit-server"];
    let Ok(dir) = std::fs::read_dir("/proc") else {
        return false;
    };
    dir.flatten().any(|e| {
        std::fs::read_to_string(e.path().join("comm")).is_ok_and(|c| NAMES.contains(&c.trim()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use zwp_input_method_v2::Event as E;

    #[test]
    fn a_field_counts_once_done_arrives() {
        let mut s = State::default();
        s.apply(E::Activate);
        assert!(s.changes.is_empty(), "nothing until done");
        s.apply(E::Done);
        assert_eq!(s.changes, vec![Field::On { purpose: 0 }]);
        s.changes.clear();
        s.apply(E::Done);
        assert!(
            s.changes.is_empty(),
            "a done with nothing new changes nothing"
        );
        s.apply(E::Deactivate);
        s.apply(E::Done);
        assert_eq!(s.changes, vec![Field::Off]);
    }

    #[test]
    fn moving_between_fields_keeps_it_on() {
        let mut s = State::default();
        s.apply(E::Activate);
        s.apply(E::Done);
        s.changes.clear();
        // Focus goes from one field to another: deactivate then activate before one done.
        s.apply(E::Deactivate);
        s.apply(E::Activate);
        s.apply(E::Done);
        assert!(s.changes.is_empty());
    }

    #[test]
    fn another_input_method_turns_it_off() {
        let mut s = State::default();
        s.apply(E::Activate);
        s.apply(E::Done);
        s.changes.clear();
        s.apply(E::Unavailable);
        assert_eq!(s.changes, vec![Field::Off]);
        assert!(s.unavailable);
    }
}
