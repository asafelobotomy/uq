//! The login check for the Documents portal (portal.rs): it answers, or it doesn't.

use uq_core::test_bus::private_bus;

struct Documents;

#[zbus::interface(name = "org.freedesktop.portal.Documents")]
impl Documents {
    #[zbus(name = "GetMountPoint")]
    fn get_mount_point(&self) -> Vec<u8> {
        b"/run/user/1000/doc\0".to_vec()
    }
}

#[tokio::test]
async fn portal_check_sees_a_missing_and_a_working_portal() {
    let bus = private_bus();
    let conn = zbus::connection::Builder::address(bus.address.as_str())
        .build()
        .await
        .unwrap();
    // Nothing owns the name and nothing can be activated: the check fails.
    assert!(uqd::portal::answers(&conn).await.is_err());
    let _portal = zbus::connection::Builder::address(bus.address.as_str())
        .name("org.freedesktop.portal.Documents")
        .serve_at("/org/freedesktop/portal/documents", Documents)
        .build()
        .await
        .unwrap();
    uqd::portal::answers(&conn).await.unwrap();
}
