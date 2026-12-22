//! The power mode, for profiles and quick settings.

use super::*;

impl Desktop {
    /// The current power mode; `Timeout` when the power service doesn't answer in time.
    pub(crate) async fn power_active(&self) -> Result<String, PowerError> {
        tokio::time::timeout(self.power_timeout, self.power.active())
            .await
            .unwrap_or(Err(PowerError::Timeout))
    }

    /// Set the power mode; `Timeout` when the power service doesn't answer in time.
    pub(crate) async fn power_set(&self, mode: &str) -> Result<(), PowerError> {
        tokio::time::timeout(self.power_timeout, self.power.set_active(mode))
            .await
            .unwrap_or(Err(PowerError::Timeout))
    }
}
