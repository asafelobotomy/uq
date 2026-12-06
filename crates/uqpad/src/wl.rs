//! The Wayland side: a virtual keyboard and a virtual pointer. Neither needs a window, focus or
//! /dev/uinput; Hyprland and the wlroots compositors have both protocols.

use crate::keymap::{ExtraKeys, UsKeymap};
use crate::map::Mouse;
use std::io::{self, Seek, Write};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, RawFd};
use std::time::Instant;
use wayland_client::protocol::{wl_pointer, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1 as KeyboardManager,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1 as Keyboard,
};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1 as PointerManager,
    zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1 as Pointer,
};

/// What the daemon sends keys and clicks to. The real one is [`Wayland`]; tests record instead.
pub trait Sink {
    /// Press or release a key by xkb name, with [`mods`](crate::map::mods) held around it.
    fn key(&mut self, key: &str, mods: u8, down: bool);
    /// Type text, any characters.
    fn text(&mut self, text: &str);
    fn click(&mut self, button: Mouse, down: bool);
    fn motion(&mut self, dx: f64, dy: f64);
    /// Put the pointer at x,y of a layout `w` by `h` pixels.
    fn motion_to(&mut self, x: u32, y: u32, w: u32, h: u32);
    fn scroll(&mut self, dx: f64, dy: f64);
    fn wheel(&mut self, notches: i32);
    /// Let go of every key and button still down.
    fn release_all(&mut self);
}

