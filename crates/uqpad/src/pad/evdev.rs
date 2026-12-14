//! One gamepad's evdev node: is it a gamepad, what is it called, and reading its events.
//!
//! Nothing is grabbed and nothing is written: games read the same node at the same time.

use super::PadEvent;
use super::layout::{ABS_COUNT, BTN_SOUTH, Decoder, Quirks, Range};
use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

const EV_KEY: u32 = 0x01;
const EV_ABS: u32 = 0x03;
const IOC_READ: libc::c_ulong = 2;

const fn ioc_read(nr: u32, size: usize) -> libc::c_ulong {
    (IOC_READ << 30)
        | ((size as libc::c_ulong) << 16)
        | ((b'E' as libc::c_ulong) << 8)
        | nr as libc::c_ulong
}

/// The size of the kernel's `struct input_event` on this machine.
pub const EVENT_SIZE: usize = std::mem::size_of::<libc::input_event>();

#[repr(C)]
#[derive(Default)]
struct InputId {
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
}

#[repr(C)]
#[derive(Default)]
struct AbsInfo {
    value: i32,
    minimum: i32,
    maximum: i32,
    fuzz: i32,
    flat: i32,
    resolution: i32,
}

pub struct Device {
    pub path: PathBuf,
    pub name: String,
    file: File,
    decoder: Decoder,
    /// Bytes of an event not yet complete (a FIFO can hand over part of one).
    partial: Vec<u8>,
}

fn bit(bits: &[u8], n: usize) -> bool {
    bits.get(n / 8).is_some_and(|b| b & (1 << (n % 8)) != 0)
}

/// Steam's "Steam Virtual Gamepad" (Valve's vendor id, product 0x11ff), the pad Steam Input
/// makes from a real one. The Steam Deck's own controls (0x1205) are a real pad.
pub const fn is_steam_virtual(vendor: u16, product: u16) -> bool {
    vendor == 0x28de && product == 0x11ff
}

impl Device {
    /// Open `path` if it is a gamepad (it has the south face button and at least one stick axis).
    /// `Ok(None)` for keyboards, mice and everything else under /dev/input.
    pub fn open(path: &Path) -> io::Result<Option<Device>> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(path)?;
        let fd = file.as_raw_fd();
        let mut keys = [0u8; 96];
        let mut abs = [0u8; 8];
        // SAFETY: each ioctl writes at most the buffer length encoded in its request number.
        let (got_keys, got_abs) = unsafe {
            (
                libc::ioctl(fd, ioc_read(0x20 + EV_KEY, keys.len()), keys.as_mut_ptr()),
                libc::ioctl(fd, ioc_read(0x20 + EV_ABS, abs.len()), abs.as_mut_ptr()),
            )
        };
        if got_keys < 0 || got_abs < 0 || !bit(&keys, BTN_SOUTH as usize) || !bit(&abs, 0) {
            return Ok(None);
        }
        let mut name = [0u8; 128];
        let mut id = InputId::default();
        // SAFETY: as above; `id` is the kernel's struct input_id.
        unsafe {
            libc::ioctl(fd, ioc_read(0x06, name.len()), name.as_mut_ptr());
            libc::ioctl(fd, ioc_read(0x02, std::mem::size_of::<InputId>()), &mut id);
        }
        if is_steam_virtual(id.vendor, id.product) {
            // Steam Input's copy of a pad it already reads: uqpad reads the real one, so this
            // one would make every button act twice while Steam runs.
            return Ok(None);
        }
        let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
        let name = String::from_utf8_lossy(&name[..end]).trim().to_string();
        let mut ranges = Decoder::default_ranges();
        for (axis, range) in ranges.iter_mut().enumerate().take(ABS_COUNT) {
            if !bit(&abs, axis) {
                continue;
            }
            let mut info = AbsInfo::default();
            // SAFETY: `info` is the kernel's struct input_absinfo.
            let rc = unsafe {
                libc::ioctl(
                    fd,
                    ioc_read(0x40 + axis as u32, std::mem::size_of::<AbsInfo>()),
                    &mut info,
                )
            };
            if rc >= 0 && info.maximum > info.minimum {
                *range = Range {
                    min: info.minimum,
                    max: info.maximum,
                };
            }
        }
        let quirks = Quirks::detect(&name, id.vendor);
        Ok(Some(Device {
            path: path.to_path_buf(),
            name,
            file,
            decoder: Decoder::new(ranges, quirks),
            partial: Vec::new(),
        }))
    }

    /// A stand-in pad for the live checks, where there is no /dev/uinput: a FIFO (or file) that
    /// carries raw `struct input_event`s. It can't be asked what it is, so it gets the usual ranges.
    pub fn open_fake(path: &Path) -> io::Result<Device> {
        // Read and write, so the FIFO never reports end-of-file between two writers.
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(path)?;
        Ok(Device {
            path: path.to_path_buf(),
            name: "Test controller".into(),
            file,
            decoder: Decoder::new(Decoder::default_ranges(), Quirks::default()),
            partial: Vec::new(),
        })
    }

    pub fn fd(&self) -> RawFd {
        self.file.as_raw_fd()
    }

    pub fn quirks(&self) -> Quirks {
        self.decoder.quirks()
    }

    /// Read what is waiting. `Err` means the pad is gone (unplugged, switched off).
    pub fn read(&mut self, out: &mut Vec<PadEvent>) -> io::Result<()> {
        let mut buf = [0u8; EVENT_SIZE * 32];
        loop {
            match self.file.read(&mut buf) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(n) => {
                    self.partial.extend_from_slice(&buf[..n]);
                    let whole = self.partial.len() / EVENT_SIZE * EVENT_SIZE;
                    for ev in self.partial[..whole].as_chunks::<EVENT_SIZE>().0 {
                        let (kind, code, value) = parse_event(ev);
                        self.decoder.feed(kind, code, value, out);
                    }
                    self.partial.drain(..whole);
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(()),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }

    /// Release everything the pad held (it is being dropped).
    pub fn release_all(&mut self, out: &mut Vec<PadEvent>) {
        self.decoder.release_all(out);
    }
}

/// (type, code, value) of one raw `struct input_event` (the timestamp is not used).
pub fn parse_event(ev: &[u8]) -> (u16, u16, i32) {
    let at = EVENT_SIZE - 8;
    (
        u16::from_ne_bytes([ev[at], ev[at + 1]]),
        u16::from_ne_bytes([ev[at + 2], ev[at + 3]]),
        i32::from_ne_bytes([ev[at + 4], ev[at + 5], ev[at + 6], ev[at + 7]]),
    )
}

/// One raw `struct input_event`, for the fake pad's writers (tests and `uqpad feed`).
pub fn make_event(kind: u16, code: u16, value: i32) -> Vec<u8> {
    let mut ev = vec![0u8; EVENT_SIZE - 8];
    ev.extend_from_slice(&kind.to_ne_bytes());
    ev.extend_from_slice(&code.to_ne_bytes());
    ev.extend_from_slice(&value.to_ne_bytes());
    ev
}
