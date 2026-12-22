//! The clock's subscribed calendars (iCalendar addresses the user picked): fetched while the
//! clock is on the bar and one is chosen, read by `uq_core::ics`, and sent as the events of the
//! next year. A calendar's address often holds its secret, so it is never logged.

use super::feeds::{self, FeedLoop, Source};
use futures_util::StreamExt;
use jiff::ToSpan;
use serde_json::{Value, json};
use std::time::Duration;
use uq_core::ics::{self, Calendar};
use uq_core::settings::Settings;
use uq_core::settings::bar::{MAX_CALENDARS, valid_feed_url};

pub const EVERY: Duration = Duration::from_secs(30 * 60);
/// A busy calendar kept for years is a few megabytes.
const CAP: usize = 8 * 1024 * 1024;
/// Some sites write the file only when it is asked for, which takes a while.
const TIMEOUT: Duration = Duration::from_secs(30);
const CONCURRENT: usize = 3;
/// The days sent, before and after today.
const BACK: i64 = 31;
const AHEAD: i64 = 366;

pub struct Calendars {
    http: reqwest::Client,
    /// Only the test constructor sets this: plain-HTTP files on a local fake.
    allow_http: bool,
}

pub type CalendarLoop = FeedLoop<Calendars>;

impl Calendars {
    pub fn new() -> Self {
        Calendars {
            http: feeds::client_within(feeds::https_redirects(), TIMEOUT),
            allow_http: false,
        }
    }

    #[cfg(test)]
    fn for_tests() -> Self {
        Calendars {
            allow_http: true,
            ..Calendars::new()
        }
    }

    async fn read(&self, url: &str) -> Result<Calendar, &'static str> {
        if !(valid_feed_url(url) || (self.allow_http && url.starts_with("http://127.0.0.1:"))) {
            return Err("url");
        }
        let body = feeds::get_capped(&self.http, url, CAP, false).await?;
        let read = tokio::task::spawn_blocking(move || {
            let now = jiff::ZonedDateTime::now();
            let first = now.date().saturating_sub(BACK.days());
            let last = now.date().saturating_add(AHEAD.days());
            let text = String::from_utf8_lossy(&body);
            ics::read(&text, first, last, now.time_zone())
        });
        read.await.ok().flatten().ok_or("not a calendar")
    }

    /// `PreviewCalendar(url)`: `{title, items}` for an address before it is added.
    pub async fn preview(&self, url: &str) -> Result<Value, String> {
        match self.read(url).await {
            Ok(c) => Ok(json!({"title": c.name, "items": c.events.len()})),
            Err("url") => Err("not an https address".into()),
            Err("not a calendar") => Err("not a calendar file".into()),
            Err(k) => Err(format!("request failed ({k})")),
        }
    }
}

/// `last`'s entries of `list` for the calendar at place `i`.
fn kept(last: Option<&Value>, list: &str, i: usize) -> Vec<Value> {
    let all = last.and_then(|l| l[list].as_array()).into_iter().flatten();
    all.filter(|e| e["calendar"] == i).cloned().collect()
}

impl Source for Calendars {
    type Key = Vec<String>;
    const EVENT: &'static str = "Calendar";
    const CACHE: &'static str = "calendars.json";

    fn key(s: &Settings) -> Option<Vec<String>> {
        let urls = &s.shell.bar.as_ref()?.options.clock.calendars;
        (feeds::placed(s, "clock") && !urls.is_empty())
            .then(|| urls.iter().take(MAX_CALENDARS).cloned().collect())
    }

