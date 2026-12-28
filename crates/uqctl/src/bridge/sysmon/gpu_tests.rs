use super::*;
use std::fs;
use std::os::unix::fs::symlink;

/// A PCI card at `id` with `driver`, as `/sys/class/drm/<card>` shows it.
fn card(sys: &Path, card: &str, id: &str, vendor: &str, driver: &str) -> PathBuf {
    let pci = sys.join("devices").join(id);
    let drv = sys.join("drivers").join(driver);
    fs::create_dir_all(pci.join("power")).unwrap();
    fs::create_dir_all(&drv).unwrap();
    fs::create_dir_all(sys.join("class/drm").join(card)).unwrap();
    fs::create_dir_all(sys.join("bus/pci/devices")).unwrap();
    fs::write(pci.join("vendor"), format!("{vendor}\n")).unwrap();
    fs::write(pci.join("power/runtime_status"), "active\n").unwrap();
    symlink(&drv, pci.join("driver")).unwrap();
    symlink(&pci, sys.join("class/drm").join(card).join("device")).unwrap();
    symlink(&pci, sys.join("bus/pci/devices").join(id)).unwrap();
    pci
}

#[test]
fn nvidia_lines() {
    let g = parse_nvidia(
        "00000000:01:00.0, NVIDIA GeForce GTX 1060, 37, 1024, 6144, 51\n\
         00000000:0A:00.0, NVIDIA T400, 90, [N/A], 4096, [N/A]\n",
    );
    assert_eq!(g.len(), 2);
    assert_eq!(g[0].id, "0000:01:00.0", "as the kernel writes it");
    assert_eq!(g[0].name, "NVIDIA GeForce GTX 1060");
    assert_eq!((g[0].vram_used, g[0].temp_c), (1024 << 20, Some(51.0)));
    assert_eq!(
        (g[1].busy, g[1].vram_used, g[1].vram_total, g[1].temp_c),
        (90.0, 0, 4096 << 20, None)
    );
    for bad in ["", "No devices were found\n", "id, x, nan, 1, 1, 1\n"] {
        assert_eq!(parse_nvidia(bad), []);
    }
}

#[tokio::test]
async fn amd_cards_and_one_asleep() {
    let d = tempfile::tempdir().unwrap();
    let sys = d.path();
    let a = card(sys, "card1", "0000:03:00.0", "0x1002", "amdgpu");
    fs::create_dir_all(a.join("hwmon/hwmon3")).unwrap();
    for (f, v) in [
        ("gpu_busy_percent", "42\n"),
        ("mem_info_vram_used", "1000\n"),
        ("mem_info_vram_total", "4000\n"),
        ("hwmon/hwmon3/temp1_input", "61000\n"),
    ] {
        fs::write(a.join(f), v).unwrap();
    }
    fs::create_dir_all(sys.join("class/drm/card1-DP-1")).unwrap();
    let g = &read_drm(sys)[..];
    assert_eq!(g.len(), 1);
    assert_eq!(
        (
            g[0].name.as_str(),
            g[0].busy,
            g[0].vram_total,
            g[0].temp_c,
            g[0].from_programs
        ),
        ("AMD graphics", 42.0, 4000, Some(61.0), false)
    );

    let b = card(sys, "card0", "0000:0b:00.0", "0x1002", "amdgpu");
    fs::write(b.join("gpu_busy_percent"), "99\n").unwrap();
    fs::write(b.join("power/runtime_status"), "suspended\n").unwrap();
    let g = Cards::default().read(&sys.join("proc"), sys).await;
    assert_eq!(
        (g[0].name.as_str(), g[1].name.as_str()),
        ("AMD graphics 1", "AMD graphics 2")
    );
    assert!(g[1].asleep && g[1].busy == 0.0);
    assert_eq!(busiest(&g), Some(&g[0]));
    assert_eq!(read_drm(&sys.join("none")), []);
}

/// A laptop with an Intel and an NVIDIA card. The NVIDIA one sleeps, so `nvidia-smi` isn't run
/// and the test needs none.
#[tokio::test]
async fn hybrid_laptop() {
    let d = tempfile::tempdir().unwrap();
    let (proc_root, sys) = (d.path().join("proc"), d.path().join("sys"));
    let nv = card(&sys, "card0", "0000:01:00.0", "0x10de", "nvidia");
    card(&sys, "card1", "0000:00:02.0", "0x8086", "i915");
    fs::write(nv.join("power/runtime_status"), "suspended\n").unwrap();
    fs::create_dir_all(proc_root.join("driver/nvidia/gpus/0000:01:00.0")).unwrap();
    let p = proc_root.join("1280");
    fs::create_dir_all(p.join("fd")).unwrap();
    fs::create_dir_all(p.join("fdinfo")).unwrap();
    symlink("/dev/dri/renderD128", p.join("fd/51")).unwrap();
    let info = |ns: u64| {
        fs::write(
            p.join("fdinfo/51"),
            format!(
                "drm-driver:\ti915\ndrm-client-id:\t37\ndrm-pdev:\t0000:00:02.0\n\
                 drm-resident-system0:\t8 KiB\ndrm-engine-render:\t{ns} ns\n"
            ),
        )
        .unwrap()
    };
    info(1000);
    let mut cards = Cards::default();
    let g = cards.read(&proc_root, &sys).await;
    assert_eq!(g.len(), 2);
    assert_eq!((g[0].name.as_str(), g[0].busy), ("Intel graphics", 0.0));
    assert_eq!((g[1].name.as_str(), g[1].asleep), ("NVIDIA graphics", true));

    info(3_600_000_000_000);
    tokio::time::sleep(Duration::from_millis(5)).await;
    let g = cards.read(&proc_root, &sys).await;
    assert_eq!((g[0].busy, g[0].vram_used), (100.0, 8192));
    assert_eq!(
        busiest(&g).unwrap().name,
        "Intel graphics",
        "the card at work, not the sleeping one"
    );
}

#[test]
fn the_busiest_card() {
    let g = |name: &str, busy, asleep| Gpu {
        name: name.into(),
        busy,
        asleep,
        ..Gpu::default()
    };
    let name = |list: &[Gpu]| busiest(list).map(|g| g.name.clone());
    assert_eq!(name(&[]), None);
    let rest = [g("intel", 0.0, false), g("nvidia", 0.0, false)];
    assert_eq!(name(&rest).as_deref(), Some("intel"));
    let game = [g("intel", 9.0, false), g("nvidia", 64.0, false)];
    assert_eq!(name(&game).as_deref(), Some("nvidia"));
    let off = [g("amd", 0.0, true), g("other", 0.0, false)];
    assert_eq!(name(&off).as_deref(), Some("other"));
}
