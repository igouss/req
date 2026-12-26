//! In-place editing by byte offset: the only way an existing id stays byte-identical.
//!
//! `mint` edits the operator's own files, and an already-addressed requirement must come out
//! of the run byte-for-byte unchanged. That rules out re-serialising the markdown, so an id is
//! spliced in at the offset where the construct's text begins. Spike A1: apply the edits
//! right-to-left, so every offset that has not been written yet is still a source offset.
//!
//! Ledger: R1, R38.

/// One id, written in front of the construct it addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Edit {
    /// The byte offset the construct's text begins at.
    at: usize,
    /// The text to write there, the spliced id and the space after it.
    text: String,
}

impl Edit {
    /// Write `id` in front of the construct whose text begins at `at`.
    pub(crate) fn address(at: usize, id: &str) -> Self {
        Self {
            at,
            text: format!("`{id}` "),
        }
    }
}

/// Apply every edit to `source`.
///
/// The edits are applied from the highest offset down, so an offset that has not been written
/// yet still points where it did in the source.
pub(crate) fn apply(source: &str, edits: Vec<Edit>) -> String {
    let mut ordered: Vec<Edit> = edits;
    ordered.sort_by_key(|edit: &Edit| std::cmp::Reverse(edit.at));
    let mut spliced: String = source.to_owned();
    for edit in ordered {
        let at: usize = edit.at.min(spliced.len());
        spliced.insert_str(at, &edit.text);
    }
    spliced
}
