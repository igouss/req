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

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::generate;
    use crate::source::{SourceDoc, SourceSet};

    /// A matched document holding `body` under the `req-x` namespace.
    fn doc(path: &str, body: &str) -> SourceDoc {
        SourceDoc::matched(path, format!("---\nprefix: req-x\n---\n\n{body}"))
    }

    /// The projection of `documents`, as text.
    fn projection(documents: Vec<SourceDoc>) -> String {
        String::from_utf8(generate(&SourceSet::new(documents)).expect("a projection"))
            .expect("utf-8")
    }

    /// R24 — zero documents is a conforming projection, not a refusal. A tool that refused
    /// here would make "nobody has written a requirement yet" unrepresentable.
    #[test]
    fn the_matched_set_may_be_empty_one_document_or_many() {
        // zero: no document at all.
        assert_eq!(
            projection(Vec::new()),
            "format: 2\nrequirements[0]{id,verification,digest}:\ncriteria[0]{id,requirement,digest}:\ncriteria_exempt[0]{id,requirement,digest,reason}:\n"
        );
        // one: a single document contributes its rows.
        assert!(projection(vec![doc("a.req.md", "## `req-x-8cda` A requirement\n")])
            .contains("req-x-8cda,test"));
        // many: two documents contribute a merged, id-ordered table.
        let both: String = projection(vec![
            doc("b.req.md", "## `req-x-zzz9` Second\n"),
            doc("a.req.md", "## `req-x-aaa1` First\n"),
        ]);
        assert!(both.contains("requirements[2]{id,verification,digest}:\n  req-x-aaa1,test,a151ceb1711aad52\n  req-x-zzz9,test,8b88a85089561b79\n"));
    }

    /// R20 — an unmatched document is never projected: the glob decides what is written out,
    /// even though every document decides what ids are live.
    #[test]
    fn an_unmatched_document_contributes_no_row() {
        // one: one matched document beside one unmatched one.
        let sources: SourceSet = SourceSet::new(vec![
            doc("a.req.md", "## `req-x-8cda` A requirement\n"),
            SourceDoc::unmatched(
                "b.req.md",
                "---\nprefix: req-x\n---\n\n## `req-x-q11c` Another\n",
            ),
        ]);
        let bytes: String =
            String::from_utf8(generate(&sources).expect("a projection")).expect("utf-8");
        assert!(bytes.contains("req-x-8cda"));
        assert!(!bytes.contains("req-x-q11c"));
    }

    /// R4, R29, R44 — the same input yields the same bytes, every time.
    #[test]
    fn the_projection_is_a_function_of_its_input_alone() {
        // one: the same document, twice.
        let source: SourceDoc = doc("a.req.md", "## `req-x-8cda` A requirement\n");
        assert_eq!(
            projection(vec![source.clone()]),
            projection(vec![source])
        );
    }
}
