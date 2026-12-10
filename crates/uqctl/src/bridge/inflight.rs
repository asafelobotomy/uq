//! Which calls hold the bridge's request slots, so a "busy" spell can say what filled them
//! (SHELL-003 on its own names no culprit).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub(crate) struct InFlight {
    calls: Mutex<BTreeMap<String, usize>>,
    /// Set by the first refusal of a busy spell, cleared by the next accepted call.
    refusing: AtomicBool,
}

/// Counts one call as in flight until dropped.
pub(crate) struct Slot {
    owner: Arc<InFlight>,
    call: String,
}

impl InFlight {
    pub(crate) fn start(self: &Arc<Self>, call: &str) -> Slot {
        self.refusing.store(false, Ordering::Relaxed);
        *self.lock().entry(call.to_owned()).or_default() += 1;
        Slot {
            owner: self.clone(),
            call: call.to_owned(),
        }
    }

    /// On a refusal: the calls holding the slots, most first (`GetTheme ×40, Dispatch ×24`),
    /// once per busy spell; `None` for the rest of the spell.
    pub(crate) fn refused(&self) -> Option<String> {
        if self.refusing.swap(true, Ordering::Relaxed) {
            return None;
        }
        let mut held: Vec<(String, usize)> =
            self.lock().iter().map(|(c, n)| (c.clone(), *n)).collect();
        held.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Some(
            held.iter()
                .map(|(c, n)| format!("{c} ×{n}"))
                .collect::<Vec<_>>()
                .join(", "),
        )
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, usize>> {
        self.calls.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut calls = self.owner.lock();
        if let Some(n) = calls.get_mut(&self.call) {
            *n -= 1;
            if *n == 0 {
                calls.remove(&self.call);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_calls_once_per_busy_spell() {
        let f = Arc::new(InFlight::default());
        let a = f.start("GetTheme");
        let _b = f.start("GetTheme");
        let _c = f.start("Dispatch");
        assert_eq!(f.refused().as_deref(), Some("GetTheme ×2, Dispatch ×1"));
        assert_eq!(f.refused(), None, "logged once per spell");
        drop(a);
        let _d = f.start("Launch");
        assert_eq!(
            f.refused().as_deref(),
            Some("Dispatch ×1, GetTheme ×1, Launch ×1")
        );
    }
}
