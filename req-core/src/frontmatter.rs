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

#[cfg(test)]
mod tests {
    use super::prefix_of;
    use crate::error::ReqError;

    /// R8 — the declared prefix is what every id in the document belongs to.
    #[test]
    fn a_declared_prefix_is_read_from_the_frontmatter() {
        // one: the only key.
        let only: String = prefix_of("prefix: req-x\n", "a.req.md")
            .map(|prefix: hashid::Prefix| prefix.as_str().to_owned())
            .unwrap_or_default();
        assert_eq!(only, "req-x");
        // many: one key among several, in any position.
        let among: String = prefix_of("title: Order intake\nprefix: req-order\n", "a.req.md")
            .map(|prefix: hashid::Prefix| prefix.as_str().to_owned())
            .unwrap_or_default();
        assert_eq!(among, "req-order");
    }

    /// R8 — a document with no namespace has no addresses, so it is a refusal naming the key.
    #[test]
    fn a_missing_or_empty_prefix_is_a_refusal() {
        // zero: no frontmatter keys at all.
        assert!(matches!(
            prefix_of("", "a.req.md"),
            Err(ReqError::MissingPrefix { .. })
        ));
        // one: the key is present but says nothing.
        assert!(matches!(
            prefix_of("prefix:\n", "a.req.md"),
            Err(ReqError::MissingPrefix { .. })
        ));
    }

    /// R9, R54 — Spike A3: `hashid` accepts a dotted prefix and every id built on it round
    /// trips, so the refusal has to live here or nowhere.
    #[test]
    fn a_dotted_prefix_is_refused_here_rather_than_delegated() {
        // one: the dot `hashid` would have accepted.
        assert!(hashid::Prefix::parse("req.x").is_ok());
        assert!(matches!(
            prefix_of("prefix: req.x\n", "a.req.md"),
            Err(ReqError::DottedPrefix { .. })
        ));
    }

    /// R8 — everything else about a prefix is `hashid`'s decision, reported verbatim.
    #[test]
    fn an_illegal_prefix_is_refused_with_hashids_reason() {
        // one: capitals and a space are outside the prefix charset.
        assert!(matches!(
            prefix_of("prefix: Order Intake\n", "a.req.md"),
            Err(ReqError::UnparseablePrefix { .. })
        ));
    }
}
