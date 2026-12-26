//! Child numbering: which numbers the next criteria of a requirement take.
//!
//! A number is part of an id, so a number that has ever been used is spent. Deleting `.2`
//! does not free it: a citation of `.2` in a test, a commit message, or an audit note still
//! means the criterion that was deleted, and handing the number to a different criterion
//! would make that citation quietly wrong. The next number is therefore the highest ever
//! seen plus one, never the first gap.
//!
//! Ledger: R21, R41.

/// The number the first criterion of a requirement takes.
const FIRST_CHILD: u32 = 1;

/// The next `count` child numbers for a requirement whose criteria already hold `taken`.
///
/// The numbers are consecutive and start above every number in `taken`, so a retired number
/// is never reissued.
pub(crate) fn next_children(taken: &[u32], count: usize) -> Vec<u32> {
    let start: u32 = taken
        .iter()
        .copied()
        .max()
        .map_or(FIRST_CHILD, |highest: u32| highest.saturating_add(1));
    (0..count)
        .map(|step: usize| start.saturating_add(u32::try_from(step).unwrap_or(u32::MAX)))
        .collect()
}
