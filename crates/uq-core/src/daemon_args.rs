//! `--version` and `--help` for uQ's services (uqd, the settings helper), which take no
//! arguments. Without this, `uqd --help` in a terminal started a second uqd.

/// What to print for `args` (the arguments after the program's name), if they ask for the
/// version or for help. Anything else is `None`: the service starts as it always did.
pub fn answer(name: &str, version: &str, about: &str, args: &[String]) -> Option<String> {
    match args.first().map(String::as_str) {
        Some("-V" | "--version") => Some(format!("{name} {version}")),
        Some("-h" | "--help") => Some(format!(
            "{name} {version}: {about}\n\nusage: {name}\n\nIt takes no arguments: systemd (or D-Bus) starts it. --version and --help print and leave."
        )),
        _ => None,
    }
}

/// Print the answer and leave, when the process was started with `--version` or `--help`.
pub fn answer_and_exit(name: &str, version: &str, about: &str) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(text) = answer(name, version, about, &args) {
        println!("{text}");
        std::process::exit(0);
    }
}

#[cfg(test)]
mod tests {
    use super::answer;

    #[test]
    fn version_and_help_are_answered_and_nothing_else() {
        let a = |args: &[&str]| {
            let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
            answer("uqd", "1.2.3", "what it is", &args)
        };
        assert_eq!(a(&["--version"]).as_deref(), Some("uqd 1.2.3"));
        assert_eq!(a(&["-V"]).as_deref(), Some("uqd 1.2.3"));
        assert!(
            a(&["--help"])
                .unwrap()
                .starts_with("uqd 1.2.3: what it is\n")
        );
        assert!(a(&["-h"]).is_some());
        assert_eq!(a(&[]), None);
        assert_eq!(a(&["--other"]), None);
    }
}
