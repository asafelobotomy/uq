//! `uqctl timer`: set, list and stop timers and alarms (uq_core::timers), which uqd keeps and the
//! shell rings.

use std::process::ExitCode;

use uq_core::timers::{self, Entry};

use crate::profile_cmd::describe;

const HOW: &str = "Say when, such as: uqctl timer 10 min tea, or: uqctl timer alarm 7:30 weekdays";

/// What `words` ask for.
#[derive(Debug, PartialEq)]
enum Ask {
    List,
    /// Stop everything that rings.
    Stop,
    /// Remove one, by its place in the list.
    Remove(usize),
    /// Text for uqd's `AddTimer`.
    Add(String),
}

fn ask(words: &[String]) -> Result<Ask, String> {
    let text = words.join(" ");
    match words {
        [] => return Ok(Ask::List),
        [w] if w == "list" => return Ok(Ask::List),
        [w] if w == "stop" => return Ok(Ask::Stop),
        [w, n] if w == "remove" => {
            let n = n.parse().ok().filter(|n| *n > 0);
            let n: usize = n.ok_or("Say which, by its number in `uqctl timer`.")?;
            return Ok(Ask::Remove(n - 1));
        }
        _ => {}
    }
    // `uqctl timer 10 min tea` leaves out the word itself.
    [format!("timer {text}"), text]
        .into_iter()
        .find(|t| timers::parse(t).is_some())
        .map(Ask::Add)
        .ok_or_else(|| HOW.into())
}

/// "tea, 4 minutes 10 seconds left" or "07:30 (off)".
fn line(e: &Entry, now: i64) -> String {
    let when = match (&e.time, e.paused) {
        _ if e.ringing => "ringing now".to_string(),
        (Some(time), _) => {
            const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
            let day = |d: &u8| DAYS.get(usize::from(*d).wrapping_sub(1)).copied();
            let days: Vec<&str> = e.days.iter().filter_map(day).collect();
            let off = if e.off { " (off)" } else { "" };
            format!("{time} {}{off}", days.join(" ")).replace("  ", " ")
        }
        (None, Some(left)) => format!("paused, {} left", timers::length_text(left.max(1))),
        (None, None) => format!("{} left", timers::length_text((e.at - now).max(1))),
    };
    match e.name.as_str() {
        "" => when.trim_end().to_string(),
        name => format!("{name}, {}", when.trim_end()),
    }
}

async fn run(proxy: &zbus::Proxy<'_>, ask: Ask) -> Result<Vec<String>, String> {
    let now = || jiff::Timestamp::now().as_second();
    if let Ask::Add(text) = &ask {
        let json: String = proxy.call("AddTimer", &(text,)).await.map_err(describe)?;
        let e: Entry = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        return Ok(vec![format!("Set: {}", line(&e, now()))]);
    }
    let json: String = proxy.call("ListTimers", &()).await.map_err(describe)?;
    let all: Vec<Entry> = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let (hit, what): (Vec<&Entry>, &str) = match ask {
        Ask::Stop => (all.iter().filter(|e| e.ringing).collect(), "stop"),
        Ask::Remove(i) => (all.get(i).into_iter().collect(), "remove"),
        _ => {
            let lines = all.iter().enumerate();
            let lines: Vec<String> = lines
                .map(|(i, e)| format!("{}  {}", i + 1, line(e, now())))
                .collect();
            if lines.is_empty() {
                return Ok(vec![format!("No timers or alarms. {HOW}")]);
            }
            return Ok(lines);
        }
    };
    if hit.is_empty() {
        return Err(match what {
            "stop" => "Nothing is ringing.".into(),
            _ => "There is no timer with that number.".into(),
        });
    }
    for e in hit {
        proxy
            .call::<_, _, ()>("ChangeTimer", &(&e.id, what))
            .await
            .map_err(describe)?;
    }
    Ok(Vec::new())
}

pub async fn main(words: &[String]) -> ExitCode {
    let done = async {
        let ask = ask(words)?;
        let conn = zbus::Connection::session().await.map_err(describe)?;
        let proxy = zbus::Proxy::new(
            &conn,
            "org.uq.Desktop1",
            "/org/uq/Desktop1",
            "org.uq.Desktop1",
        );
        run(&proxy.await.map_err(describe)?, ask).await
    };
    match done.await {
        Ok(lines) => {
            for l in lines {
                println!("{l}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(text: &str) -> Result<Ask, String> {
        let words: Vec<String> = text.split_whitespace().map(str::to_string).collect();
        ask(&words)
    }

    #[test]
    fn the_word_timer_may_be_left_out() {
        assert_eq!(said(""), Ok(Ask::List));
        assert_eq!(said("stop"), Ok(Ask::Stop));
        assert_eq!(said("remove 2"), Ok(Ask::Remove(1)));
        assert!(said("remove 0").is_err());
        assert_eq!(said("10 min tea"), Ok(Ask::Add("timer 10 min tea".into())));
        assert_eq!(said("alarm 7:30"), Ok(Ask::Add("alarm 7:30".into())));
        assert!(said("tomorrow").is_err());
    }

    #[test]
    fn a_line_says_when() {
        let timer = Entry {
            name: "tea".into(),
            at: 250,
            seconds: 300,
            ..Entry::default()
        };
        assert_eq!(line(&timer, 0), "tea, 4 minutes 10 seconds left");
        let paused = Entry {
            paused: Some(60),
            name: String::new(),
            ..timer.clone()
        };
        assert_eq!(line(&paused, 0), "paused, 1 minute left");
        let alarm = Entry {
            time: Some("07:30".into()),
            days: vec![1, 5],
            off: true,
            ..Entry::default()
        };
        assert_eq!(line(&alarm, 0), "07:30 Mon Fri (off)");
    }
}
