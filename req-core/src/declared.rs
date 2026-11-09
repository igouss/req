//! Every id the documents declare, and the refusal when two constructs claim the same one.
//!
//! Uniqueness is decided against the whole set this is built from. A mint builds it from every
//! document in the default set, matched or not: an id living in a document the glob did not
//! select is still live, and issuing it again would dangle every citation of it.
//!
//! Ledger: R20, R22, R40, R50.

use std::collections::BTreeMap;

use hashid::Id;

use crate::document::{CriterionSlot, Document, RequirementSlot};
use crate::error::ReqError;

/// Every id a document declares, with the requirement and criterion ids in source order.
fn ids_of(document: &Document) -> Vec<Id> {
    document
        .requirements()
        .iter()
        .flat_map(|slot: &RequirementSlot| match *slot {
            RequirementSlot::Minted(ref minted) => {
                let mut ids: Vec<Id> = vec![minted.id().clone()];
                ids.extend(minted.criteria().iter().filter_map(
                    |criterion: &CriterionSlot| match *criterion {
                        CriterionSlot::Minted(ref addressed) => Some(addressed.id().clone()),
                        CriterionSlot::Unminted(_) => None,
                    },
                ));
                ids
            }
            RequirementSlot::Unminted(_) => Vec::new(),
        })
        .collect()
}

/// Every id `documents` declare, each with the document that declares it, refusing any id two
/// constructs claim.
///
/// # Errors
///
/// [`ReqError::DuplicateId`] naming the id and both documents that declare it.
pub(crate) fn build(documents: &[Document]) -> Result<BTreeMap<Id, String>, ReqError> {
    let mut seen: BTreeMap<Id, String> = BTreeMap::new();
    for document in documents {
        for id in ids_of(document) {
            if let Some(first) = seen.get(&id) {
                return Err(ReqError::DuplicateId {
                    id: id.to_string(),
                    first: first.clone(),
                    second: document.path().to_owned(),
                });
            }
            seen.insert(id, document.path().to_owned());
        }
    }
    Ok(seen)
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::build;
    use crate::document::Document;
    use crate::error::ReqError;
    use crate::parse;
    use crate::source::SourceDoc;

    /// Parse `text` as a document at `path`.
    fn at(path: &str, text: &str) -> Document {
        parse::document(&SourceDoc::matched(path, text)).expect("a parseable document")
    }

    /// A document holding `body` under the `req-x` namespace.
    fn under_prefix(body: &str) -> String {
        format!("---\nprefix: req-x\n---\n\n{body}")
    }

    /// R20 — the declared set holds every id the documents declare, requirements and criteria
    /// alike.
    #[test]
    fn every_declared_id_is_held_with_its_document() {
        // zero: no document at all.
        assert_eq!(build(&[]).map(|ids: std::collections::BTreeMap<hashid::Id, String>| ids.len()).ok(), Some(0));
        // one: one requirement, no criteria.
        let one: Document = at("a.req.md", &under_prefix("## `req-x-8cda` A requirement\n"));
        assert_eq!(
            build(std::slice::from_ref(&one))
                .map(|ids: std::collections::BTreeMap<hashid::Id, String>| ids.len())
                .ok(),
            Some(1)
        );
        // many: two documents, one with a criterion — four live ids.
        let two: Document = at(
            "b.req.md",
            &under_prefix(
                "## `req-x-q11c` Another\n\n### Acceptance\n\n- `req-x-q11c.1` One.\n- `req-x-q11c.2` Two.\n",
            ),
        );
        assert_eq!(
            build(&[one, two]).map(|ids: std::collections::BTreeMap<hashid::Id, String>| ids.len()).ok(),
            Some(4)
        );
    }

    /// R22, R50 — two constructs claiming one id is a refusal naming both locations.
    #[test]
    fn two_documents_claiming_one_id_are_both_named() {
        // many: the id is live in two places, which is one place too many.
        let first: Document = at("a.req.md", &under_prefix("## `req-x-8cda` A requirement\n"));
        let second: Document = at("b.req.md", &under_prefix("## `req-x-8cda` Another\n"));
        let refusal: String = build(&[first, second])
            .err()
            .map(|error: ReqError| error.to_string())
            .unwrap_or_default();
        assert!(refusal.contains("a.req.md"), "{refusal}");
        assert!(refusal.contains("b.req.md"), "{refusal}");
        assert!(refusal.contains("req-x-8cda"), "{refusal}");
    }

    /// R22 — and the same holds inside one document.
    #[test]
    fn one_document_claiming_an_id_twice_is_refused() {
        // one: a single document, two headings, one id.
        let both: Document = at(
            "a.req.md",
            &under_prefix("## `req-x-8cda` A requirement\n\n## `req-x-8cda` Another\n"),
        );
        assert!(matches!(
            build(std::slice::from_ref(&both)),
            Err(ReqError::DuplicateId { .. })
        ));
    }
}
