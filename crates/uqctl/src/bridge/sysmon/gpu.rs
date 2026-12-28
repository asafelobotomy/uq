//! Every graphics card's use, video memory and temperature: AMD from sysfs, NVIDIA's own driver
//! through `nvidia-smi`, any other card (Intel, nouveau) from the programs on it (`drm`). A
//! laptop with two cards shows both: the desktop usually draws on the built-in one. uQ Tasks
//! reads the same (its `cards.cpp`).

use super::{drm::Programs, read_temp, round1};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gpu {
    /// Its bus address (`0000:01:00.0`), else its name under `/sys/class/drm`.
    pub id: String,
    pub name: String,
    /// Percent, 0 to 100.
    pub busy: f64,
    pub vram_used: u64,
    pub vram_total: u64,
    pub temp_c: Option<f64>,
    /// Powered off until something needs it. Not read, which would wake it.
    pub asleep: bool,
    /// Keeps no number itself: `busy` and `vram_used` come from the programs on it.
    pub from_programs: bool,
}

impl Gpu {
    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "busy": self.busy,
            "vram_used": self.vram_used,
            "vram_total": self.vram_total,
            "temp_c": self.temp_c,
            "asleep": self.asleep,
        })
    }
}

/// Where the NVIDIA tool's answer must arrive by; a wedged driver never holds the island.
const NVIDIA_TIMEOUT: Duration = Duration::from_millis(1500);

/// `nvidia-smi --query-gpu=pci.bus_id,name,utilization.gpu,memory.used,memory.total,
/// temperature.gpu --format=csv,noheader,nounits` (MiB for memory; `[N/A]` where a card says
/// nothing). Cards that don't tell their use are left out.
pub fn parse_nvidia(text: &str) -> Vec<Gpu> {
    let num = |s: &str| s.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0);
    let mib = |s: &str| num(s).map_or(0, |v| (v * 1024.0 * 1024.0) as u64);
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split(',').map(str::trim).collect();
            if f.len() < 6 || f[1].is_empty() {
                return None;
            }
            // Eight digits in front here, four in the kernel's own name for it.
            let id = f[0].to_lowercase();
            Some(Gpu {
                id: match id.strip_prefix("0000") {
                    Some(short) if id.len() == 16 => short.to_string(),
                    _ => id,
                },
                name: f[1].chars().take(48).collect(),
                busy: round1(num(f[2])?.min(100.0)),
                vram_used: mib(f[3]),
                vram_total: mib(f[4]),
                temp_c: num(f[5]).map(round1),
                ..Gpu::default()
            })
        })
        .collect()
}

fn text(p: PathBuf) -> Option<String> {
    Some(std::fs::read_to_string(p).ok()?.trim().to_string())
}

fn suspended(device: &Path) -> bool {
    text(device.join("power/runtime_status")).as_deref() == Some("suspended")
}

/// The cards under `<sys>/class/drm`. Not NVIDIA's own driver (`nvidia-smi` reads it) and not
/// plain screens (simpledrm, virtual outputs).
pub fn read_drm(sys: &Path) -> Vec<Gpu> {
    std::fs::read_dir(sys.join("class/drm"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_string();
            name.strip_prefix("card")?.parse::<u32>().ok()?;
            read_card(&name, &e.path().join("device"))
        })
        .collect()
}

