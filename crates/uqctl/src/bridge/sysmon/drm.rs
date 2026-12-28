//! A graphics card's use added up from the programs on it: each open `/dev/dri` file has an
//! fdinfo with the time its client kept each engine busy (Intel's xe: cycles). For the cards
//! that keep no number themselves (Intel, nouveau, the ARM boards). Only this user's programs
//! can be read. uQ Tasks counts the same way (its `gpuuse.cpp`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Every open file is looked at on one reading in this many; the ones between read only the
/// card files found then.
const LOOK_EVERY: u32 = 5;

/// One program's hold on a card.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Client {
    pub pdev: String,
    pub id: u64,
    /// Engine → busy ns since the client opened.
    pub ns: HashMap<String, u64>,
    /// xe: engine class → cycles this client ran, and cycles the class could have run.
    pub cycles: HashMap<String, u64>,
    pub total: HashMap<String, u64>,
    pub memory: u64,
}

fn bytes(value: &str) -> u64 {
    let mut f = value.split_whitespace();
    let n: u64 = f.next().and_then(|n| n.parse().ok()).unwrap_or(0);
    n.saturating_mul(match f.next() {
        Some("KiB") => 1 << 10,
        Some("MiB") => 1 << 20,
        Some("GiB") => 1 << 30,
        _ => 1,
    })
}

/// One fdinfo; `None` when it names no card client (any other file, NVIDIA's own driver).
pub fn parse(text: &str) -> Option<Client> {
    let mut c = Client::default();
    let mut id = None;
    let (mut vram, mut local, mut shared) = (0u64, 0u64, 0u64);
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        let num = || value.split_whitespace().next()?.parse::<u64>().ok();
        if key == "drm-pdev" {
            c.pdev = value.to_string();
        } else if key == "drm-client-id" {
            id = num();
        } else if let Some(e) = key.strip_prefix("drm-total-cycles-") {
            c.total.insert(e.into(), num().unwrap_or(0));
        } else if let Some(e) = key.strip_prefix("drm-cycles-") {
            c.cycles.insert(e.into(), num().unwrap_or(0));
        } else if key.starts_with("drm-engine-capacity-") {
            continue;
        } else if let Some(e) = key.strip_prefix("drm-engine-") {
            c.ns.insert(e.into(), num().unwrap_or(0));
        } else if key == "drm-resident-vram" || (key == "drm-memory-vram" && vram == 0) {
            vram = bytes(value);
        } else if key.starts_with("drm-resident-local") {
            local += bytes(value);
        } else if key.starts_with("drm-resident-") {
            shared += bytes(value);
        }
    }
    c.id = id?;
    // The card's own memory, else what it holds of the computer's.
    c.memory = [vram, local, shared]
        .into_iter()
        .find(|m| *m > 0)
        .unwrap_or(0);
    Some(c)
}

type Clients = HashMap<(String, u64), Client>;

/// The clients of every card, read again and again.
#[derive(Default)]
pub struct Programs {
    files: Vec<PathBuf>,
    looks: u32,
    before: Clients,
    now: Clients,
    at: Option<Instant>,
    /// Nanoseconds between the two readings; 0 until there are two.
    elapsed: u64,
}

impl Programs {
    pub fn read(&mut self, proc_root: &Path) {
        if self.looks.is_multiple_of(LOOK_EVERY) {
            self.files = card_files(proc_root);
        }
        self.looks = self.looks.wrapping_add(1);
        let at = Instant::now();
        self.elapsed = self.at.map_or(0, |b| (at - b).as_nanos() as u64);
        self.at = Some(at);
        // A client can be open in several files and programs: once each.
        let now = self
            .files
            .iter()
            .filter_map(|f| parse(&std::fs::read_to_string(f).ok()?))
            .map(|c| ((c.pdev.clone(), c.id), c))
            .collect();
        self.before = std::mem::replace(&mut self.now, now);
    }

    /// The card at `pdev` ("" for a card without an address): percent of its busiest engine
    /// since the last reading, and the memory its clients hold.
    pub fn card(&self, pdev: &str) -> (f64, u64) {
        let (mut ns, mut cycles, mut total) = (HashMap::new(), HashMap::new(), HashMap::new());
        let mut memory = 0;
        let add = |sum: &mut HashMap<String, u64>, was: &HashMap<String, u64>, now, most| {
            let now: &HashMap<String, u64> = now;
            for (engine, v) in now {
                // An engine or client not seen before has gained nothing yet.
                let gain = was.get(engine).map_or(0, |w| v.saturating_sub(*w));
                let slot = sum.entry(engine.clone()).or_insert(0u64);
                *slot = if most {
                    (*slot).max(gain)
                } else {
                    *slot + gain
                };
            }
        };
        for (key, c) in &self.now {
            if !pdev.is_empty() && !c.pdev.is_empty() && c.pdev != pdev {
                continue;
            }
            memory += c.memory;
            if let Some(was) = self.before.get(key) {
                add(&mut ns, &was.ns, &c.ns, false);
                add(&mut cycles, &was.cycles, &c.cycles, false);
                // The engine's own clock, the same for every client.
                add(&mut total, &was.total, &c.total, true);
            }
        }
        let share = |part: u64, of: u64| {
            if of == 0 {
                0.0
            } else {
                part as f64 / of as f64 * 100.0
            }
        };
        let busy = ns
            .values()
            .map(|n| share(*n, self.elapsed))
            .chain(
                cycles
                    .iter()
                    .map(|(e, n)| share(*n, total.get(e).copied().unwrap_or(0))),
            )
            .fold(0.0, f64::max);
        (super::round1(busy.min(100.0)), memory)
    }
}

/// The fdinfo of every open card file of the programs this user may look into.
fn card_files(proc_root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(proc_root).into_iter().flatten().flatten() {
        if !entry
            .file_name()
            .as_encoded_bytes()
            .iter()
            .all(u8::is_ascii_digit)
        {
            continue;
        }
        let dir = entry.path();
        for fd in std::fs::read_dir(dir.join("fd"))
            .into_iter()
            .flatten()
            .flatten()
        {
            if std::fs::read_link(fd.path()).is_ok_and(|t| t.starts_with("/dev/dri")) {
                let info = dir.join("fdinfo").join(fd.file_name());
                if std::fs::read_to_string(&info).is_ok_and(|t| parse(&t).is_some()) {
                    found.push(info);
                }
            }
        }
    }
    found
}

#[cfg(test)]
#[path = "drm_tests.rs"]
mod tests;
