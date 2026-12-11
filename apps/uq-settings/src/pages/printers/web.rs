//! CUPS's own web page, for the rare printer the Printers page can't set up. Bindle's Printing
//! module turns that page off (`WebInterface No`): with it on, CUPS never stops when idle. So
//! the page's Open button turns it on first (`cupsctl WebInterface=yes`, which CUPS allows its
//! administrators without a password), waits for CUPS to answer on port 631, then opens it.

use std::path::Path;
use std::time::Duration;

use tokio::process::Command;

pub const URL: &str = "http://localhost:631/";
const PORT: &str = "127.0.0.1:631";
/// How long CUPS gets to come back after `cupsctl` restarts it.
const WAIT: Duration = Duration::from_secs(8);

async fn cupsctl(bin: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new(bin)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .await
        .map_err(|e| format!("couldn't run cupsctl: {e}"))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    let err = err.trim().trim_start_matches("cupsctl:").trim();
    Err(if err.is_empty() {
        "The printing service didn't turn its web page on.".into()
    } else {
        format!("The printing service didn't turn its web page on: {err}")
    })
}

/// `WebInterface=yes` in `cupsctl`'s listing.
pub fn is_on(listing: &str) -> bool {
    listing.lines().any(|l| {
        l.trim().strip_prefix("WebInterface=").is_some_and(|v| {
            matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "yes" | "on" | "true" | "1"
            )
        })
    })
}

/// Turn the web page on if it is off, wait until CUPS answers on `port`, then open [`URL`].
pub async fn open(bin: &Path, port: &str, opener: &Path) -> Result<(), String> {
    if !is_on(&cupsctl(bin, &[]).await?) {
        cupsctl(bin, &["WebInterface=yes"]).await?;
    }
    let deadline = tokio::time::Instant::now() + WAIT;
    while tokio::net::TcpStream::connect(port).await.is_err() {
        if tokio::time::Instant::now() >= deadline {
            break; // Open anyway: the browser says what is wrong better than a guess here.
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    std::process::Command::new(opener)
        .arg(URL)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|e| format!("couldn't open the web page: {e}"))
}

pub async fn open_installed() -> Result<(), String> {
    open(Path::new("cupsctl"), PORT, Path::new("xdg-open")).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join(name);
        std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[test]
    fn reads_the_listing() {
        assert!(is_on("_share_printers=0\nWebInterface=yes\n"));
        assert!(!is_on("WebInterface=no\n"));
        assert!(!is_on("_remote_admin=0\n"));
    }

    #[tokio::test]
    async fn turns_the_page_on_only_when_off_then_opens_it() {
        let d = tempfile::tempdir().unwrap();
        let log = d.path().join("log");
        let l = log.display();
        let off = script(
            d.path(),
            "cupsctl",
            &format!("echo \"cupsctl $@\" >> '{l}'\n[ $# -eq 0 ] && echo WebInterface=no; true"),
        );
        let opener = script(d.path(), "open", &format!("echo \"open $@\" >> '{l}'"));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().to_string();
        open(&off, &port, &opener).await.unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        let got = std::fs::read_to_string(&log).unwrap();
        assert_eq!(
            got,
            format!("cupsctl \ncupsctl WebInterface=yes\nopen {URL}\n")
        );

        std::fs::remove_file(&log).unwrap();
        let on = script(
            d.path(),
            "cupsctl",
            &format!("echo \"cupsctl $@\" >> '{l}'\necho WebInterface=yes"),
        );
        open(&on, &port, &opener).await.unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        let got = std::fs::read_to_string(&log).unwrap();
        assert_eq!(
            got,
            format!("cupsctl \nopen {URL}\n"),
            "already on: no change"
        );
    }

    #[tokio::test]
    async fn a_refusal_is_said_and_nothing_opens() {
        let d = tempfile::tempdir().unwrap();
        let log = d.path().join("log");
        let bad = script(
            d.path(),
            "cupsctl",
            "[ $# -eq 0 ] && { echo WebInterface=no; exit 0; }\necho 'cupsctl: Forbidden' >&2\nexit 1",
        );
        let opener = script(
            d.path(),
            "open",
            &format!("echo open >> '{}'", log.display()),
        );
        let err = open(&bad, "127.0.0.1:1", &opener).await.unwrap_err();
        assert_eq!(
            err,
            "The printing service didn't turn its web page on: Forbidden"
        );
        assert!(!log.exists());
    }
}
