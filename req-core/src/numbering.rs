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

#[cfg(test)]
mod tests {
    use super::next_children;

    /// R21, R41 — the next number is the highest ever used plus one.
    #[test]
    fn the_next_number_is_above_every_number_already_taken() {
        // zero: nothing taken, so the first criterion is `.1`.
        assert_eq!(next_children(&[], 1), vec![1]);
        // one: `.1` taken, so the next is `.2`.
        assert_eq!(next_children(&[1], 1), vec![2]);
        // many: `.1` and `.3` taken, so the next is `.4` — `.2` is spent, not free.
        assert_eq!(next_children(&[1, 3], 1), vec![4]);
    }

    /// Several unaddressed criteria under one requirement take consecutive numbers.
    #[test]
    fn several_criteria_take_consecutive_numbers() {
        // zero: nothing to number.
        assert_eq!(next_children(&[1, 3], 0), Vec::<u32>::new());
        // one: a single number.
        assert_eq!(next_children(&[2], 1), vec![3]);
        // many: two numbers, consecutive, both above the highest taken.
        assert_eq!(next_children(&[1, 3], 2), vec![4, 5]);
    }

    /// The highest number decides, whatever order the taken numbers arrive in.
    #[test]
    fn the_order_of_the_taken_numbers_does_not_matter() {
        // many: the same set, forwards and backwards.
        assert_eq!(next_children(&[3, 1], 1), next_children(&[1, 3], 1));
    }
}
