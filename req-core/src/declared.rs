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
