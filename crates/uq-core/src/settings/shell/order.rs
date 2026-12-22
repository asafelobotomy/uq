//! Which providers look=see>do_ asks, and in what order it shows them.

use super::{BUILTIN_PROVIDERS, ProviderPref};

/// The launcher's provider ids in display order: ids `prefs` lists first (in `prefs` order),
/// then the rest (builtins in [`BUILTIN_PROVIDERS`] order, then others sorted). Disabled ids
/// are dropped.
pub fn provider_order(prefs: &[ProviderPref], ids: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in prefs {
        if ids.contains(&p.id) && !out.contains(&p.id) {
            out.push(p.id.clone());
        }
    }
    let mut rest: Vec<&String> = ids.iter().filter(|i| !out.contains(i)).collect();
    rest.sort_by_key(|i| {
        (
            BUILTIN_PROVIDERS
                .iter()
                .position(|b| b == i)
                .unwrap_or(BUILTIN_PROVIDERS.len()),
            (*i).clone(),
        )
    });
    rest.dedup();
    out.extend(rest.into_iter().cloned());
    out.retain(|i| provider_enabled(prefs, i));
    out
}

/// True unless `id` is listed and disabled.
pub fn provider_enabled(prefs: &[ProviderPref], id: &str) -> bool {
    prefs.iter().find(|p| p.id == id).is_none_or(|p| p.enabled)
}
