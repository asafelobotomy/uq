//! The system monitor island: CPU (overall and per core) from `/proc/stat` deltas, memory from
//! `/proc/meminfo`, a CPU temperature from hwmon and every graphics card (`gpu`), every 2 s and
//! only while `sysmon` is placed. Nothing leaves the machine.

mod drm;
mod gpu;

use super::feeds::placed;
use super::protocol::Outbound;
use gpu::{Cards, Gpu};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio_util::sync::CancellationToken;
use uq_core::settings::Settings;

pub const EVERY: Duration = Duration::from_secs(2);
/// Wait between the first two samples, so the island shows numbers quickly.
const FIRST: Duration = Duration::from_millis(250);
/// hwmon drivers for the CPU package temperature, best first.
const SENSORS: [&str; 5] = ["k10temp", "coretemp", "zenpower", "cpu_thermal", "acpitz"];

/// Busy and total jiffies of one `cpu` line.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Times {
    pub busy: u64,
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stat {
    pub all: Times,
    pub cores: Vec<Times>,
}

pub fn parse_stat(text: &str) -> Option<Stat> {
    let mut stat = Stat::default();
    let mut seen_all = false;
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(label) = parts.next() else { continue };
        if !label.starts_with("cpu") {
            continue;
        }
        // user nice system idle iowait irq softirq steal (guest time is inside user/nice).
        let v: Vec<u64> = parts.take(8).filter_map(|p| p.parse().ok()).collect();
        if v.len() < 4 {
            continue;
        }
        let total: u64 = v.iter().sum();
        let idle = v[3] + v.get(4).copied().unwrap_or(0);
        let t = Times {
            busy: total.saturating_sub(idle),
            total,
        };
        if label == "cpu" {
            stat.all = t;
            seen_all = true;
        } else {
            stat.cores.push(t);
        }
    }
    seen_all.then_some(stat)
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

fn busy_pct(a: Times, b: Times) -> f64 {
    let dt = b.total.saturating_sub(a.total);
    if dt == 0 {
        return 0.0;
    }
    let db = b.busy.saturating_sub(a.busy).min(dt);
    round1(db as f64 / dt as f64 * 100.0)
}

/// (MemTotal, MemAvailable) in bytes.
pub fn parse_meminfo(text: &str) -> Option<(u64, u64)> {
    let field = |name: &str| {
        text.lines().find_map(|l| {
            let rest = l.strip_prefix(name)?.strip_prefix(':')?;
            let kib: u64 = rest.split_whitespace().next()?.parse().ok()?;
            Some(kib * 1024)
        })
    };
    Some((field("MemTotal")?, field("MemAvailable")?))
}

/// The `temp*_input` of the best known CPU sensor under `<sys>/class/hwmon`.
pub fn find_sensor(sys: &Path) -> Option<PathBuf> {
    let mut found: Vec<(usize, PathBuf)> = Vec::new();
    for entry in std::fs::read_dir(sys.join("class/hwmon")).ok()?.flatten() {
        let dir = entry.path();
        let Ok(name) = std::fs::read_to_string(dir.join("name")) else {
            continue;
        };
        let Some(rank) = SENSORS.iter().position(|s| *s == name.trim()) else {
            continue;
        };
        let mut inputs: Vec<(u32, PathBuf)> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().to_string_lossy().into_owned();
                let num = n
                    .strip_prefix("temp")?
                    .strip_suffix("_input")?
                    .parse()
                    .ok()?;
                Some((num, e.path()))
            })
            .collect();
        inputs.sort();
        if let Some((_, p)) = inputs.into_iter().next() {
            found.push((rank, p));
        }
    }
    found.sort();
    found.into_iter().next().map(|(_, p)| p)
}

fn read_temp(p: &Path) -> Option<f64> {
    let milli: i64 = std::fs::read_to_string(p).ok()?.trim().parse().ok()?;
    Some(round1(milli as f64 / 1000.0))
}

/// Reads one sample set and turns two of them into the `SysMon` payload.
pub struct SysMon {
    proc_root: PathBuf,
    sys_root: PathBuf,
}

