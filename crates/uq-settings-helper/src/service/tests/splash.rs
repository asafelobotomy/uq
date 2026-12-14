//! The boot splash's file.

use super::*;

#[tokio::test]
async fn boot_splash_writes_checked_names_once() {
    let f = Fixture::new(true);
    f.helper
        .sync_boot_splash(":1.5", "forest", "dark", "contour")
        .await
        .unwrap();
    let path = f.path("etc/uq/boot-splash.conf");
    let body = fs::read_to_string(&path).unwrap();
    assert!(
        body.ends_with("theme=forest\nvariant=dark\nstyle=contour\n"),
        "{body}"
    );
    assert_eq!(f.checks(), [(":1.5".to_string(), Action::GreeterTheme)]);

    // The same values leave the file as it is, so the path unit doesn't redraw.
    let before = fs::metadata(&path).unwrap().modified().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    f.helper
        .sync_boot_splash(":1.5", "forest", "dark", "contour")
        .await
        .unwrap();
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), before);

    // Unshipped themes, bad variants and unknown styles are refused before polkit is asked.
    let n = f.checks().len();
    for (t, v, s) in [
        ("ghost", "dark", "orbit"),
        ("forest", "dim", "orbit"),
        ("forest", "dark", "../../etc"),
        ("forest", "dark", "sunset"),
        ("../x", "dark", "orbit"),
    ] {
        assert!(
            f.helper.sync_boot_splash(":1.5", t, v, s).await.is_err(),
            "{t} {v} {s}"
        );
    }
    assert_eq!(f.checks().len(), n);
    assert!(fs::read_to_string(&path).unwrap().contains("style=contour"));
}
