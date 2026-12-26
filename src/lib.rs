//! The `req` shell library: argv parsing, filesystem discovery, and command dispatch.
//!
//! Three modes plus `init`, per `SPEC.md`: `init`, `mint`, `generate`, `check`. Exit codes are
//! `0` clean, `1` findings (drift), `2` tool error. Nothing is written to stdout when a run fails.
//!
//! Ledger: R30, R31, R33.

#![forbid(unsafe_code)]

pub mod cli;
mod discover;
mod fsio;
mod json;
pub mod report;
pub mod run;

use std::path::Path;

use chrono::{DateTime, Utc};

use crate::cli::Invocation;
use crate::report::Outcome;
use crate::run::Failure;

/// The exit code of a tool error: no conforming projection can be written.
pub const TOOL_ERROR: u8 = 2;

/// Report `failure` on stderr with empty stdout and exit code 2.
#[must_use]
pub fn refuse(failure: &Failure) -> Outcome {
    Outcome {
        stdout: String::new(),
        stderr: format!("req: {failure}\n"),
        code: TOOL_ERROR,
    }
}

/// Run one invocation against `root` at the instant `now`, returning its streams and exit code.
#[must_use]
pub fn dispatch_in(root: &Path, arguments: &[String], now: DateTime<Utc>) -> Outcome {
    if cli::asks_for_help(arguments) {
        return Outcome::clean(cli::HELP.to_owned());
    }
    let invocation: Invocation = match cli::parse(arguments) {
        Ok(parsed) => parsed,
        Err(error) => return refuse(&Failure::Usage(error)),
    };
    match run::execute(root, &invocation, now) {
        Ok(outcome) => outcome,
        Err(failure) => refuse(&failure),
    }
}
