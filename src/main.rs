//! The CLI shell: argv in, an exit code out.
//!
//! Three modes, per `SPEC.md`: `mint`, `generate`, `check` (plus `init`). Exit codes are `0`
//! clean, `1` findings (drift), `2` tool error. This file is the only place a process exit is
//! decided, and every path through it ends in one — a panic would be an exit code nobody
//! chose, so there is no `unwrap` here and no path that falls off the end.
//!
//! Nothing on stdout when the run fails: a verdict a reader could mistake for a clean one is
//! the false green this tool exists to remove.
//!
//! Ledger: R30, R31, R33.

#![forbid(unsafe_code)]

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use chrono::Utc;
use req::{cli, dispatch_in, refuse, report::Outcome, run::Failure};

/// Write `text` to `stream`, ignoring a closed pipe — a reader that stopped listening is not
/// this tool's finding to report.
fn emit(stream: &mut impl Write, text: &str) {
    let _ = stream.write_all(text.as_bytes());
}

/// Write an outcome's streams and take its exit code.
fn finish(outcome: &Outcome) -> ExitCode {
    emit(&mut std::io::stdout(), &outcome.stdout);
    emit(&mut std::io::stderr(), &outcome.stderr);
    ExitCode::from(outcome.code)
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if cli::asks_for_help(&arguments) {
        return finish(&Outcome::clean(cli::HELP.to_owned()));
    }
    let root: PathBuf = match std::env::current_dir() {
        Ok(directory) => directory,
        Err(error) => return finish(&refuse(&Failure::Io(error.to_string()))),
    };
    let outcome: Outcome = dispatch_in(&root, &arguments, Utc::now());
    finish(&outcome)
}
