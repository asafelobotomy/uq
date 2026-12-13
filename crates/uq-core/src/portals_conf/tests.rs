use super::*;

const UQ: &str = include_str!("../../../../packaging/portal/uq-portals.conf");
const HYPRLAND: &str = "[preferred]\ndefault=hyprland;gtk\n";
const UQPORTAL_HEADER: &str = "# Written by uqportal enable. `uqportal disable` takes it away.";
const NOTIFY_HEADER: &str = "# managed by notify: routes portal notifications through notifd";

#[test]
fn a_file_both_programs_wrote_is_removed() {
    let user = format!(
        "{NOTIFY_HEADER}\n[preferred]\norg.freedesktop.impl.portal.FileChooser=uq\n\
         org.freedesktop.impl.portal.AppChooser=uq\ndefault=hyprland;gtk\n\
         org.freedesktop.impl.portal.Notification=gtk\n"
    );
    assert_eq!(migrate(&user, HYPRLAND, UQ), Migration::Remove);
}

#[test]
fn uqportals_own_file_is_removed() {
    let user = format!(
        "{UQPORTAL_HEADER}\n[preferred]\norg.freedesktop.impl.portal.FileChooser=uq\n\
         org.freedesktop.impl.portal.AppChooser=uq\ndefault=hyprland;gtk\n"
    );
    assert_eq!(migrate(&user, HYPRLAND, UQ), Migration::Remove);
    // A newer enable routes its permission, email, account, launcher and print dialogs too.
    let newer = format!(
        "{UQPORTAL_HEADER}\n[preferred]\norg.freedesktop.impl.portal.FileChooser=uq\n\
         org.freedesktop.impl.portal.AppChooser=uq\norg.freedesktop.impl.portal.Access=uq\n\
         org.freedesktop.impl.portal.Email=uq\norg.freedesktop.impl.portal.Account=uq\n\
         org.freedesktop.impl.portal.DynamicLauncher=uq\norg.freedesktop.impl.portal.Print=uq\n\
         default=hyprland;gtk\n"
    );
    assert_eq!(migrate(&newer, HYPRLAND, UQ), Migration::Remove);
    // Its fallback when Hyprland's file was missing too.
    assert_eq!(migrate(&user, "", UQ), Migration::Remove);
}

#[test]
fn notifys_fallback_default_counts_as_its_own() {
    let user = format!(
        "{NOTIFY_HEADER}\n[preferred]\ndefault=*\norg.freedesktop.impl.portal.Notification=gtk\n"
    );
    assert_eq!(migrate(&user, "", UQ), Migration::Remove);
}

#[test]
fn a_file_neither_program_wrote_is_left() {
    let user = "[preferred]\ndefault=hyprland;gtk\norg.freedesktop.impl.portal.FileChooser=uq\n";
    assert_eq!(migrate(user, HYPRLAND, UQ), Migration::Leave);
}

#[test]
fn nothing_is_done_without_uqs_file() {
    let user = format!("{NOTIFY_HEADER}\n[preferred]\ndefault=hyprland;gtk\n");
    assert_eq!(migrate(&user, HYPRLAND, ""), Migration::Leave);
}

#[test]
fn the_persons_lines_go_over_uqs_routing() {
    let user = format!(
        "{UQPORTAL_HEADER}\n[preferred]\norg.freedesktop.impl.portal.FileChooser=uq\n\
         org.freedesktop.impl.portal.AppChooser=uq\ndefault=hyprland;gtk\n\
         # KDE's dialog for screenshots\norg.freedesktop.impl.portal.Screenshot=kde\n\
         org.freedesktop.impl.portal.Secret=kwallet\n"
    );
    let Migration::Replace(text) = migrate(&user, HYPRLAND, UQ) else {
        panic!("expected a replacement");
    };
    assert!(text.starts_with(MOVED_MARK));
    assert!(text.ends_with(
        "org.freedesktop.impl.portal.Notification=uqd\n\
         org.freedesktop.impl.portal.Inhibit=uqd\n\
         # KDE's dialog for screenshots\n\
         org.freedesktop.impl.portal.Screenshot=kde\n\
         org.freedesktop.impl.portal.Secret=kwallet\n"
    ));
    assert!(!text.contains("Secret=gnome-keyring"));
    // uQ's own routing stays: the uqportal lines in the old file were the programs', not theirs.
    assert!(text.contains("org.freedesktop.impl.portal.FileChooser=uq;gtk\n"));
    assert!(text.contains("org.freedesktop.impl.portal.Background=uqd\n"));
    assert_eq!(text.matches("[preferred]").count(), 1);
}

