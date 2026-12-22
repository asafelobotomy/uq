//! Problems › Drive health (uq_core::drive_health): every drive, how it is doing by its own
//! account, and "Check now". uqd gives the warning; this only shows.

use std::time::Duration;

use serde_json::{Value, json};
use uq_core::drive_health::udisks::{self, Ask};
use uq_core::drive_health::{self, Report};

use crate::pages::sysbus::{self, Service, SystemBus, failure};

pub const UDISKS: Service = Service {
    name: "Drive health",
    package: "udisks2",
};
/// A sleeping disk takes a while to wake up and answer.
const CHECK_TIMEOUT: Duration = Duration::from_secs(60);

pub struct Drives {
    system: SystemBus,
}

impl Drives {
    pub fn new(system: SystemBus) -> Drives {
        Drives { system }
    }

    /// Have every drive read its health again.
    pub async fn check(&self) -> zbus::Result<()> {
        let conn = self.system.conn().await?;
        match tokio::time::timeout(CHECK_TIMEOUT, udisks::read(&conn, Ask::Now)).await {
            Ok(r) => sysbus::settle(r, &UDISKS),
            Err(_) => Err(failure("a drive didn't answer in time")),
        }
    }

    /// `{available, drives}`, or the "not available" block.
    pub async fn state(&self) -> Value {
        let read = async {
            let conn = self.system.conn().await?;
            udisks::read(&conn, Ask::No).await
        };
        match sysbus::within(read).await {
            Ok(list) => {
                let list: Vec<Report> = list.into_iter().map(drive_health::grade).collect();
                json!({"available": true, "drives": list})
            }
            Err(e) => sysbus::read_error(&e, &UDISKS),
        }
    }
}
