//! The functional core of `req`.
//!
//! Per `SPEC.md`: parsing, mint arithmetic, ordering, and TOON emission are pure functions
//! over values. File reads, in-place edits, and writes live in the shell — the `req` binary
//! crate, one level up.
//!
//! Nothing here may reach for a clock, disk, network, or global state. `chrono` is present
//! for the `DateTime<Utc>` **type** that seeds a `hashid::IdRequest`; the instant itself is
//! supplied by the caller, never read here.
//!
//! # Status
//!
//! Scaffold only. The module layout, the ports, and the type that makes re-minting
//! unrepresentable are stage 01's design decisions and are deliberately absent.
