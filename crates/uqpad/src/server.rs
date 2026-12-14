//! The daemon's state: the mapper, why control is paused, and what each request does. No
//! sockets or devices in here; the main loop feeds it and tests drive it with fakes.

use crate::config::Config;
use crate::focus::{self, Window};
use crate::hypr::Compositor;
use crate::ipc::{self, KeyState, Request};
use crate::map::{Action, Mapper, Mouse};
use crate::pad::PadEvent;
use crate::radial;
use crate::wl::Sink;
use serde_json::{Value, json};

/// Why the controller isn't driving the desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// Switched off in Settings.
    Off,
    /// The owner's pause (the chord, or `uqctl pad pause`).
    You,
    /// A game has focus.
    Game,
}

impl Why {
    const fn name(self) -> &'static str {
        match self {
            Why::Off => "off",
            Why::You => "you",
            Why::Game => "game",
        }
    }
}

pub struct Core<S: Sink, C: Compositor> {
    pub sink: S,
    pub compositor: C,
    pub config: Config,
    pub mapper: Mapper,
    /// Names of the connected pads.
    pub pads: Vec<String>,
    /// A connected pad that confirms with east on its own (Nintendo).
    pub pad_confirms_east: bool,
    focused: Option<Window>,
    game: bool,
    /// The owner's choice, over the game check: `Some(true)` paused until they resume,
    /// `Some(false)` on inside this game until focus moves.
    choice: Option<bool>,
    /// Lines waiting to go to every watching connection.
    pub outbox: Vec<String>,
    osk_open: bool,
    /// When the shell may next hear that a pad is in use (it keeps the screen awake).
    next_activity: u64,
    /// When a pad was last used (ms on the daemon's clock).
    last_pad_use: Option<u64>,
    /// The on-screen keyboard is up because a text field took the keyboard (it goes when it does).
    auto_shown: bool,
}

/// "A controller is in use" for `osk_auto = "pad"`: one was used this recently.
pub const PAD_RECENT_MS: u64 = 5 * 60_000;
/// text-input-v3's content purpose for a terminal: it has its own keys, no keyboard pops up.
const PURPOSE_TERMINAL: u32 = 13;

/// The Lua that starts arranging the focused window (crates/uq-core/src/lua/input.lua).
pub const ARRANGE: &str = "uq.arrange()";

/// How often, at most, pad use is reported to the shell.
pub const ACTIVITY_EVERY_MS: u64 = 20_000;

impl<S: Sink, C: Compositor> Core<S, C> {
    pub fn new(sink: S, compositor: C, config: Config) -> Self {
        let mapper = Mapper::new(config.tuning(false));
        let mut core = Core {
            sink,
            compositor,
            config,
            mapper,
            pads: Vec::new(),
            pad_confirms_east: false,
            focused: None,
            game: false,
            choice: None,
            outbox: Vec::new(),
            osk_open: false,
            next_activity: 0,
            last_pad_use: None,
            auto_shown: false,
        };
        core.sync_pause();
        core
    }

    fn why(&self) -> Option<Why> {
        if !self.config.enabled {
            return Some(Why::Off);
        }
        match self.choice {
            Some(true) => Some(Why::You),
            Some(false) => None,
            // While the on-screen keyboard is up the controller types on it, even over a game
            // (a game's own text field, or a front end such as romforge asking for it).
            None => {
                (self.game && self.config.pause_in_games && !self.osk_open).then_some(Why::Game)
            }
        }
    }

    pub fn status(&self) -> Value {
        let why = self.why();
        json!({
            "ev": "state",
            "paused": why.is_some(),
            "why": why.map(Why::name),
            "game": self.focused.as_ref().filter(|_| self.game).map(|w| w.class.clone()),
            "pads": self.pads,
            "enabled": self.config.enabled,
            "osk": self.osk_open,
            // Clients (romforge) read this to know the controller drives the keyboard over a game.
            "osk_in_games": true,
        })
    }

    /// Bring the mapper in line with the pause reasons; tell the watchers when it changed.
    fn sync_pause(&mut self) {
        let paused = self.why().is_some();
        if paused == self.mapper.paused() {
            return;
        }
        let mut out = Vec::new();
        self.mapper.set_paused(paused, &mut out);
        self.run(out);
        if paused {
            self.sink.release_all();
        }
        self.outbox.push(self.status().to_string());
    }

    /// The pads changed (one came or went).
    pub fn set_pads(&mut self, names: Vec<String>, any_confirms_east: bool) {
        self.pads = names;
        self.pad_confirms_east = any_confirms_east;
        self.mapper.tuning = self.config.tuning(any_confirms_east);
        self.outbox.push(self.status().to_string());
    }

    pub fn set_config(&mut self, config: Config) {
        self.config = config;
        self.mapper.tuning = self.config.tuning(self.pad_confirms_east);
        self.sync_pause();
        self.outbox.push(self.status().to_string());
        self.outbox
            .push(radial::items_event(&self.config.radial).to_string());
    }

    /// Focus moved (or the same window is looked at again): `holds_pad` as in [`focus::is_game`].
    pub fn focus(&mut self, window: Option<Window>, holds_pad: bool) {
        let moved = self.focused.as_ref().map(|w| (&w.class, w.pid))
            != window.as_ref().map(|w| (&w.class, w.pid));
        // "On inside this game" ends when focus leaves the game.
        if moved && self.choice == Some(false) {
            self.choice = None;
        }
        self.game = window
            .as_ref()
            .is_some_and(|w| focus::is_game(w, &self.config, holds_pad));
        self.focused = window;
        self.sync_pause();
    }

