#![forbid(unsafe_code)]

use fox_quantum_vault::{demo_html, demo_json, simulate};
use std::io::{self, Write};
use std::process::ExitCode;

const USAGE: &str = "Usage: qvault demo [--html] | qvault scenario NAME
Fictional inputs only. No encryption, external calls or actual sharing.
Scenarios: unreviewed, reviewed, wrong-origin, wrong-tool, wrong-handle,
           redirect, extra-text, expired, revoked, replay.";

fn run() -> Option<(String, u8)> {
    let argv: Vec<_> = std::env::args_os().skip(1).take(3).collect();
    let args = argv
        .iter()
        .map(|arg| arg.to_str())
        .collect::<Option<Vec<_>>>()?;
    match args.as_slice() {
        [] | ["--help"] | ["-h"] => Some((USAGE.into(), 0)),
        ["demo"] => Some((demo_json(), 0)),
        ["demo", "--html"] => Some((demo_html(), 0)),
        ["scenario", name] => {
            let report = simulate(name)?;
            Some((report.json(), if report.has_summary() { 0 } else { 2 }))
        }
        _ => None,
    }
}

fn main() -> ExitCode {
    match run() {
        Some((output, code)) if writeln!(io::stdout().lock(), "{output}").is_ok() => {
            ExitCode::from(code)
        }
        Some(_) => ExitCode::FAILURE,
        None => {
            eprintln!("{USAGE}");
            ExitCode::from(64)
        }
    }
}
