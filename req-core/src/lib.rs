//! The functional core of `req`.
//!
//! Per `SPEC.md`: parsing, mint arithmetic, ordering, and TOON emission are pure functions
//! over values. File reads, in-place edits, and writes live in the shell — the `req` binary
//! crate, one level up.
//!
//! Nothing here may reach for a clock, disk, network, or global state. `chrono` is present
//! for the `DateTime<Utc>` **type** that seeds a `hashid::Request`; the instant itself is
//! supplied by the caller, never read here.
//!
//! # The driving port
//!
//! Four use cases, each a pure function from values to values:
//!
//! - [`plan_init`] — the full document set and the [`Registry`] in, the [`Record`]s that make
//!   the registry hold every declared id out.
//! - [`plan_mint`] — the full document set and the registry in, a total [`MintPlan`] out. It
//!   writes nothing; the shell writes a plan that came back whole, which is what makes a mint
//!   all-or-nothing.
//! - [`generate`] — the matched documents in, the projection's bytes out.
//! - [`check`] — the full document set, the registry and the committed bytes in, a
//!   [`CheckVerdict`] out.
//!
//! # Mint once
//!
//! Re-minting is not a rule this crate checks. [`assign_id`] accepts an
//! [`UnmintedRequirement`] and there is no path from a [`MintedRequirement`] back to one, so a
//! program that overwrites an id does not compile.

#![forbid(unsafe_code)]

/// Executable spec: mint-once is a property of the types, so it is stated as a pair of
/// doctests — one that must compile, one that must not.
#[cfg(doctest)]
#[doc = include_str!("../doctests/mint_once.md")]
struct MintOnceIsUnrepresentable;

mod attributes;
mod check;
mod declared;
mod digest;
mod document;
mod error;
mod frontmatter;
mod generate;
mod init;
mod mint;
mod numbering;
mod outline;
mod parse;
mod projection;
mod registry;
mod source;
mod splice;
mod toon;

/// The id type, re-exported so the shell speaks the domain's vocabulary rather than reaching
/// past it into `hashid`.
pub use hashid::Id;

pub use check::{check, CheckVerdict};
pub use document::{
    assign_id, ClaimClass, CriterionSlot, Document, MintedCriterion, MintedRequirement, Offset,
    RequirementKind, RequirementSlot, UnmintedCriterion, UnmintedRequirement, Verification,
};
pub use error::ReqError;
pub use generate::generate;
pub use init::plan_init;
pub use mint::{plan_mint, MintPlan, MintSeed, MintedDocument};
pub use parse::document as parse_document;
pub use registry::{Issued, Record, RecordFile, Registry};
pub use source::{SourceDoc, SourceSet};
