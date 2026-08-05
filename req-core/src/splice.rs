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

#[cfg(test)]
mod tests {
    use super::{apply, Edit};

    /// R38 — the bytes an edit does not touch are the bytes that were there.
    #[test]
    fn splicing_leaves_every_other_byte_where_it_was() {
        // zero: no edit at all is the identity.
        assert_eq!(apply("## A requirement\n", Vec::new()), "## A requirement\n");
        // one: a single id in front of the heading text.
        assert_eq!(
            apply("## A requirement\n", vec![Edit::address(3, "req-x-8cda")]),
            "## `req-x-8cda` A requirement\n"
        );
    }

    /// R1 — many edits in one document land at the offsets the source had, not at the offsets
    /// the earlier edits left behind. Applied left-to-right, the second insertion here would
    /// land twelve bytes late.
    #[test]
    fn many_edits_use_source_offsets_whatever_order_they_arrive_in() {
        // many: two insertions, the later one given first.
        let source: &str = "## First\n\n## Second\n";
        let spliced: String = apply(
            source,
            vec![Edit::address(13, "req-x-zzz9"), Edit::address(3, "req-x-8cda")],
        );
        assert_eq!(spliced, "## `req-x-8cda` First\n\n## `req-x-zzz9` Second\n");
    }

    /// An id is written as a code span with one space after it, which is exactly what the
    /// parser reads back as an address.
    #[test]
    fn an_id_is_written_as_a_leading_code_span() {
        // one: the shape of a single edit.
        assert_eq!(
            apply("- The response carries the id.\n", vec![Edit::address(2, "req-x-8cda.1")]),
            "- `req-x-8cda.1` The response carries the id.\n"
        );
    }
}