    pub fn focused(&self) -> Option<&Window> {
        self.focused.as_ref()
    }

    pub fn pad(&mut self, ev: PadEvent, now: u64) {
        // Someone is playing or working with a pad, paused for a game or not: tell the shell, at
        // most every ACTIVITY_EVERY_MS, so the screen doesn't dim, lock or sleep under them. A
        // stick resting near its centre (drift) doesn't count.
        let used = match ev {
            PadEvent::Button(_, down) => down,
            PadEvent::Stick(_, x, y) => x.abs().max(y.abs()) >= 0.5,
        };
        if used {
            self.last_pad_use = Some(now);
        }
        if used && now >= self.next_activity {
            self.next_activity = now + ACTIVITY_EVERY_MS;
            self.outbox.push(ipc::activity().to_string());
        }
        let mut out = Vec::new();
        self.mapper.event(ev, now, &mut out);
        self.run(out);
    }

    /// An app's text field took the keyboard or let it go (crate::im): bring the on-screen
    /// keyboard up or put it away, as `osk_auto` says.
    pub fn text_field(&mut self, field: crate::im::Field, now: u64) {
        use crate::config::OskAuto;
        use crate::im::Field;
        match field {
            Field::On { purpose } => {
                let wanted = match self.config.osk_auto {
                    OskAuto::Off => false,
                    OskAuto::Always => true,
                    OskAuto::Pad => {
                        !self.pads.is_empty()
                            && self
                                .last_pad_use
                                .is_some_and(|t| now.saturating_sub(t) <= PAD_RECENT_MS)
                    }
                };
                if wanted && purpose != PURPOSE_TERMINAL && !self.osk_open {
                    self.auto_shown = true;
                    self.outbox.push(ipc::auto_osk(true).to_string());
                }
            }
            Field::Off => {
                if std::mem::take(&mut self.auto_shown) && self.osk_open {
                    self.outbox.push(ipc::auto_osk(false).to_string());
                }
            }
        }
    }

    /// Nothing is watching any more: what the shell had open (its keyboard, a bar walk, a panel)
    /// went with it.
    pub fn shell_gone(&mut self) {
        self.osk_open = false;
        self.mapper.set_osk(false);
        self.mapper.set_bar(false);
        self.mapper.set_panel(false);
        self.mapper.set_radial(false);
    }

    /// Every pad is gone, or one of several went: let go of what was held.
    pub fn pad_lost(&mut self) {
        let mut out = Vec::new();
        self.mapper.drop_held(&mut out);
        self.run(out);
    }

    pub fn tick(&mut self, now: u64, dt_ms: u64) {
        let mut out = Vec::new();
        self.mapper.tick(now, dt_ms, &mut out);
        self.run(out);
    }

    fn run(&mut self, actions: Vec<Action>) {
        for a in actions {
            match a {
                Action::Key { key, mods, down } => self.sink.key(key, mods, down),
                Action::Click { button, down } => self.sink.click(button, down),
                Action::Motion { dx, dy } => self.sink.motion(dx, dy),
                Action::Scroll { dx, dy } => self.sink.scroll(dx, dy),
                Action::Wheel(n) => self.sink.wheel(n),
                Action::Hypr(lua) => self.compositor.eval(lua),
                Action::Shell(e) => self.outbox.push(ipc::shell_event(e).to_string()),
                Action::TogglePause => {
                    // Paused for any reason: switch on (inside a game, until focus moves).
                    // Running: pause until switched back.
                    self.choice = match self.why() {
                        Some(Why::Off) => self.choice,
                        Some(Why::You) => None,
                        Some(Why::Game) => Some(false),
                        None => Some(true),
                    };
                    self.sync_pause();
                }
            }
        }
    }

    /// One request from a connection; the reply line.
    pub fn request(&mut self, req: Request) -> Value {
        match req {
            // A shell that starts watching gets the ring to draw.
            Request::Watch => self
                .outbox
                .push(radial::items_event(&self.config.radial).to_string()),
            Request::Status => {}
            Request::Key { key, mods, state } => {
                let mods = ipc::mods_of(&mods);
                if state != Some(KeyState::Up) {
                    self.sink.key(&key, mods, true);
                }
                if state != Some(KeyState::Down) {
                    self.sink.key(&key, mods, false);
                }
            }
            Request::Text { text } => self.sink.text(&text),
            Request::Pointer { x, y, w, h } => self.sink.motion_to(x, y, w, h),
            Request::Click { button } => {
                let b = match button.as_deref() {
                    Some("right") => Mouse::Right,
                    Some("middle") => Mouse::Middle,
                    _ => Mouse::Left,
                };
                self.sink.click(b, true);
                self.sink.click(b, false);
            }
            Request::Arrange => self.compositor.eval(ARRANGE),
            Request::Wheel { steps } => self.sink.wheel(steps.clamp(-10, 10)),
            Request::Osk { open } => {
                self.osk_open = open;
                self.auto_shown &= open;
                self.mapper.set_osk(open);
                self.sync_pause();
            }
            Request::Bar { active } => self.mapper.set_bar(active),
            Request::Panel { open } => self.mapper.set_panel(open),
            Request::Radial { open } => self.mapper.set_radial(open),
            Request::Pause { paused } => {
                self.choice = match (paused, self.game && self.config.pause_in_games) {
                    (true, _) => Some(true),
                    (false, true) => Some(false),
                    (false, false) => None,
                };
                self.sync_pause();
            }
            Request::Reload => return json!({"ok": true, "reload": true}),
        }
        let mut reply = self.status();
        reply["ok"] = json!(true);
        reply.as_object_mut().map(|o| o.remove("ev"));
        reply
    }
}
