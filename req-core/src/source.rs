//! The input to every use case: path-tagged document text, and whether it is in scope.
//!
//! The shell reads files; the domain receives their bytes as values. The matched/unmatched
//! split is what makes "uniqueness is decided against the full default set, never against a
//! narrowed glob" checkable without a filesystem.
//!
//! Ledger: R20, R32.

/// One document's text, tagged with where it came from and whether the invocation's glob
/// selected it.
#[derive(Debug, Clone)]
pub struct SourceDoc {
    /// The path the shell read it from, as the operator would name it.
    path: String,
    /// The document's text, verbatim.
    text: String,
    /// Did the invocation's glob select this document?
    matched: bool,
}

impl SourceDoc {
    /// A document the invocation's glob selected: it may be minted into and it is projected.
    pub fn matched(path: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            text: text.into(),
            matched: true,
        }
    }

    /// A document the glob did not select. It is still parsed, because the ids it already
    /// holds are live and must never be issued again.
    pub fn unmatched(path: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            text: text.into(),
            matched: false,
        }
    }

    /// Where the document came from.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The document's text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Did the invocation's glob select it?
    #[must_use]
    pub fn is_matched(&self) -> bool {
        self.matched
    }
}

/// Every document one invocation may look at: the full default set, each tagged with whether
/// the invocation's glob selected it.
#[derive(Debug, Clone)]
pub struct SourceSet {
    /// The documents, in the order the shell discovered them.
    documents: Vec<SourceDoc>,
}

impl SourceSet {
    /// Build a set from documents the shell already read.
    #[must_use]
    pub fn new(documents: Vec<SourceDoc>) -> Self {
        Self { documents }
    }

    /// Every document, matched or not.
    #[must_use]
    pub fn documents(&self) -> &[SourceDoc] {
        &self.documents
    }

    /// Only the documents the invocation's glob selected.
    pub fn matched(&self) -> impl Iterator<Item = &SourceDoc> {
        self.documents
            .iter()
            .filter(|document: &&SourceDoc| document.is_matched())
    }
}

#[cfg(test)]
mod tests {
    use super::{SourceDoc, SourceSet};

    /// The matched half is what a mode acts on; the whole set is what uniqueness is decided
    /// against.
    #[test]
    fn the_matched_half_is_a_subset_of_the_whole_set() {
        // zero: an empty set has an empty matched half.
        let empty: SourceSet = SourceSet::new(Vec::new());
        assert_eq!(empty.documents().len(), 0);
        assert_eq!(empty.matched().count(), 0);

        // one: a single matched document is in both.
        let one: SourceSet = SourceSet::new(vec![SourceDoc::matched("a.req.md", "text")]);
        assert_eq!(one.documents().len(), 1);
        assert_eq!(one.matched().count(), 1);

        // many: an unmatched neighbour is in the whole set and out of the matched half.
        let many: SourceSet = SourceSet::new(vec![
            SourceDoc::matched("a.req.md", "text"),
            SourceDoc::unmatched("b.req.md", "text"),
        ]);
        assert_eq!(many.documents().len(), 2);
        assert_eq!(many.matched().count(), 1);
        assert_eq!(
            many.matched().next().map(SourceDoc::path),
            Some("a.req.md")
        );
    }

    /// The text a document carries is the text the shell read, verbatim.
    #[test]
    fn a_document_carries_its_path_and_its_text() {
        // one: the two fields a use case reads back.
        let document: SourceDoc = SourceDoc::unmatched("sub/b.req.md", "---\n");
        assert_eq!(document.path(), "sub/b.req.md");
        assert_eq!(document.text(), "---\n");
        assert!(!document.is_matched());
    }
}
