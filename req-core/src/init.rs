//! The `init` use case, and the audit every other registry-reading use case runs first.
//!
//! `init` makes the registry hold every id the documents declare. It never removes a record:
//! the registry is the memory of ids that left the documents, and forgetting one is what lets
//! it be issued again. Run twice, the second run records nothing.

use std::collections::{BTreeMap, BTreeSet};

use hashid::Id;

use crate::declared;
use crate::document::Document;
use crate::error::ReqError;
use crate::parse;
use crate::registry::{self, Record, Registry};
use crate::source::SourceSet;

/// Every id the **full** document set declares, with its document.
fn declared_in(sources: &SourceSet) -> Result<BTreeMap<Id, String>, ReqError> {
    let documents: Vec<Document> = sources
        .documents()
        .iter()
        .map(parse::document)
        .collect::<Result<Vec<Document>, ReqError>>()?;
    declared::build(&documents)
}

/// The records `init` must write so that `registry` holds every declared id.
///
/// # Errors
///
/// Any [`ReqError`] a document in the full set earns, including [`ReqError::DuplicateId`]:
/// a registry adopting a duplicate would certify it.
pub fn plan_init(sources: &SourceSet, registry: &Registry) -> Result<Vec<Record>, ReqError> {
    Ok(registry::adopt(&declared_in(sources)?, registry))
}

/// The live ids of the full document set, refused unless the registry records every one.
pub(crate) fn audit(sources: &SourceSet, registry: &Registry) -> Result<BTreeSet<Id>, ReqError> {
    registry::live(&declared_in(sources)?, registry)
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{audit, plan_init};
    use crate::error::ReqError;
    use crate::registry::{Record, RecordFile, Registry};
    use crate::source::{SourceDoc, SourceSet};

    /// A set of documents, each `(path, body)` under the `req-x` namespace; the last unmatched.
    fn set(documents: &[(&str, &str)]) -> SourceSet {
        SourceSet::new(
            documents
                .iter()
                .map(|&(path, body): &(&str, &str)| {
                    SourceDoc::unmatched(path, format!("---\nprefix: req-x\n---\n\n{body}"))
                })
                .collect(),
        )
    }

    /// The registry `records` would be read back as.
    fn written(records: &[Record]) -> Registry {
        let files: Vec<RecordFile> = records
            .iter()
            .map(|record: &Record| RecordFile::new(record.file_name(), record.text()))
            .collect();
        Registry::read(&files).expect("a registry")
    }

    /// Init records every declared id in the full set, matched or not, and a second init
    /// records nothing.
    #[test]
    fn init_adopts_every_declared_id_once() {
        // zero: no documents, nothing to record.
        assert_eq!(plan_init(&set(&[]), &Registry::default()).expect("a plan").len(), 0);
        // many: three ids over two unmatched documents.
        let sources: SourceSet = set(&[
            ("a.req.md", "## `req-x-8cda` A\n\n### Acceptance\n\n- `req-x-8cda.1` One.\n"),
            ("b.req.md", "## `req-x-q11c` B\n"),
        ]);
        let first: Vec<Record> = plan_init(&sources, &Registry::default()).expect("a plan");
        assert_eq!(first.len(), 3);
        // one: the second run, against what the first wrote, records nothing.
        assert_eq!(plan_init(&sources, &written(&first)).expect("a plan").len(), 0);
    }

    /// Init refuses to adopt a duplicate.
    #[test]
    fn init_refuses_a_duplicate() {
        // many: two documents claiming one id.
        let refused: Result<Vec<Record>, ReqError> = plan_init(
            &set(&[("a.req.md", "## `req-x-8cda` A\n"), ("b.req.md", "## `req-x-8cda` B\n")]),
            &Registry::default(),
        );
        assert!(matches!(refused, Err(ReqError::DuplicateId { .. })));
    }

    /// The audit reads the unmatched documents too.
    #[test]
    fn the_audit_covers_the_full_set() {
        // one: an unrecorded id in an unmatched document.
        assert!(matches!(
            audit(&set(&[("b.req.md", "## `req-x-q11c` B\n")]), &Registry::default()),
            Err(ReqError::Unrecorded { .. })
        ));
    }
}
