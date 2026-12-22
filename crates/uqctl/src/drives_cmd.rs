//! `uqctl drives`: how healthy each drive is (uq_core::drive_health), as Settings › Problems
//! lists it.

use std::process::ExitCode;

use uq_core::drive_health::udisks::{self, Ask};
use uq_core::drive_health::{self, Kind, Level, Report};

/// "256 GB", "1.0 TB", as drives are sold.
fn size(bytes: u64) -> String {
    let gb = bytes as f64 / 1e9;
    if gb >= 1000.0 {
        format!("{:.1} TB", gb / 1000.0)
    } else {
        format!("{gb:.0} GB")
    }
}

fn lines(r: &Report) -> Vec<String> {
    let kind = match r.kind {
        Kind::Hdd => "hard disk",
        Kind::Ssd => "SSD",
        Kind::Other => "drive",
    };
    let level = match r.level {
        Level::Failing => "FAILING",
        Level::Watch => "needs a look",
        Level::Good => "healthy",
        Level::Unknown => "not known",
    };
    let mut out = vec![format!("{} ({kind}, {}): {level}", r.name, size(r.size))];
    if !r.holds.is_empty() {
        out.push(format!("  holds {}", r.holds.join(", ")));
    }
    let facts: Vec<String> = [
        r.temp_c.map(|t| format!("{t} °C")),
        r.hours.map(|h| format!("on for {h} hours")),
        r.percent_used.map(|p| format!("{p}% of its life used")),
        r.bad_sectors.map(|n| format!("{n} bad sectors")),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !facts.is_empty() {
        out.push(format!("  {}", facts.join(", ")));
    }
    out.extend(r.findings.iter().map(|f| format!("  ! {}", f.text)));
    if !r.advice.is_empty() {
        out.push(format!("  {}", r.advice));
    }
    out
}

pub async fn main(json: bool, check: bool) -> ExitCode {
    let ask = if check { Ask::Now } else { Ask::No };
    let read = async {
        let conn = zbus::Connection::system().await?;
        udisks::read(&conn, ask).await
    };
    let drives = match read.await {
        Ok(d) => d,
        Err(e) => {
            eprintln!("uqctl: can't read the drives: {e}");
            eprintln!("Drive health comes from the udisks2 package; is it installed?");
            return ExitCode::FAILURE;
        }
    };
    let reports: Vec<Report> = drives.into_iter().map(drive_health::grade).collect();
    if json {
        let v = serde_json::json!({ "drives": reports });
        println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
        return ExitCode::SUCCESS;
    }
    if reports.is_empty() {
        println!("No drives found.");
    }
    for r in &reports {
        lines(r).iter().for_each(|l| println!("{l}"));
        println!();
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use uq_core::drive_health::{Drive, Smart, grade};

    #[test]
    fn a_drive_reads_in_plain_lines() {
        let r = grade(Drive {
            id: "x".into(),
            name: "ST1000".into(),
            kind: Kind::Hdd,
            size: 1_000_204_886_016,
            holds: vec!["/mnt/storage".into()],
            smart: Ok(Smart {
                bad_sectors: Some(1640),
                temp_c: Some(34),
                ..Smart::default()
            }),
        });
        let l = lines(&r);
        assert_eq!(l[0], "ST1000 (hard disk, 1.0 TB): FAILING");
        assert_eq!(l[1], "  holds /mnt/storage");
        assert_eq!(l[2], "  34 °C, 1640 bad sectors");
        assert!(l[3].starts_with("  ! It has 1640 bad sectors"));
        assert_eq!(size(256_060_514_304), "256 GB");
    }
}