fn read_card(card: &str, dev: &Path) -> Option<Gpu> {
    let last = |p: PathBuf| Some(p.canonicalize().ok()?.file_name()?.to_str()?.to_string());
    let driver = last(dev.join("driver")).unwrap_or_default();
    let amd = dev.join("gpu_busy_percent").exists();
    let none = ["nvidia", "simple-framebuffer", "vkms", "evdi"];
    if none.contains(&driver.as_str()) || (driver.is_empty() && !amd) {
        return None;
    }
    let vendor = text(dev.join("vendor")).unwrap_or_default();
    let name = match vendor.as_str() {
        _ if amd || vendor == "0x1002" => text(dev.join("product_name"))
            .map(|t| t.chars().take(48).collect::<String>())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| "AMD graphics".into()),
        "0x8086" => "Intel graphics".into(),
        "0x10de" => format!("NVIDIA graphics ({driver})"),
        _ => format!("Graphics ({driver})"),
    };
    let mut g = Gpu {
        id: last(dev.to_path_buf())
            .filter(|a| a.matches(':').count() == 2)
            .unwrap_or_else(|| card.to_string()),
        name,
        from_programs: !amd,
        ..Gpu::default()
    };
    if amd {
        // Only a card with its own number can be asleep here: the small ones nap between frames.
        if suspended(dev) {
            g.asleep = true;
            return Some(g);
        }
        let bytes = |n: &str| text(dev.join(n)).and_then(|t| t.parse().ok()).unwrap_or(0);
        let busy: f64 = text(dev.join("gpu_busy_percent"))?.parse().ok()?;
        g.busy = round1(busy.clamp(0.0, 100.0));
        g.vram_used = bytes("mem_info_vram_used");
        g.vram_total = bytes("mem_info_vram_total");
    }
    g.temp_c = std::fs::read_dir(dev.join("hwmon"))
        .into_iter()
        .flatten()
        .flatten()
        .find_map(|h| read_temp(&h.path().join("temp1_input")));
    Some(g)
}

async fn read_nvidia() -> Vec<Gpu> {
    let run = tokio::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=pci.bus_id,name,utilization.gpu,memory.used,memory.total,temperature.gpu",
            "--format=csv,noheader,nounits",
        ])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    match tokio::time::timeout(NVIDIA_TIMEOUT, run).await {
        Ok(Ok(out)) if out.status.success() => parse_nvidia(&String::from_utf8_lossy(&out.stdout)),
        _ => Vec::new(),
    }
}

/// Two cards of one name become "AMD graphics 1" and "AMD graphics 2".
fn name_apart(cards: &mut [Gpu]) {
    let names: Vec<String> = cards.iter().map(|g| g.name.clone()).collect();
    for (i, g) in cards.iter_mut().enumerate() {
        let same = |list: &[String]| list.iter().filter(|n| **n == names[i]).count();
        if same(&names) > 1 {
            g.name = format!("{} {}", names[i], same(&names[..=i]));
        }
    }
}

/// The machine's cards from one reading to the next.
#[derive(Default)]
pub struct Cards {
    programs: Programs,
    /// NVIDIA cards seen awake, by address.
    names: HashMap<String, String>,
}

impl Cards {
    /// Every card, by address: the built-in one first.
    pub async fn read(&mut self, proc_root: &Path, sys_root: &Path) -> Vec<Gpu> {
        let mut cards = read_drm(sys_root);
        if cards.iter().any(|g| g.from_programs) {
            self.programs.read(proc_root);
            for g in cards.iter_mut().filter(|g| g.from_programs) {
                let address = if g.id.contains(':') { &g.id } else { "" };
                (g.busy, g.vram_used) = self.programs.card(address);
            }
        }
        cards.extend(self.nvidia(proc_root, sys_root).await);
        cards.sort_by(|a, b| a.id.cmp(&b.id));
        name_apart(&mut cards);
        cards
    }

    async fn nvidia(&mut self, proc_root: &Path, sys_root: &Path) -> Vec<Gpu> {
        let driver = proc_root.join("driver/nvidia");
        if !driver.exists() {
            return Vec::new();
        }
        // Asking about a card that is powered off would wake it, every two seconds.
        let ids: Vec<String> = std::fs::read_dir(driver.join("gpus"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        let devices = sys_root.join("bus/pci/devices");
        if !ids.is_empty() && ids.iter().all(|id| suspended(&devices.join(id))) {
            let name = |id: &String| self.names.get(id).cloned();
            return ids
                .iter()
                .map(|id| Gpu {
                    id: id.clone(),
                    name: name(id).unwrap_or_else(|| "NVIDIA graphics".into()),
                    asleep: true,
                    ..Gpu::default()
                })
                .collect();
        }
        let cards = read_nvidia().await;
        for g in &cards {
            self.names.insert(g.id.clone(), g.name.clone());
        }
        cards
    }
}

/// The one card for a place with room for one: the busiest, the built-in one when all rest.
pub fn busiest(cards: &[Gpu]) -> Option<&Gpu> {
    cards.iter().reduce(|a, b| {
        if b.busy > a.busy || (a.asleep && !b.asleep) {
            b
        } else {
            a
        }
    })
}

#[cfg(test)]
#[path = "gpu_tests.rs"]
mod tests;
