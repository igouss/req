//! The `check` use case: regenerate in memory, and compare bytes.
//!
//! Nothing is parsed back. The committed file is not read as TOON, it is read as bytes, and
//! drift is inequality — which is the only comparison that cannot be fooled by a formatting
//! rule the checker and the writer disagree about. `check` never repairs and never writes.
//!
//! Ledger: R5, R30, R48.

use crate::error::ReqError;
use crate::generate::generate;
use crate::init::audit;
use crate::registry::Registry;
use crate::source::SourceSet;

/// What `check` found: the bytes that should be committed, beside the bytes that are.
#[derive(Debug, Clone)]
pub struct CheckVerdict {
    /// What the documents project to right now.
    generated: Vec<u8>,
    /// What the committed file holds.
    committed: Vec<u8>,
}

impl CheckVerdict {
    /// Do the committed bytes differ from the generated ones?
    #[must_use]
    pub fn has_drift(&self) -> bool {
        self.generated != self.committed
    }

    /// What the documents project to right now.
    #[must_use]
    pub fn generated(&self) -> &[u8] {
        &self.generated
    }

    /// What the committed file holds.
    #[must_use]
    pub fn committed(&self) -> &[u8] {
        &self.committed
    }
}

/// Regenerate the projection and compare it against `committed`.
///
/// # Errors
///
/// Any [`ReqError`] the documents earn, and [`ReqError::Unrecorded`] for a declared id the
/// registry does not hold. A refusal is not drift: it means no conforming projection exists
/// to compare against.
pub fn check(
    sources: &SourceSet,
    registry: &Registry,
    committed: &[u8],
) -> Result<CheckVerdict, ReqError> {
    audit(sources, registry)?;
    Ok(CheckVerdict {
        generated: generate(sources)?,
        committed: committed.to_vec(),
    })
}
