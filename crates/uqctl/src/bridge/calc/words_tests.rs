//! Maths typed in words, bare functions, sums still being typed, and what counts as maths.

use super::*;

fn ev(q: &str) -> Option<String> {
    evaluate_with(q, None)
}

#[test]
fn words() {
    assert_eq!(ev("what is 2 plus 2").as_deref(), Some("4"));
    assert_eq!(ev("5 squared").as_deref(), Some("25"));
    assert_eq!(ev("3 cubed + 1").as_deref(), Some("28"));
    assert_eq!(ev("10 percent of 50").as_deref(), Some("5"));
    assert_eq!(ev("square root of 81").as_deref(), Some("9"));
    assert_eq!(ev("12 divided by 4 times 3").as_deref(), Some("9"));
    assert_eq!(ev("2 to the power of 10").as_deref(), Some("1024"));
    assert_eq!(ev("calculate 7 minus 10").as_deref(), Some("-3"));
}

#[test]
fn symbols() {
    assert_eq!(ev("2x3").as_deref(), Some("6"));
    assert_eq!(ev("1920 x 1080").as_deref(), Some("2073600"));
    assert_eq!(ev("(1+1)x4").as_deref(), Some("8"));
    assert_eq!(ev("0x10").as_deref(), Some("16"));
    assert_eq!(ev("10x2").as_deref(), Some("20"));
    assert_eq!(ev("√9 + 2²").as_deref(), Some("7"));
    assert_eq!(ev("2+2=").as_deref(), Some("4"));
    assert_eq!(ev("6*7?").as_deref(), Some("42"));
}

#[test]
fn bare_functions() {
    assert_eq!(ev("sqrt 16").as_deref(), Some("4"));
    assert_eq!(ev("sin 30°").as_deref(), Some("0.5"));
    assert_eq!(ev("2 sqrt 9 + 1").as_deref(), Some("7"));
    assert_eq!(ev("ln e").as_deref(), Some("1"));
    assert_eq!(ev("log 1000").as_deref(), Some("3"));
    assert_eq!(ev("sqrt -4"), None);
}

#[test]
fn being_typed() {
    assert_eq!(ev("12 *").as_deref(), Some("12"));
    assert_eq!(ev("(2+3").as_deref(), Some("5"));
    assert_eq!(ev("sqrt(16").as_deref(), Some("4"));
    assert_eq!(ev("2+(3*").as_deref(), Some("5"));
    let (_, _, pending) = compute("12 *", None).unwrap();
    assert!(pending);
    let (_, _, pending) = compute("(2+3", None).unwrap();
    assert!(!pending);
    let it = item("12 +").unwrap();
    assert_eq!((it.title.as_str(), it.pending), ("12", true));
    let it = item("=").unwrap();
    assert_eq!((it.title.as_str(), it.pending), ("0", true));
}

#[test]
fn maths_or_search() {
    for q in [
        "2+2",
        "12 *",
        "2x3",
        "sqrt 9",
        "sin(30)",
        "5!",
        "18% of 50",
        "what is 5 squared",
        "10 percent of 80",
        "√16",
        "2²",
        "255 in hex",
        "0xff",
        "=",
        "= pi",
        "3 times 4",
        "(1+2",
        "1/2",
    ] {
        assert!(applies(q), "{q} is maths");
    }
    for q in [
        "42",
        "-5",
        "e",
        "pi",
        "firefox",
        "7-zip",
        "c++",
        "half-life 2",
        "x",
        "1x",
        "round",
        "floor 3",
        "log",
        "what is firefox",
        "mp3",
        "2048",
        "wine 9.0",
        "",
    ] {
        assert!(!applies(q), "{q} is a search");
    }
}

#[test]
fn the_sum_shown() {
    assert_eq!(item("what is 2 times (3+4").unwrap().subtitle, "2 * (3+4)");
    assert_eq!(item("5 squared").unwrap().subtitle, "5^2");
    assert_eq!(item("= 255 in hex").unwrap().subtitle, "255 in hex");
    assert_eq!(item("= 1+1").unwrap().subtitle, "1+1");
}
