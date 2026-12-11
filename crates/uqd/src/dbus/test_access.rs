//! What tests reach inside a served `DesktopIface`.

use super::*;

impl DesktopIface {
    /// The autostart runner, for tests that check what the shell told uqd (F39).
    pub fn runner(&self) -> &SharedRunner {
        &self.runner
    }

    /// The Inhibit portal's idle list, for tests that hold off idle without the portal.
    pub async fn idle_holds(&self) -> crate::inhibit::IdleHolds {
        self.desktop.lock().await.idle_holds()
    }
}
