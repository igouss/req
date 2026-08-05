//! The `check` use case: regenerate in memory, and compare bytes.
//!
//! Nothing is parsed back. The committed file is not read as TOON, it is read as bytes, and
//! drift is inequality — which is the only comparison that cannot be fooled by a formatting
//! rule the checker and the writer disagree about. `check` never repairs and never writes.
//!
//! Ledger: R5, R30, R48.

use crate::error::ReqError;
use crate::generate::generate;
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
/// Any [`ReqError`] the documents earn. A refusal is not drift: it means no conforming
/// projection exists to compare against.
pub fn check(sources: &SourceSet, committed: &[u8]) -> Result<CheckVerdict, ReqError> {
    Ok(CheckVerdict {
        generated: generate(sources)?,
        committed: committed.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{check, CheckVerdict};
    use crate::source::{SourceDoc, SourceSet};

    /// The projection of an empty document set.
    const EMPTY: &str = "format: 1\nrequirements[0]{id,verification}:\ncriteria[0]{id,requirement}:\ncriteria_exempt[0]{id,requirement,reason}:\n";

    /// R5 — agreement is byte equality, and disagreement is anything else.
    #[test]
    fn drift_is_byte_inequality() {
        // zero: no difference at all.
        let sources: SourceSet = SourceSet::new(Vec::new());
        let clean: CheckVerdict = check(&sources, EMPTY.as_bytes()).expect("a verdict");
        assert!(!clean.has_drift());
        // one: one byte is enough.
        let one: CheckVerdict = check(&sources, EMPTY.replace("format: 1", "format: 2").as_bytes())
            .expect("a verdict");
        assert!(one.has_drift());
        // many: a wholly different file.
        let many: CheckVerdict = check(&sources, b"nothing like a projection").expect("a verdict");
        assert!(many.has_drift());
    }

    /// R48 — the verdict carries both sides, because the shell renders the difference and the
    /// domain must not decide how it looks.
    #[test]
    fn the_verdict_carries_both_sides() {
        // one: a single document set, compared against one committed file.
        let sources: SourceSet = SourceSet::new(vec![SourceDoc::matched(
            "a.req.md",
            "---\nprefix: req-x\n---\n\n## `req-x-8cda` A requirement\n",
        )]);
        let verdict: CheckVerdict = check(&sources, b"drifted").expect("a verdict");
        assert_eq!(verdict.committed(), b"drifted");
        assert!(String::from_utf8_lossy(verdict.generated()).contains("req-x-8cda,test"));
    }
}
