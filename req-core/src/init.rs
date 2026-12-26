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
