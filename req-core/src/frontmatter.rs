//! The document's namespace: the `prefix:` key of its YAML frontmatter.
//!
//! Two clauses meet here and they are **not** one check. `hashid::Prefix::parse` decides what
//! is a legal prefix; it accepts a `.` (Spike A3), and the resulting ids round-trip cleanly
//! while quietly splitting a requirement from its criteria. So `req` carries the dot refusal
//! itself, before delegating the rest.
//!
//! Ledger: R8, R9, R54.

use hashid::{IdError, Prefix};

use crate::error::ReqError;

/// The one key this file reads out of the frontmatter.
const PREFIX_KEY: &str = "prefix";

/// The value of `key:` in a YAML frontmatter body, at the top level.
fn value_of(body: &str, key: &str) -> Option<String> {
    body.lines()
        .filter_map(|line: &str| line.split_once(':'))
        .find(|(name, _): &(&str, &str)| name.trim() == key)
        .map(|(_, value): (&str, &str)| value.trim().to_owned())
}

/// Read the namespace a document's ids belong to.
///
/// # Errors
///
/// [`ReqError::MissingPrefix`] when the key is absent or empty, [`ReqError::DottedPrefix`]
/// when the value carries a `.`, and [`ReqError::UnparseablePrefix`] when `hashid` refuses it.
pub(crate) fn prefix_of(body: &str, path: &str) -> Result<Prefix, ReqError> {
    let declared: String = value_of(body, PREFIX_KEY).unwrap_or_default();
    if declared.is_empty() {
        return Err(ReqError::MissingPrefix {
            path: path.to_owned(),
        });
    }
    if declared.contains('.') {
        return Err(ReqError::DottedPrefix {
            path: path.to_owned(),
            prefix: declared,
        });
    }
    Prefix::parse(&declared).map_err(|error: IdError| ReqError::UnparseablePrefix {
        path: path.to_owned(),
        prefix: declared,
        reason: error.to_string(),
    })
}
