//! The CLI shell: argv in, an exit code out.
//!
//! Three modes, per `SPEC.md`: `mint`, `generate`, `check`. Exit codes are `0` clean,
//! `1` findings (drift), `2` tool error. This file is the only place a process exit is
//! decided, and every path through it ends in one — a panic would be an exit code nobody
//! chose, so there is no `unwrap` here and no path that falls off the end.
//!
//! Nothing on stdout when the run fails: a verdict a reader could mistake for a clean one is
//! the false green this tool exists to remove.
//!
//! Ledger: R30, R31, R33.

#![forbid(unsafe_code)]

mod cli;
mod discover;
mod fsio;
mod json;
mod report;
mod run;

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use chrono::Utc;

use cli::Invocation;
use report::Outcome;
use run::Failure;

/// The exit code of a tool error: no conforming projection can be written.
const TOOL_ERROR: u8 = 2;

/// Write `text` to `stream`, ignoring a closed pipe — a reader that stopped listening is not
/// this tool's finding to report.
fn emit(stream: &mut impl Write, text: &str) {
    let _ = stream.write_all(text.as_bytes());
}

/// Report `failure` on stderr and take the tool-error exit code.
fn refuse(failure: &Failure) -> ExitCode {
    emit(&mut std::io::stderr(), &format!("req: {failure}\n"));
    ExitCode::from(TOOL_ERROR)
}

/// Run one invocation and turn its outcome into the streams and the exit code.
fn dispatch(arguments: &[String]) -> ExitCode {
    if cli::asks_for_help(arguments) {
        emit(&mut std::io::stdout(), cli::HELP);
        return ExitCode::SUCCESS;
    }
    let invocation: Invocation = match cli::parse(arguments) {
        Ok(parsed) => parsed,
        Err(error) => return refuse(&Failure::Usage(error)),
    };
    let root: PathBuf = match std::env::current_dir() {
        Ok(directory) => directory,
        Err(error) => return refuse(&Failure::Io(error.to_string())),
    };
    match run::execute(&root, &invocation, Utc::now()) {
        Ok(outcome) => finish(&outcome),
        Err(failure) => refuse(&failure),
    }
}

/// Write an outcome's streams and take its exit code.
fn finish(outcome: &Outcome) -> ExitCode {
    emit(&mut std::io::stdout(), &outcome.stdout);
    emit(&mut std::io::stderr(), &outcome.stderr);
    ExitCode::from(outcome.code)
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    dispatch(&arguments)
}
