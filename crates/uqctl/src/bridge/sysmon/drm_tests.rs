use super::*;

/// Hyprland's own on an Intel UHD 630 (i915, kernel 7.3), its render time and memory filled in.
fn i915(id: u64, render: u64, kib: u64) -> String {
    format!(
        "pos:\t0\ndrm-driver:\ti915\ndrm-client-id:\t{id}\ndrm-pdev:\t0000:00:02.0\n\
         drm-total-system0:\t219548 KiB\ndrm-resident-system0:\t{kib} KiB\n\
         drm-resident-stolen-system0:\t0\ndrm-engine-render:\t{render} ns\n\
         drm-engine-copy:\t0 ns\ndrm-engine-video:\t0 ns\n"
    )
}

#[test]
fn fdinfo_of_each_driver() {
    let c = parse(&i915(37, 33117734550, 1024)).unwrap();
    assert_eq!((c.id, c.pdev.as_str()), (37, "0000:00:02.0"));
    assert_eq!((c.ns["render"], c.memory), (33117734550, 1 << 20));
    assert_eq!(parse("pos:\t0\nflags:\t02100002\n"), None, "NVIDIA's own");
    let c = parse(
        "drm-driver:\txe\ndrm-client-id:\t3\ndrm-cycles-rcs:\t100\ndrm-total-cycles-rcs:\t1000\n\
         drm-engine-capacity-rcs:\t1\ndrm-resident-system:\t9 MiB\ndrm-resident-local0:\t2 MiB\n",
    )
    .unwrap();
    assert_eq!((c.cycles["rcs"], c.total["rcs"]), (100, 1000));
    assert!(c.ns.is_empty());
    assert_eq!(c.memory, 2 << 20, "the card's own memory first");
}

#[test]
fn adds_up_each_client_once() {
    let clients = |list: &[String]| -> Clients {
        list.iter()
            .map(|t| parse(t).unwrap())
            .map(|c| ((c.pdev.clone(), c.id), c))
            .collect()
    };
    let p = Programs {
        before: clients(&[i915(7, 1_000_000, 0), i915(8, 0, 0)]),
        // 2 ms and 1 ms of 10 ms; client 9 is new, so its past doesn't count.
        now: clients(&[
            i915(7, 3_000_000, 4),
            i915(8, 1_000_000, 4),
            i915(9, 9_000_000, 4),
        ]),
        elapsed: 10_000_000,
        ..Programs::default()
    };
    assert_eq!(p.card("0000:00:02.0"), (30.0, 3 * 4096));
    assert_eq!(p.card("0000:03:00.0"), (0.0, 0), "another card");
    assert_eq!(Programs::default().card(""), (0.0, 0));

    let xe = |ran: u64, of: u64| {
        format!("drm-client-id:\t3\ndrm-cycles-rcs:\t{ran}\ndrm-total-cycles-rcs:\t{of}\n")
    };
    let p = Programs {
        before: clients(&[xe(100, 1000)]),
        now: clients(&[xe(350, 2000)]),
        elapsed: 5,
        ..Programs::default()
    };
    assert_eq!(p.card(""), (25.0, 0));
}

#[test]
fn finds_card_files_and_looks_again_now_and_then() {
    let d = tempfile::tempdir().unwrap();
    let open = |pid: &str, fd: &str, target: &str, info: &str| {
        let p = d.path().join(pid);
        std::fs::create_dir_all(p.join("fd")).unwrap();
        std::fs::create_dir_all(p.join("fdinfo")).unwrap();
        std::os::unix::fs::symlink(target, p.join("fd").join(fd)).unwrap();
        std::fs::write(p.join("fdinfo").join(fd), info).unwrap();
    };
    open("1280", "51", "/dev/dri/renderD128", &i915(37, 0, 4));
    open("1280", "22", "/dev/dri/renderD129", "pos:\t0\n");
    open("1280", "3", "/dev/null", "pos:\t0\n");
    open("self", "4", "/dev/dri/renderD128", &i915(99, 0, 4));
    let mut p = Programs::default();
    p.read(d.path());
    assert_eq!(p.files, [d.path().join("1280/fdinfo/51")]);
    // An hour of work between two readings a moment apart: all of the time.
    std::fs::write(&p.files[0], i915(37, 3_600_000_000_000, 4)).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    p.read(d.path());
    assert_eq!(p.card("0000:00:02.0"), (100.0, 4096));
    // A new program is found on a later look.
    open("1409", "31", "/dev/dri/renderD128", &i915(45, 0, 4));
    for _ in 0..LOOK_EVERY {
        p.read(d.path());
    }
    assert_eq!(p.files.len(), 2);
}
