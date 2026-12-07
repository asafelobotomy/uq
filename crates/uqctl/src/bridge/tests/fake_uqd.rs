//! A uqd on a private bus: owns `org.uq.Desktop1`, never answers `GetTheme` or `RecordLaunch`,
//! and sends whatever signals a test asks for. Calls it doesn't serve fail at once.

use crate::bridge::uqd::NAME;
use uq_core::test_bus::{Bus, private_bus};

const PATH: &str = "/org/uq/Desktop1";

struct Silent;

#[zbus::interface(name = "org.uq.Desktop1")]
impl Silent {
    async fn get_theme(&self) -> (String, String, String) {
        std::future::pending().await
    }

    async fn record_launch(&self, _id: String) {
        std::future::pending::<()>().await
    }
}

pub(crate) struct FakeUqd {
    pub bus: Bus,
    conn: zbus::Connection,
}

impl FakeUqd {
    pub async fn start() -> FakeUqd {
        let bus = private_bus();
        let conn = zbus::connection::Builder::address(bus.address.as_str())
            .serve_at(PATH, Silent)
            .name(NAME)
            .build()
            .await
            .unwrap();
        FakeUqd { bus, conn }
    }

    pub fn addr(&self) -> &str {
        &self.bus.address
    }

    /// Send `member` with `body` as uqd's signal.
    pub async fn emit<B>(&self, member: &str, body: &B)
    where
        B: serde::Serialize + zbus::zvariant::DynamicType,
    {
        self.conn
            .emit_signal(None::<zbus::names::BusName<'_>>, PATH, NAME, member, body)
            .await
            .unwrap();
    }
}