#[derive(Default)]
struct Globals {
    seat: Option<wl_seat::WlSeat>,
    keyboards: Option<KeyboardManager>,
    pointers: Option<PointerManager>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for Globals {
    fn event(
        g: &mut Self,
        reg: &wl_registry::WlRegistry,
        ev: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = ev
        {
            match interface.as_str() {
                "wl_seat" if g.seat.is_none() => g.seat = Some(reg.bind(name, 1, qh, ())),
                "zwp_virtual_keyboard_manager_v1" => g.keyboards = Some(reg.bind(name, 1, qh, ())),
                "zwlr_virtual_pointer_manager_v1" => {
                    g.pointers = Some(reg.bind(name, version.min(2), qh, ()))
                }
                _ => {}
            }
        }
    }
}
delegate_noop!(Globals: ignore wl_seat::WlSeat);
delegate_noop!(Globals: KeyboardManager);
delegate_noop!(Globals: PointerManager);
delegate_noop!(Globals: Keyboard);
delegate_noop!(Globals: Pointer);

pub struct Wayland {
    conn: Connection,
    queue: EventQueue<Globals>,
    globals: Globals,
    keyboard: Keyboard,
    pointer: Pointer,
    keymap: UsKeymap,
    /// The second keyboard, for characters the US layout lacks; made when first needed.
    extra_keyboard: Option<Keyboard>,
    extra: ExtraKeys,
    /// Modifier keys held down as keys (Shift from the pad's trigger, say).
    held_mods: u32,
    /// (evdev code, modifier bit it holds) of each key that is down.
    down_keys: Vec<(u32, u32)>,
    down_buttons: Vec<u32>,
    start: Instant,
}

/// A sealed-off in-memory file holding `text` and a NUL, as the keymap request wants.
fn keymap_file(text: &str) -> io::Result<(std::fs::File, u32)> {
    // SAFETY: memfd_create returns a new descriptor we own, or -1.
    let fd = unsafe { libc::memfd_create(c"uqpad-keymap".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: just created, owned by nobody else.
    let mut f = unsafe { std::fs::File::from_raw_fd(fd) };
    f.write_all(text.as_bytes())?;
    f.write_all(&[0])?;
    f.rewind()?;
    Ok((f, text.len() as u32 + 1))
}

fn send_keymap(kbd: &Keyboard, text: &str) -> io::Result<()> {
    let (file, size) = keymap_file(text)?;
    // 1 is WL_KEYBOARD_KEYMAP_FORMAT_XKB_V1.
    kbd.keymap(1, file.as_fd(), size);
    Ok(())
}

impl Wayland {
    /// Connect and make both devices. The error says which part is missing.
    pub fn connect() -> Result<Wayland, String> {
        let keymap = UsKeymap::compile().ok_or(
            "the US keyboard layout couldn't be compiled (is xkeyboard-config installed?)",
        )?;
        let conn = Connection::connect_to_env().map_err(|e| format!("no Wayland display: {e}"))?;
        let mut queue = conn.new_event_queue();
        let qh = queue.handle();
        conn.display().get_registry(&qh, ());
        let mut globals = Globals::default();
        queue
            .roundtrip(&mut globals)
            .map_err(|e| format!("Wayland: {e}"))?;
        let seat = globals.seat.clone().ok_or("the compositor has no seat")?;
        let keyboards = globals
            .keyboards
            .clone()
            .ok_or("the compositor has no virtual-keyboard protocol")?;
        let pointers = globals
            .pointers
            .clone()
            .ok_or("the compositor has no virtual-pointer protocol")?;
        let keyboard = keyboards.create_virtual_keyboard(&seat, &qh, ());
        send_keymap(&keyboard, &keymap.text).map_err(|e| format!("keymap: {e}"))?;
        let pointer = pointers.create_virtual_pointer(Some(&seat), &qh, ());
        queue
            .roundtrip(&mut globals)
            .map_err(|e| format!("Wayland: {e}"))?;
        Ok(Wayland {
            conn,
            queue,
            globals,
            keyboard,
            pointer,
            keymap,
            extra_keyboard: None,
            extra: ExtraKeys::default(),
            held_mods: 0,
            down_keys: Vec::new(),
            down_buttons: Vec::new(),
            start: Instant::now(),
        })
    }

    /// The connection's descriptor, for the main loop's poll.
    pub fn fd(&self) -> RawFd {
        self.conn.as_fd().as_raw_fd()
    }

    /// Send what is queued.
    pub fn flush(&mut self) -> Result<(), LostConnection> {
        self.conn.flush().map_err(LostConnection::from)
    }

    /// Read and handle what the compositor sent (it sends little: this keeps the socket drained
    /// and notices a closed connection).
    pub fn read(&mut self) -> Result<(), LostConnection> {
        if let Some(guard) = self.conn.prepare_read() {
            match guard.read() {
                Ok(_) => {}
                Err(wayland_client::backend::WaylandError::Io(e))
                    if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e.into()),
            }
        }
        self.queue
            .dispatch_pending(&mut self.globals)
            .map(|_| ())
            .map_err(|e| LostConnection {
                gone: false,
                message: e.to_string(),
            })
    }

    fn now(&self) -> u32 {
        self.start.elapsed().as_millis() as u32
    }

    fn tap_extra(&mut self, c: char) {
        let (code, changed) = self.extra.code_for(c);
        if self.extra_keyboard.is_none() {
            let (Some(seat), Some(mgr)) = (&self.globals.seat, &self.globals.keyboards) else {
                return;
            };
            self.extra_keyboard = Some(mgr.create_virtual_keyboard(seat, &self.queue.handle(), ()));
        }
        let Some(kbd) = &self.extra_keyboard else {
            return;
        };
        if changed && let Err(e) = send_keymap(kbd, &self.extra.text()) {
            tracing::warn!("[PAD-004] couldn't send the keymap for '{c}': {e}");
            return;
        }
        kbd.modifiers(0, 0, 0, 0);
        kbd.key(self.now(), code, 1);
        kbd.key(self.now(), code, 0);
    }
}

impl Sink for Wayland {
    fn key(&mut self, key: &str, mods: u8, down: bool) {
        let Some(place) = self.keymap.by_name(key) else {
            // Not on the US layout: a character for the second keyboard, typed on the press.
            let mut chars = key.chars();
            if let (Some(c), None, true) = (chars.next(), chars.next(), down) {
                self.tap_extra(c);
            }
            return;
        };
        let own = self.keymap.modifier_of(key);
        let around = self.keymap.mask(mods) | if place.shift { self.keymap.shift } else { 0 };
        if down {
            if self.down_keys.iter().any(|(c, _)| *c == place.code) {
                return;
            }
            self.held_mods |= own;
            self.keyboard.modifiers(self.held_mods | around, 0, 0, 0);
            self.keyboard.key(self.now(), place.code, 1);
            self.down_keys.push((place.code, own));
            // The extra modifiers belong to this press only; a held key repeats without them
            // mattering, and the next key must not inherit them.
            if around != 0 {
                self.keyboard.modifiers(self.held_mods, 0, 0, 0);
            }
        } else if let Some(i) = self.down_keys.iter().position(|(c, _)| *c == place.code) {
            self.down_keys.remove(i);
            self.keyboard.key(self.now(), place.code, 0);
            self.held_mods &= !own;
            self.keyboard.modifiers(self.held_mods, 0, 0, 0);
        }
    }

    fn text(&mut self, text: &str) {
        for c in text.chars() {
            match self.keymap.by_char(c) {
                Some(place) => {
                    let shift = if place.shift { self.keymap.shift } else { 0 };
                    self.keyboard.modifiers(self.held_mods | shift, 0, 0, 0);
                    self.keyboard.key(self.now(), place.code, 1);
                    self.keyboard.key(self.now(), place.code, 0);
                    self.keyboard.modifiers(self.held_mods, 0, 0, 0);
                }
                None => self.tap_extra(c),
            }
        }
    }

    fn click(&mut self, button: Mouse, down: bool) {
        let code = match button {
            Mouse::Left => 0x110,
            Mouse::Right => 0x111,
            Mouse::Middle => 0x112,
        };
        let was = self.down_buttons.contains(&code);
        if was == down {
            return;
        }
        if down {
            self.down_buttons.push(code);
        } else {
            self.down_buttons.retain(|c| *c != code);
        }
        let state = if down {
            wl_pointer::ButtonState::Pressed
        } else {
            wl_pointer::ButtonState::Released
        };
        self.pointer.button(self.now(), code, state);
        self.pointer.frame();
    }

    fn motion(&mut self, dx: f64, dy: f64) {
        self.pointer.motion(self.now(), dx, dy);
        self.pointer.frame();
    }

    fn motion_to(&mut self, x: u32, y: u32, w: u32, h: u32) {
        self.pointer
            .motion_absolute(self.now(), x, y, w.max(1), h.max(1));
        self.pointer.frame();
    }

    fn scroll(&mut self, dx: f64, dy: f64) {
        self.pointer.axis_source(wl_pointer::AxisSource::Continuous);
        if dy != 0.0 {
            self.pointer
                .axis(self.now(), wl_pointer::Axis::VerticalScroll, dy);
        }
        if dx != 0.0 {
            self.pointer
                .axis(self.now(), wl_pointer::Axis::HorizontalScroll, dx);
        }
        self.pointer.frame();
    }

    fn wheel(&mut self, notches: i32) {
        self.pointer.axis_source(wl_pointer::AxisSource::Wheel);
        self.pointer.axis_discrete(
            self.now(),
            wl_pointer::Axis::VerticalScroll,
            notches as f64 * 15.0,
            notches,
        );
        self.pointer.frame();
    }

    fn release_all(&mut self) {
        for (code, _) in std::mem::take(&mut self.down_keys) {
            self.keyboard.key(self.now(), code, 0);
        }
        self.held_mods = 0;
        self.keyboard.modifiers(0, 0, 0, 0);
        for code in std::mem::take(&mut self.down_buttons) {
            self.pointer
                .button(self.now(), code, wl_pointer::ButtonState::Released);
        }
        self.pointer.frame();
    }
}

/// Why the Wayland connection stopped working.
#[derive(Debug)]
pub struct LostConnection {
    /// The compositor hung up (logout, shutdown, Hyprland exiting): nothing went wrong in uqpad.
    pub gone: bool,
    pub message: String,
}

impl From<wayland_client::backend::WaylandError> for LostConnection {
    fn from(e: wayland_client::backend::WaylandError) -> Self {
        use wayland_client::backend::WaylandError;
        let gone = matches!(&e, WaylandError::Io(io) if hung_up(io.kind()));
        LostConnection {
            gone,
            message: e.to_string(),
        }
    }
}

/// The socket errors that mean the other end closed it.
pub fn hung_up(kind: io::ErrorKind) -> bool {
    matches!(
        kind,
        io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset | io::ErrorKind::UnexpectedEof
    )
}

#[cfg(test)]
mod lost_tests {
    use super::*;
    use wayland_client::backend::WaylandError;

    #[test]
    fn a_hang_up_is_the_session_ending() {
        for kind in [io::ErrorKind::BrokenPipe, io::ErrorKind::ConnectionReset] {
            assert!(LostConnection::from(WaylandError::Io(kind.into())).gone);
        }
        assert!(
            !LostConnection::from(WaylandError::Io(io::ErrorKind::PermissionDenied.into())).gone
        );
    }
}