    async fn fetch(&self, urls: &Vec<String>, last: Option<&Value>) -> Value {
        let got: Vec<Result<Calendar, &'static str>> = futures_util::stream::iter(urls.clone())
            .map(|u| async move { self.read(&u).await })
            .buffered(CONCURRENT)
            .collect()
            .await;
        let mut ok = 0;
        let mut kinds = Vec::new();
        let mut events: Vec<Value> = Vec::new();
        let mut calendars = Vec::new();
        for (i, r) in got.into_iter().enumerate() {
            match r {
                Ok(c) => {
                    ok += 1;
                    calendars.push(json!({"calendar": i, "name": c.name, "ok": true}));
                    events.extend(c.events.into_iter().map(|e| {
                        let mut v = json!(e);
                        v["calendar"] = json!(i);
                        v
                    }));
                }
                Err(kind) => {
                    kinds.push(kind);
                    // Keep what it said last time.
                    events.extend(kept(last, "events", i));
                    let name = kept(last, "calendars", i).pop();
                    let name = name.map_or(Value::Null, |c| c["name"].clone());
                    calendars.push(json!({"calendar": i, "name": name, "ok": false}));
                }
            }
        }
        if !kinds.is_empty() {
            let (bad, all) = (kinds.len(), urls.len());
            kinds.sort_unstable();
            kinds.dedup();
            let kinds = kinds.join(", ");
            eprintln!("uqctl bridge: {bad} of {all} calendars failed ({kinds})");
        }
        json!({"status": feeds::status(ok, urls.len()), "events": events, "calendars": calendars})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_calendar_that_fails_keeps_its_last_events() {
        let c = Calendars::for_tests();
        let last = json!({
            "events": [{"title": "Kept", "calendar": 1}, {"title": "Other", "calendar": 0}],
            "calendars": [{"calendar": 1, "name": "Work", "ok": true}],
        });
        // Nothing listens on port 1; the first isn't an address at all.
        let urls = vec!["nonsense".to_string(), "http://127.0.0.1:1/x.ics".into()];
        let v = c.fetch(&urls, Some(&last)).await;
        assert_eq!(v["status"], "error");
        assert_eq!(v["calendars"][1]["name"], "Work");
        assert_eq!(v["calendars"][1]["ok"], false);
        let titles: Vec<&str> = v["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|e| e["title"].as_str())
            .collect();
        assert_eq!(titles, ["Other", "Kept"]);
        assert_eq!(
            c.preview("http://192.168.1.1/a.ics").await.unwrap_err(),
            "not an https address"
        );
    }

    #[tokio::test]
    async fn events_come_with_their_calendar() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://127.0.0.1:{}/a.ics", l.local_addr().unwrap().port());
        let day = jiff::ZonedDateTime::now()
            .date()
            .strftime("%Y%m%d")
            .to_string();
        let body = format!(
            "BEGIN:VCALENDAR\r\nX-WR-CALNAME:Home\r\nBEGIN:VEVENT\r\nUID:1\r\nSUMMARY:Bins\r\n\
             DTSTART;VALUE=DATE:{day}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
        );
        tokio::spawn(async move {
            for body in [body.as_str(), "<html>"] {
                let (mut s, _) = l.accept().await.unwrap();
                let _ = s.read(&mut [0; 2048]).await;
                let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n", body.len());
                let answer = format!("{head}Connection: close\r\n\r\n{body}");
                s.write_all(answer.as_bytes()).await.unwrap();
            }
        });
        let c = Calendars::for_tests();
        let v = c.fetch(&vec![url.clone()], None).await;
        assert_eq!(v["status"], "ok");
        assert_eq!(v["calendars"][0]["name"], "Home");
        assert_eq!(v["events"][0]["title"], "Bins");
        assert_eq!(v["events"][0]["calendar"], 0);
        assert_eq!(c.preview(&url).await.unwrap_err(), "not a calendar file");
    }

    #[test]
    fn nothing_is_asked_without_a_calendar() {
        let mut s = Settings::default();
        assert_eq!(Calendars::key(&s), None);
        let mut bar = uq_core::settings::BarLayout::default();
        bar.options.clock.calendars = vec!["https://x.org/a.ics".into()];
        s.shell.bar = Some(bar);
        let placed = feeds::placed(&s, "clock");
        assert_eq!(Calendars::key(&s).is_some(), placed);
    }
}
