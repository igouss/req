//! The `generate` use case: matched documents in, projection bytes out.
//!
//! Deterministic by construction. There is no clock here, no randomness, and no path or title
//! in the output — the row order comes from the ids and the counts come from the rows, so
//! nothing in the result moves when prose moves.
//!
//! Ledger: R4, R7, R14, R24, R29, R32, R43, R44.

use crate::document::Document;
use crate::error::ReqError;
use crate::parse;
use crate::projection::{self, Projection};
use crate::declared;
use crate::source::SourceSet;
use crate::toon;

/// Parse every document the invocation's glob selected.
///
/// # Errors
///
/// Whatever refusal one of those documents earns, or [`ReqError::DuplicateId`] when two of
/// them claim the same id.
pub(crate) fn matched_documents(sources: &SourceSet) -> Result<Vec<Document>, ReqError> {
    let documents: Vec<Document> = sources
        .matched()
        .map(parse::document)
        .collect::<Result<Vec<Document>, ReqError>>()?;
    declared::build(&documents)?;
    Ok(documents)
}

/// Project the matched documents into the committed file's bytes.
///
/// # Errors
///
/// Any [`ReqError`]: an unparseable document, a duplicate id, a criterion under the wrong
/// parent, a construct with no address. Exit 2 is reserved for exactly this — "no conforming
/// projection can be written".
pub fn generate(sources: &SourceSet) -> Result<Vec<u8>, ReqError> {
    let documents: Vec<Document> = matched_documents(sources)?;
    let projection: Projection = projection::project(&documents)?;
    Ok(toon::emit(&projection))
}
