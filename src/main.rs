//! The CLI shell.
//!
//! Three modes, per `SPEC.md`: `mint`, `generate`, `check`. Exit codes are `0` clean,
//! `1` findings (drift), `2` tool error — and a crash must never read as clean.
//!
//! Scaffold only. Argv parsing, the modes, and the report live in stage 01's design; this
//! file exists so the binary target and its exit-code contract have a home. It exits `2`,
//! which is the honest answer for "no conforming projection can be written".

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!("req: not implemented — see SPEC.md");
    ExitCode::from(2)
}
