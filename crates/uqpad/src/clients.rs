//! The socket's connections: reading request lines without blocking, and sending events to the
//! ones that asked to watch.

use crate::ipc::Request;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::net::{UnixListener, UnixStream};

/// A request line longer than this closes the connection.
const MAX_LINE: usize = 64 * 1024;

pub struct Client {
    stream: UnixStream,
    buf: Vec<u8>,
    pub watching: bool,
    gone: bool,
}

impl Client {
    fn send(&mut self, line: &str) {
        // Non-blocking: a connection that stopped reading is dropped, never waited for.
        let mut data = line.as_bytes().to_vec();
        data.push(b'\n');
        if self.stream.write_all(&data).is_err() {
            self.gone = true;
        }
    }
}

#[derive(Default)]
pub struct Clients {
    list: Vec<Client>,
}

impl Clients {
    pub fn accept(&mut self, listener: &UnixListener) {
        while let Ok((stream, _)) = listener.accept() {
            if stream.set_nonblocking(true).is_ok() {
                self.list.push(Client {
                    stream,
                    buf: Vec::new(),
                    watching: false,
                    gone: false,
                });
            }
        }
    }

    pub fn fds(&self) -> impl Iterator<Item = RawFd> + '_ {
        self.list.iter().map(|c| c.stream.as_raw_fd())
    }

    /// Read the ready connections; `handle` answers each whole request line. A line that isn't a
    /// request gets an error reply.
    pub fn read(&mut self, ready: &[RawFd], mut handle: impl FnMut(Request) -> serde_json::Value) {
        for c in &mut self.list {
            if !ready.contains(&c.stream.as_raw_fd()) {
                continue;
            }
            let mut chunk = [0u8; 4096];
            loop {
                match c.stream.read(&mut chunk) {
                    Ok(0) => {
                        c.gone = true;
                        break;
                    }
                    Ok(n) => c.buf.extend_from_slice(&chunk[..n]),
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(_) => {
                        c.gone = true;
                        break;
                    }
                }
            }
            while let Some(end) = c.buf.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = c.buf.drain(..=end).collect();
                let text = String::from_utf8_lossy(&line);
                if text.trim().is_empty() {
                    continue;
                }
                let reply = match serde_json::from_str::<Request>(text.trim()) {
                    Ok(req) => {
                        if req == Request::Watch {
                            c.watching = true;
                        }
                        handle(req)
                    }
                    Err(e) => {
                        serde_json::json!({"ok": false, "error": format!("not a request: {e}")})
                    }
                };
                c.send(&reply.to_string());
            }
            if c.buf.len() > MAX_LINE {
                c.gone = true;
            }
        }
        self.list.retain(|c| !c.gone);
    }

    /// How many connections are watching (the shell is one).
    pub fn watchers(&self) -> usize {
        self.list.iter().filter(|c| c.watching).count()
    }

    /// Send event lines to every watching connection.
    pub fn broadcast(&mut self, lines: &[String]) {
        for c in self.list.iter_mut().filter(|c| c.watching) {
            for l in lines {
                c.send(l);
            }
        }
        self.list.retain(|c| !c.gone);
    }
}

/// One request, one reply, for `uqpad` used as a command and for `uqctl pad`.
pub fn call(path: &std::path::Path, req: &Request) -> Result<serde_json::Value, String> {
    let mut s = UnixStream::connect(path).map_err(|e| format!("uqpad isn't running ({e})"))?;
    let t = Some(std::time::Duration::from_secs(2));
    let _ = (s.set_read_timeout(t), s.set_write_timeout(t));
    let mut line = serde_json::to_string(req).map_err(|e| e.to_string())?;
    line.push('\n');
    s.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    let mut reply = Vec::new();
    let mut byte = [0u8; 1];
    while s.read(&mut byte).map_err(|e| e.to_string())? == 1 && byte[0] != b'\n' {
        reply.push(byte[0]);
    }
    serde_json::from_slice(&reply).map_err(|e| e.to_string())
}
