//! Money: `20 usd to gbp`, `$20`, `20 dollars in euros`.
//!
//! The rates are the European Central Bank's daily reference rates: one small public file with
//! no key, asked for only while `privacy.currency_rates` is on, only when an amount of money is
//! typed, and at most once a day. The request says nothing about what was typed. They are kept
//! in the cache folder, so an amount still converts without a network, with the rates' own date.

use super::{Answer, Row, clean, number, splits};
use crate::bridge::feeds;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

const URL: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml";
const CAP: usize = 64 * 1024;
const DAY: i64 = 24 * 3600;
/// After a failed fetch, leave the bank alone this long.
const RETRY: i64 = 5 * 60;

/// Code, symbol, the words for it.
#[rustfmt::skip]
const CURRENCIES: &[(&str, &str, &[&str])] = &[
    ("EUR", "€", &["euro", "euros"]), ("USD", "$", &["dollar", "dollars", "us dollars", "bucks"]),
    ("GBP", "£", &["pound", "pounds", "quid", "sterling", "pounds sterling"]),
    ("JPY", "¥", &["yen"]), ("INR", "₹", &["rupee", "rupees"]), ("KRW", "₩", &["won"]),
    ("TRY", "₺", &["lira", "turkish lira"]), ("ILS", "₪", &["shekel", "shekels"]),
    ("PHP", "₱", &["philippine pesos"]), ("THB", "฿", &["baht"]),
    ("CHF", "", &["swiss franc", "swiss francs", "francs"]), ("CNY", "", &["yuan", "renminbi", "rmb"]),
    ("AUD", "A$", &["australian dollars"]), ("CAD", "C$", &["canadian dollars"]),
    ("NZD", "NZ$", &["new zealand dollars"]), ("HKD", "HK$", &["hong kong dollars"]),
    ("SGD", "S$", &["singapore dollars"]), ("BRL", "R$", &["real", "reais"]),
    ("SEK", "", &["swedish kronor", "swedish krona"]), ("NOK", "", &["norwegian kroner"]),
    ("DKK", "", &["danish kroner"]), ("PLN", "", &["zloty", "zlotys"]),
    ("CZK", "", &["koruna", "czech koruna"]), ("HUF", "", &["forint"]), ("RON", "", &["leu", "lei"]),
    ("ISK", "", &["icelandic krona"]), ("MXN", "", &["mexican pesos"]), ("ZAR", "", &["rand"]),
    ("IDR", "", &["rupiah"]), ("MYR", "", &["ringgit"]),
];

/// The currency used in a country, for the ones the bank publishes.
#[rustfmt::skip]
const LOCAL: &[(&str, &str)] = &[
    ("GB", "GBP"), ("US", "USD"), ("CA", "CAD"), ("AU", "AUD"), ("NZ", "NZD"), ("JP", "JPY"),
    ("CH", "CHF"), ("SE", "SEK"), ("NO", "NOK"), ("DK", "DKK"), ("PL", "PLN"), ("CZ", "CZK"),
    ("HU", "HUF"), ("RO", "RON"), ("IS", "ISK"), ("TR", "TRY"), ("IN", "INR"), ("CN", "CNY"),
    ("KR", "KRW"), ("BR", "BRL"), ("MX", "MXN"), ("ZA", "ZAR"), ("IL", "ILS"), ("SG", "SGD"),
    ("HK", "HKD"), ("TH", "THB"), ("PH", "PHP"), ("ID", "IDR"), ("MY", "MYR"),
];

/// Currencies that aren't split into hundredths.
const WHOLE: [&str; 4] = ["JPY", "KRW", "ISK", "IDR"];

/// An amount of money, and what to turn it into when that was said.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ask {
    pub amount: f64,
    pub from: &'static str,
    pub to: Option<&'static str>,
}

/// Units per euro, and the day they are for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Table {
    pub date: String,
    /// When they were fetched (Unix seconds).
    pub fetched: i64,
    pub rates: HashMap<String, f64>,
}

fn code(text: &str) -> Option<&'static str> {
    let t = text.trim().to_lowercase();
    CURRENCIES
        .iter()
        .find(|(c, s, words)| {
            c.eq_ignore_ascii_case(&t)
                || (!s.is_empty() && s.to_lowercase() == t)
                || words.contains(&t.as_str())
        })
        .map(|(c, _, _)| *c)
}

/// `$20`, `20 usd`, `20€`.
fn amount(s: &str) -> Option<(f64, &'static str)> {
    let s = s.trim();
    let (v, cur) = match number(s) {
        Some((v, rest)) => (v, code(rest)?),
        None => {
            let at = s.find(|c: char| c.is_ascii_digit() || c == '.')?;
            let (v, rest) = number(&s[at..])?;
            if !rest.trim().is_empty() {
                return None;
            }
            (v, code(&s[..at])?)
        }
    };
    (v >= 0.0).then_some((v, cur))
}

/// The amount of money a query is about, or None.
pub(crate) fn parse(query: &str) -> Option<Ask> {
    let q = clean(query)?;
    for (a, b) in splits(q) {
        if let (Some((amount, from)), Some(to)) = (amount(a), code(b)) {
            return Some(Ask {
                amount,
                from,
                to: Some(to),
            });
        }
    }
    let (amount, from) = amount(q)?;
    Some(Ask {
        amount,
        from,
        to: None,
    })
}