#[test]
fn a_changed_notification_route_is_the_persons() {
    let user = format!(
        "{NOTIFY_HEADER}\n[preferred]\ndefault=hyprland;gtk\n\
         org.freedesktop.impl.portal.Notification=kde\n"
    );
    let Migration::Replace(text) = migrate(&user, HYPRLAND, UQ) else {
        panic!("expected a replacement");
    };
    assert!(text.ends_with("org.freedesktop.impl.portal.Notification=kde\n"));
    assert!(!text.contains("Notification=gtk"));
}

#[test]
fn own_lines_go_into_preferred_before_a_later_group() {
    let base = "[preferred]\ndefault=hyprland\n\n[other]\nx=1\n";
    let user = format!("{NOTIFY_HEADER}\n[preferred]\norg.freedesktop.impl.portal.Print=kde\n");
    assert_eq!(
        migrate(&user, HYPRLAND, base),
        Migration::Replace(format!(
            "{MOVED_MARK}\n[preferred]\ndefault=hyprland\norg.freedesktop.impl.portal.Print=kde\n\n\
             [other]\nx=1\n"
        ))
    );
}

#[test]
fn uq_in_the_desktop_list() {
    assert!(lists_uq("uQ:Hyprland"));
    assert!(lists_uq("Hyprland:uq"));
    assert!(!lists_uq("Hyprland"));
    assert!(!lists_uq(""));
}

#[test]
fn uqs_file_routes_what_uq_serves() {
    let keys: Vec<(&str, &str)> = UQ
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with('['))
        .filter_map(key_value)
        .collect();
    let get = |k: &str| keys.iter().find(|(key, _)| *key == k).map(|(_, v)| *v);
    assert_eq!(get("default"), Some("hyprland;gtk"));
    assert_eq!(
        get("org.freedesktop.impl.portal.FileChooser"),
        Some("uq;gtk")
    );
    assert_eq!(
        get("org.freedesktop.impl.portal.AppChooser"),
        Some("uq;gtk")
    );
    assert_eq!(get("org.freedesktop.impl.portal.Background"), Some("uqd"));
    // Everything uqportal serves goes to it, as `uqportal enable` would route it.
    for k in UQPORTAL_KEYS {
        assert_eq!(get(&format!("{PREFIX}{k}")), Some("uq;gtk"), "{k}");
    }
    let mut names: Vec<&str> = keys.iter().map(|(k, _)| *k).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), keys.len(), "a key twice");
}

#[test]
fn what_goes_to_uqd_is_what_uqd_portal_offers() {
    let portal = include_str!("../../../../packaging/portal/uqd.portal");
    let offered: Vec<&str> = portal
        .lines()
        .find_map(|l| l.strip_prefix("Interfaces="))
        .unwrap()
        .split(';')
        .filter(|s| !s.is_empty())
        .collect();
    let routed: Vec<&str> = UQ
        .lines()
        .filter_map(key_value)
        .filter(|(_, v)| v.split(';').next() == Some("uqd"))
        .map(|(k, _)| k)
        .collect();
    assert!(!routed.is_empty());
    for k in &routed {
        assert!(
            offered.contains(k),
            "{k} goes to uqd, which doesn't offer it"
        );
    }
    for k in &offered {
        assert!(
            routed.contains(k),
            "uqd offers {k}, which uq-portals.conf doesn't route"
        );
    }
}