impl SysMon {
    pub fn new() -> SysMon {
        SysMon::with_roots("/proc", "/sys")
    }

    pub fn with_roots(proc_root: impl Into<PathBuf>, sys_root: impl Into<PathBuf>) -> SysMon {
        SysMon {
            proc_root: proc_root.into(),
            sys_root: sys_root.into(),
        }
    }

    pub fn stat(&self) -> Option<Stat> {
        parse_stat(&std::fs::read_to_string(self.proc_root.join("stat")).ok()?)
    }

    /// The payload from the previous and current CPU samples.
    pub fn payload(&self, prev: &Stat, cur: &Stat, sensor: Option<&Path>, gpus: &[Gpu]) -> Value {
        let cores: Vec<f64> = prev
            .cores
            .iter()
            .zip(&cur.cores)
            .map(|(a, b)| busy_pct(*a, *b))
            .collect();
        let mem = std::fs::read_to_string(self.proc_root.join("meminfo"))
            .ok()
            .and_then(|t| parse_meminfo(&t));
        let (mem_pct, used, total) = match mem {
            Some((total, avail)) if total > 0 => {
                let used = total.saturating_sub(avail);
                (
                    json!(round1(used as f64 / total as f64 * 100.0)),
                    json!(used),
                    json!(total),
                )
            }
            _ => (Value::Null, Value::Null, Value::Null),
        };
        json!({
            "cpu": busy_pct(prev.all, cur.all),
            "cores": cores,
            "mem": mem_pct,
            "mem_used": used,
            "mem_total": total,
            "temp_c": sensor.and_then(read_temp),
            // One for the island itself, all of them for its popup.
            "gpu": gpu::busiest(gpus).map_or(Value::Null, Gpu::to_json),
            "gpus": gpus.iter().map(Gpu::to_json).collect::<Vec<_>>(),
        })
    }

    /// Every `every` while `sysmon` is placed; removing it emits `null` once.
    pub async fn run(
        self,
        tx: mpsc::Sender<Outbound>,
        mut rx: watch::Receiver<Option<Settings>>,
        stop: CancellationToken,
        every: Duration,
    ) {
        let emit = |data: Value| {
            let tx = tx.clone();
            let stop = stop.clone();
            async move {
                let out = Outbound::Event {
                    event: "SysMon".into(),
                    data,
                };
                tokio::select! { _ = stop.cancelled() => false, r = tx.send(out) => r.is_ok() }
            }
        };
        let mut on = false;
        let mut prev: Option<Stat> = None;
        let mut sensor: Option<PathBuf> = None;
        let mut cards = Cards::default();
        let mut next = tokio::time::Instant::now();
        loop {
            let want = rx
                .borrow_and_update()
                .as_ref()
                .is_some_and(|s| placed(s, "sysmon"));
            let want_gpu = want
                && rx
                    .borrow()
                    .as_ref()
                    .and_then(|s| s.shell.bar.as_ref())
                    .is_none_or(|b| b.options.sysmon.gpu);
            if want != on {
                on = want;
                if on {
                    sensor = find_sensor(&self.sys_root);
                    prev = self.stat();
                    cards = Cards::default();
                    next = tokio::time::Instant::now() + FIRST.min(every);
                } else {
                    prev = None;
                    if !emit(Value::Null).await {
                        return;
                    }
                }
            }
            tokio::select! {
                _ = stop.cancelled() => return,
                r = rx.changed() => if r.is_err() { return },
                _ = tokio::time::sleep_until(next), if on => {
                    next = tokio::time::Instant::now() + every;
                    let cur = self.stat();
                    let gpus = if want_gpu {
                        cards.read(&self.proc_root, &self.sys_root).await
                    } else {
                        Vec::new()
                    };
                    if let (Some(a), Some(b)) = (&prev, &cur)
                        && !emit(self.payload(a, b, sensor.as_deref(), &gpus)).await
                    {
                        return;
                    }
                    prev = cur;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