/// The answer from `table`. With no currency asked for: the local one, then the big three.
pub(crate) fn answer(ask: &Ask, table: &Table, region: &str) -> Option<Answer> {
    let rate = |c: &str| {
        if c == "EUR" {
            Some(1.0)
        } else {
            table.rates.get(c).copied().filter(|r| *r > 0.0)
        }
    };
    let euros = ask.amount / rate(ask.from)?;
    let to: Vec<&str> = match ask.to {
        Some(t) => vec![t],
        None => {
            let home = LOCAL.iter().find(|(r, _)| *r == region).map(|(_, c)| *c);
            let mut all: Vec<&str> = home.into_iter().collect();
            for c in ["EUR", "USD", "GBP"] {
                if !all.contains(&c) {
                    all.push(c);
                }
            }
            all.retain(|c| *c != ask.from);
            all.truncate(2);
            all
        }
    };
    let rows: Vec<Row> = to
        .into_iter()
        .filter_map(|c| {
            let v = euros * rate(c)?;
            Some(Row {
                title: written(v, c),
                subtitle: format!(
                    "{} at the rate for {}",
                    written(ask.amount, ask.from),
                    table.date
                ),
                copy: decimals(v, c),
            })
        })
        .collect();
    (!rows.is_empty()).then_some(Answer {
        rows,
        asked: ask.to.is_some(),
    })
}

fn decimals(v: f64, code: &str) -> String {
    let places = if WHOLE.contains(&code) { 0 } else { 2 };
    format!("{v:.places$}")
}

/// `£1,234.50`, or `1,234.50 CHF` for a currency without a sign of its own.
fn written(v: f64, code: &str) -> String {
    let plain = decimals(v, code);
    let whole = plain.split('.').next().unwrap_or(&plain);
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out.push_str(&plain[whole.len()..]);
    match CURRENCIES.iter().find(|(c, _, _)| *c == code) {
        Some((_, sign, _)) if !sign.is_empty() => format!("{sign}{out}"),
        _ => format!("{out} {code}"),
    }
}

/// The rates in the bank's file: `<Cube time='2026-12-21'>` and `<Cube currency='USD'
/// rate='1.0707'/>`.
pub(crate) fn parse_ecb(xml: &str, fetched: i64) -> Result<Table, &'static str> {
    let attr = |tag: &str, name: &str| -> Option<String> {
        let rest = tag.split_once(&format!("{name}="))?.1;
        let quote = rest.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
        Some(rest[1..].split_once(quote)?.0.to_string())
    };
    let mut date = String::new();
    let mut rates = HashMap::new();
    for tag in xml.split("<Cube").skip(1) {
        let tag = tag.split('>').next().unwrap_or("");
        if let Some(d) = attr(tag, "time") {
            date = d;
        }
        if let (Some(c), Some(r)) = (attr(tag, "currency"), attr(tag, "rate"))
            && c.len() == 3
            && c.bytes().all(|b| b.is_ascii_uppercase())
            && let Ok(r) = r.parse::<f64>()
            && r.is_finite()
            && r > 0.0
        {
            rates.insert(c, r);
        }
    }
    // The date is shown, so it has to be one.
    if date.parse::<jiff::civil::Date>().is_err() || rates.is_empty() {
        return Err("decode");
    }
    Ok(Table {
        date,
        fetched,
        rates,
    })
}

#[derive(Default)]
struct Kept {
    /// The cache file has been looked at.
    read: bool,
    table: Option<Table>,
    /// The last time the bank was asked, or is being asked (Unix seconds).
    tried: Option<i64>,
}

/// The day's rates, kept in memory and in the cache folder.
pub(crate) struct Rates {
    http: reqwest::Client,
    url: String,
    file: Option<PathBuf>,
    kept: Mutex<Kept>,
}

impl Rates {
    pub(crate) fn new() -> Rates {
        Rates::build(URL, feeds::cache_dir().map(|d| d.join("rates.json")))
    }

    pub(crate) fn build(url: &str, file: Option<PathBuf>) -> Rates {
        Rates {
            http: feeds::client(feeds::https_redirects()),
            url: url.into(),
            file,
            kept: Mutex::default(),
        }
    }

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The rates at hand, however old, and whether newer ones should be fetched. Saying yes
    /// claims the fetch, so quick typing asks the bank once.
    pub(crate) fn at_hand(&self, now: i64) -> (Option<Table>, bool) {
        let mut k = self.kept();
        if !k.read {
            k.read = true;
            k.table = self
                .file
                .as_ref()
                .and_then(|f| std::fs::read(f).ok())
                .and_then(|b| serde_json::from_slice(&b).ok());
        }
        // A clock set back makes `fetched` look like the future: fetch again then too.
        let fresh = k
            .table
            .as_ref()
            .is_some_and(|t| (0..DAY).contains(&(now - t.fetched)));
        let waiting = k.tried.is_some_and(|t| (0..RETRY).contains(&(now - t)));
        let fetch = !fresh && !waiting;
        if fetch {
            k.tried = Some(now);
        }
        (k.table.clone(), fetch)
    }

    /// Ask the bank, and keep the answer.
    pub(crate) async fn fetch(&self, now: i64) -> Result<Table, &'static str> {
        let body = feeds::get_capped(&self.http, &self.url, CAP, false).await?;
        let table = parse_ecb(std::str::from_utf8(&body).map_err(|_| "decode")?, now)?;
        if let Some(f) = &self.file
            && let Ok(text) = serde_json::to_string(&table)
            && let Err(e) = feeds::write_private(f, &text)
        {
            eprintln!("uqctl bridge: exchange rates not kept: {e}");
        }
        self.kept().table = Some(table.clone());
        Ok(table)
    }
}
