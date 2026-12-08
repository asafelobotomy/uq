use super::*;

#[test]
fn namespace_patterns() {
    assert!(matches("", "org.gnome.desktop.interface"));
    assert!(matches("org.gnome.*", "org.gnome.desktop.interface"));
    assert!(matches("org.freedesktop.appearance", APPEARANCE));
    assert!(!matches(
        "org.freedesktop.appearance",
        "org.freedesktop.appearance2"
    ));
    assert!(!matches("org.kde.*", A11Y));
}

#[test]
fn accent_hex() {
    assert_eq!(rgb("#ff0000"), Some((1.0, 0.0, 0.0)));
    assert_eq!(rgb("#00ff0080"), Some((0.0, 1.0, 0.0)));
    let (r, g, b) = rgb("#d4737f").unwrap();
    assert!((r - 212.0 / 255.0).abs() < 1e-9 && (g - 115.0 / 255.0).abs() < 1e-9);
    assert!((b - 127.0 / 255.0).abs() < 1e-9);
    for bad in ["", "d4737f", "#d473", "#zz0000", "#ééé"] {
        assert_eq!(rgb(bad), None, "{bad}");
    }
}

#[test]
fn appearance_from_the_look() {
    let look = Look {
        dark: false,
        accent: Some((1.0, 0.5, 0.0)),
        reduce_motion: true,
    };
    let a: BTreeMap<&str, OwnedVariant> = appearance(&look).into_iter().collect();
    assert_eq!(a["color-scheme"], OwnedVariant::from(PREFER_LIGHT));
    assert_eq!(a["reduced-motion"], OwnedVariant::from(1u32));
    assert_eq!(a["accent-color"].value_signature().to_string(), "(ddd)");
    let (r, g, b): (f64, f64, f64) = a["accent-color"].clone().try_into().unwrap();
    assert_eq!((r, g, b), (1.0, 0.5, 0.0));
    let dark = Look {
        dark: true,
        accent: None,
        reduce_motion: false,
    };
    let a: BTreeMap<&str, OwnedVariant> = appearance(&dark).into_iter().collect();
    assert_eq!(a["color-scheme"], OwnedVariant::from(PREFER_DARK));
    assert_eq!(a["reduced-motion"], OwnedVariant::from(0u32));
    assert!(!a.contains_key("accent-color"));
}

#[tokio::test]
async fn read_all_filters_by_namespace() {
    let p = Portal::default();
    p.put(APPEARANCE, "color-scheme", OwnedVariant::from(1u32))
        .await;
    p.put("org.gnome.desktop.interface", "font-name", text("Inter 11"))
        .await;
    p.put(
        "org.gnome.desktop.privacy",
        "hide-identity",
        OwnedVariant::from(false),
    )
    .await;
    let store = p.store.lock().unwrap();
    let names = |n: &[&str]| {
        let n: Vec<String> = n.iter().map(|s| s.to_string()).collect();
        let mut v: Vec<String> = store.read_all(&n).into_keys().collect();
        v.sort();
        v
    };
    assert_eq!(names(&[]).len(), 3);
    assert_eq!(
        names(&["org.gnome.*"]),
        ["org.gnome.desktop.interface", "org.gnome.desktop.privacy"]
    );
    assert_eq!(names(&[APPEARANCE]), [APPEARANCE]);
    assert!(names(&["org.kde.kdeglobals.General"]).is_empty());
}

#[tokio::test]
async fn high_contrast_is_the_portals_contrast() {
    let p = Portal::default();
    p.put(A11Y, "high-contrast", OwnedVariant::from(true)).await;
    assert_eq!(
        p.get(APPEARANCE, "contrast"),
        Some(OwnedVariant::from(1u32))
    );
    assert_eq!(p.get(A11Y, "high-contrast"), Some(OwnedVariant::from(true)));
    p.put(A11Y, "high-contrast", OwnedVariant::from(false))
        .await;
    assert_eq!(
        p.get(APPEARANCE, "contrast"),
        Some(OwnedVariant::from(0u32))
    );
}

#[test]
fn a_value_set_twice_is_no_change() {
    let mut s = Store::default();
    assert!(s.set(APPEARANCE, "color-scheme", OwnedVariant::from(1u32)));
    assert!(!s.set(APPEARANCE, "color-scheme", OwnedVariant::from(1u32)));
    assert!(s.set(APPEARANCE, "color-scheme", OwnedVariant::from(2u32)));
}
