use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use workdir::Workdir;

const COMMANDS: &[&str] = &[
    "cat", "count", "fixlengths", "flatten", "fmt", "frequency", "headers",
    "index", "input", "join", "partition", "reverse", "sample", "search",
    "select", "slice", "sort", "split", "stats", "table",
];

fn table_flags(section: &str) -> HashSet<String> {
    let mut flags = HashSet::new();
    for line in section.lines() {
        let line = line.trim();
        if line.starts_with('|') && !line.contains("---") {
            flags.extend(flags_of(line));
        }
    }
    flags
}

fn flags_of(text: &str) -> HashSet<String> {
    let mut flags = HashSet::new();
    for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
        if !word.chars().any(|c| c.is_ascii_alphabetic()) {
            continue;
        }
        if word.starts_with("--") && word.len() > 2 {
            flags.insert(word.to_owned());
        } else if word.len() == 2
            && word.starts_with('-')
            && word.as_bytes()[1].is_ascii_alphabetic()
        {
            flags.insert(word.to_owned());
        }
    }
    flags
}

#[test]
fn readme_matches_command_help_options() {
    let readme = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"),
    ).unwrap();
    let wrk = Workdir::new("readme_options");

    for &cmd in COMMANDS {
        let heading = format!("### `xsv {}`", cmd);
        let start = readme.find(&heading)
            .unwrap_or_else(|| panic!("README has no section for {}", cmd));
        let rest = &readme[start + heading.len()..];
        let end = rest.find("\n### ").unwrap_or(rest.len());
        let documented = table_flags(&rest[..end]);

        let output = Command::new(wrk.xsv_bin())
            .args(&[cmd, "--help"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{} --help failed", cmd);
        let mut help_text = String::from_utf8_lossy(&output.stdout).into_owned();
        help_text.push_str(&String::from_utf8_lossy(&output.stderr));
        let actual = flags_of(&help_text);

        for flag in documented.difference(&actual) {
            panic!("{}: README documents {} but --help does not", cmd, flag);
        }
        for flag in actual.difference(&documented) {
            panic!("{}: --help has {} but README does not", cmd, flag);
        }
    }
}
