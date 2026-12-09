use super::*;
use crate::settings_portal::text;
use zbus::Variant;

fn owned(v: Variant<'_>) -> OwnedVariant {
    v.try_into_owned().unwrap()
}

fn button(
    label: &str,
    action: &str,
    target: Option<Variant<'static>>,
) -> HashMap<String, Variant<'static>> {
    let mut b = HashMap::from([
        ("label".to_string(), Variant::from(label.to_string())),
        ("action".to_string(), Variant::from(action.to_string())),
    ]);
    if let Some(t) = target {
        b.insert("target".into(), t);
    }
    b
}

#[test]
fn the_gtk_shape() {
    let n: Vardict = HashMap::from([
        ("title".to_string(), text("New message")),
        ("body".to_string(), text("Hello")),
        ("priority".to_string(), text("urgent")),
        ("default-action".to_string(), text("app.open")),
        (
            "default-action-target".to_string(),
            owned(Variant::from(7u32)),
        ),
        (
            "buttons".to_string(),
            owned(Variant::from(vec![
                button(
                    "Reply",
                    "app.reply",
                    Some(Variant::from("thread-1".to_string())),
                ),
                button("Mark read", "mark-read", None),
                button("No action", "", None),
            ])),
        ),
        (
            "icon".to_string(),
            owned(Variant::from((
                "themed",
                Variant::from(vec!["mail-unread", "mail"]),
            ))),
        ),
    ]);
    let s = shape("org.example.Mail", &n);
    assert_eq!(s.summary, "New message");
    assert_eq!(s.body, "Hello");
    assert_eq!(s.icon, "mail-unread");
    assert_eq!(
        s.actions,
        ["default", "", "button-0", "Reply", "button-1", "Mark read"]
    );
    assert_eq!(s.hints["desktop-entry"], text("org.example.Mail"));
    assert_eq!(s.hints["urgency"], OwnedVariant::from(2u8));
    assert_eq!(
        s.runs[DEFAULT],
        Action {
            name: "app.open".into(),
            target: Some(OwnedVariant::from(7u32))
        }
    );
    assert_eq!(s.runs["button-0"].target, Some(text("thread-1")));
    assert_eq!(s.runs["button-1"].name, "mark-read");
    assert_eq!(s.runs.len(), 3);
    assert!(!s.as_new);
}

#[test]
fn defaults_for_a_bare_notification() {
    let s = shape("", &HashMap::new());
    assert_eq!(
        (s.summary.as_str(), s.body.as_str(), s.icon.as_str()),
        ("", "", "")
    );
    assert!(s.actions.is_empty() && s.runs.is_empty());
    assert_eq!(s.hints["urgency"], OwnedVariant::from(1u8));
    assert_eq!(s.hints["desktop-entry"], text(""));
}

#[test]
fn version_2_keys() {
    let n: Vardict = HashMap::from([
        (
            "markup-body".to_string(),
            text("<b>Bold</b> &amp; <a href=\"x\">link</a>"),
        ),
        ("category".to_string(), text("im.received")),
        (
            "display-hint".to_string(),
            owned(Variant::from(vec![
                "transient",
                "show-as-new",
                "persistent",
            ])),
        ),
        ("priority".to_string(), text("low")),
        (
            "icon".to_string(),
            owned(Variant::from(("file", Variant::from("/tmp/i.png")))),
        ),
    ]);
    let s = shape("a.b", &n);
    assert_eq!(s.body, "Bold & link");
    assert_eq!(s.hints["category"], text("im.received"));
    assert_eq!(s.hints["transient"], OwnedVariant::from(true));
    assert_eq!(s.hints["resident"], OwnedVariant::from(true));
    assert_eq!(s.hints["urgency"], OwnedVariant::from(0u8));
    assert_eq!(s.icon, "/tmp/i.png");
    assert!(s.as_new);
    // A plain icon name, and body over markup-body.
    let n: Vardict = HashMap::from([
        ("icon".to_string(), text("dialog-information")),
        ("body".to_string(), text("plain")),
        ("markup-body".to_string(), text("<i>marked</i>")),
    ]);
    let s = shape("a.b", &n);
    assert_eq!(
        (s.icon.as_str(), s.body.as_str()),
        ("dialog-information", "plain")
    );
}

#[test]
fn markup_to_plain_text() {
    assert_eq!(
        plain("a &lt;b&gt; &quot;c&quot; &apos;d&apos;"),
        "a <b> \"c\" 'd'"
    );
    assert_eq!(plain("<i>x</i><br/>y"), "xy");
    assert_eq!(plain("&amp;lt;"), "&lt;");
}

#[test]
fn app_object_paths() {
    assert_eq!(app_path("org.example.App"), "/org/example/App");
    assert_eq!(app_path("io.foo-bar.Baz"), "/io/foo_bar/Baz");
    assert!(bus_name_ok("org.example.App"));
    assert!(!bus_name_ok(""));
    assert!(!bus_name_ok(":1.42"));
}

#[test]
fn icon_files_come_and_go() {
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("src.png");
    std::fs::write(&src, b"\x89PNG fake").unwrap();
    let icons = IconDir::new(d.path().join("icons"));
    let fd = std::os::fd::OwnedFd::from(std::fs::File::open(&src).unwrap());
    let path = icons.store("icon-1", fd).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"\x89PNG fake");
    icons.remove(&path);
    assert!(!std::path::Path::new(&path).exists());
    // Only its own files.
    icons.remove(src.to_str().unwrap());
    assert!(src.exists());
    // An earlier uqd's icons are cleared.
    std::fs::create_dir_all(d.path().join("icons")).unwrap();
    std::fs::write(d.path().join("icons/old"), "x").unwrap();
    IconDir::new(d.path().join("icons"));
    assert!(!d.path().join("icons/old").exists());
}
