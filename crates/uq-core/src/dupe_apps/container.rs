//! Apps exported from a Distrobox container: bindaru installs .deb and .rpm apps in its
//! `uq-ubuntu` and `uq-fedora` boxes and exports their launchers into
//! `~/.local/share/applications` as `<box>-<desktop id>.desktop`, named "<Name> (on <box>)", with
//! `Exec=/usr/bin/distrobox-enter -n <box> -- <cmd>`.

use super::collect::{Sources, launcher};
use super::{Install, Stack, keys};

/// The container a Distrobox launcher enters and the command it runs there, from its `Exec`
/// (`distrobox-enter -n BOX -- CMD` or `distrobox enter BOX -- CMD`).
pub fn distrobox_exec(exec: &str) -> Option<(String, String)> {
    let argv = crate::desktop_entry::parse_exec(exec).ok()?;
    let prog = argv.first()?.rsplit('/').next()?.to_string();
    let mut rest = match prog.as_str() {
        "distrobox-enter" => argv[1..].to_vec(),
        "distrobox" if argv.get(1).map(String::as_str) == Some("enter") => argv[2..].to_vec(),
        _ => return None,
    };
    let split = rest.iter().position(|a| a == "--");
    let cmd = split.map(|i| rest.split_off(i + 1)).unwrap_or_default();
    let mut name = None;
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-n" | "--name" => name = it.next().cloned(),
            "--" => break,
            a if !a.starts_with('-') && name.is_none() => name = Some(a.to_string()),
            _ => {}
        }
    }
    let cmd = cmd
        .first()
        .map(|c| c.rsplit('/').next().unwrap_or(c).to_string());
    Some((name?, cmd.unwrap_or_default()))
}

/// Every app exported from a Distrobox container into `user_apps`.
pub fn container(src: &Sources) -> Vec<Install> {
    let mut out = Vec::new();
    for p in std::fs::read_dir(&src.user_apps)
        .into_iter()
        .flatten()
        .flatten()
    {
        let path = p.path();
        let Some(l) = launcher(&path) else { continue };
        let Some((boxname, cmd)) = l.exec.as_deref().and_then(distrobox_exec) else {
            continue;
        };
        let id =
            l.id.strip_prefix(&format!("{boxname}-"))
                .unwrap_or(&l.id)
                .to_string();
        let name = l
            .name
            .strip_suffix(&format!(" (on {boxname})"))
            .unwrap_or(&l.name)
            .to_string();
        let mut ks = vec![keys::norm(&name), keys::id_key(&id), keys::norm(&cmd)];
        if let Some(w) = &l.wm_class {
            ks.push(keys::norm(w));
        }
        out.push(Install {
            stack: Stack::Container,
            id: path.to_string_lossy().into_owned(),
            name,
            version: String::new(),
            desktop_id: id,
            icon: l.icon.clone(),
            origin: boxname,
            verified: false,
            user: true,
            keys: keys::clean(ks),
        });
    }
    out
}
