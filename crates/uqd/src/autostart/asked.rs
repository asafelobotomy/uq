//! Starting and stopping one startup app from the Startup page.

use super::{SharedRunner, run_now, stop_now};
use crate::dbus::{SharedDesktop, UqError};
use crate::service::Event;

/// Start a startup app now, outside the once-per-login plan and with no delay.
pub async fn run_by_id(
    desktop: &SharedDesktop,
    runner: &SharedRunner,
    id: &str,
) -> Result<(), UqError> {
    let (plan, env, events) = {
        let d = desktop.lock().await;
        let (plan, env) = d.autostart_plan();
        (plan, env, d.events.clone())
    };
    let Some(entry) = plan.iter().find(|e| e.id == id) else {
        return Err(UqError::InvalidArgument("that isn't a startup app".into()));
    };
    let emit = move || {
        let _ = events.send(Event::AutostartChanged);
    };
    if run_now(runner, entry, env, None, emit).await {
        Ok(())
    } else {
        Err(UqError::Conflict(
            "It can't be started now: it is turned off, already running, or can't run here.".into(),
        ))
    }
}

/// Stop a startup app that is running.
pub async fn stop_by_id(
    desktop: &SharedDesktop,
    runner: &SharedRunner,
    id: &str,
) -> Result<(), UqError> {
    let events = desktop.lock().await.events.clone();
    let emit = move || {
        let _ = events.send(Event::AutostartChanged);
    };
    if stop_now(runner, id, emit).await {
        Ok(())
    } else {
        Err(UqError::Conflict("That app isn't running.".into()))
    }
}
