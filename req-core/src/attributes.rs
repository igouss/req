//! The attribute block: the `key: value` lines immediately under a requirement's heading.
//!
//! Spike A1 Trap 2 — an attribute block and an ordinary paragraph are indistinguishable in
//! the markdown event stream. Only the raw source gap between the heading's line and the next
//! one tells them apart, so the block is read from the source, line by line, and stops at the
//! first line that is not `key: value` shaped.
//!
//! The key set is closed. A typo silently demoted to prose would move a requirement into the
//! required set without anybody deciding to, which is the false green this tool exists to
//! remove.
//!
//! Ledger: R11, R12, R13, R14, R28.

use crate::document::Verification;
use crate::error::ReqError;

/// The attribute that decides which set a requirement's criteria belong to.
const VERIFICATION: &str = "verification";
/// The attribute that explains an exemption.
const VERIFICATION_REASON: &str = "verification-reason";
/// The default verification word.
const TEST: &str = "test";
/// The word that declares a requirement out of the required set.
const EXEMPT: &str = "exempt";

/// The attribute lines read from one requirement's block.
#[derive(Debug, Default)]
pub(crate) struct Attributes {
    /// The `verification:` value, if the block declared one.
    verification: Option<String>,
    /// The `verification-reason:` value, if the block declared one.
    reason: Option<String>,
}

/// Is `line` shaped like an attribute — a bare key, a colon, and the rest?
fn split_attribute(line: &str) -> Option<(&str, &str)> {
    let (key, value): (&str, &str) = line.split_once(':')?;
    let usable: bool = !key.is_empty()
        && key
            .chars()
            .all(|character: char| character.is_ascii_alphanumeric() || character == '-');
    usable.then_some((key, value.trim()))
}

/// Read the attribute block that starts at `from`, the byte just past a heading's line.
///
/// # Errors
///
/// [`ReqError::UnknownAttribute`] when a key outside the closed set sits in attribute
/// position.
pub(crate) fn read(source: &str, from: usize, path: &str) -> Result<Attributes, ReqError> {
    let mut attributes: Attributes = Attributes::default();
    let tail: &str = source.get(from..).unwrap_or_default();
    for line in tail.lines() {
        let Some((key, value)) = split_attribute(line) else {
            break;
        };
        match key {
            VERIFICATION => attributes.verification = Some(value.to_owned()),
            VERIFICATION_REASON => attributes.reason = Some(value.to_owned()),
            other => {
                return Err(ReqError::UnknownAttribute {
                    path: path.to_owned(),
                    key: other.to_owned(),
                })
            }
        }
    }
    Ok(attributes)
}

/// Decide how a requirement is verified from the attributes it declared.
///
/// # Errors
///
/// [`ReqError::UnknownVerification`] outside the closed set, [`ReqError::ExemptWithoutReason`]
/// when an exemption is unexplained, [`ReqError::ReasonWithoutExemption`] when a reason is
/// given without one, and [`ReqError::ReasonHoldsNewline`] when a reason would break the
/// projection's one-line rows.
pub(crate) fn verification_of(
    attributes: &Attributes,
    path: &str,
    requirement: &str,
) -> Result<Verification, ReqError> {
    let word: &str = attributes.verification.as_deref().unwrap_or(TEST);
    let reason: &str = attributes.reason.as_deref().unwrap_or_default();
    if reason.contains('\n') {
        return Err(ReqError::ReasonHoldsNewline {
            path: path.to_owned(),
            requirement: requirement.to_owned(),
        });
    }
    match word {
        TEST => reason.is_empty().then_some(Verification::Test).ok_or_else(|| {
            ReqError::ReasonWithoutExemption {
                path: path.to_owned(),
                requirement: requirement.to_owned(),
            }
        }),
        EXEMPT => (!reason.is_empty())
            .then(|| Verification::Exempt {
                reason: reason.to_owned(),
            })
            .ok_or_else(|| ReqError::ExemptWithoutReason {
                path: path.to_owned(),
                requirement: requirement.to_owned(),
            }),
        other => Err(ReqError::UnknownVerification {
            path: path.to_owned(),
            value: other.to_owned(),
        }),
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{read, verification_of, Attributes};
    use crate::document::Verification;
    use crate::error::ReqError;

    /// The attributes of the whole of `source`, read from its first byte.
    fn attributes(source: &str) -> Result<Attributes, ReqError> {
        read(source, 0, "a.req.md")
    }

    /// The verification a block declares, or the error it earns.
    fn verification(source: &str) -> Result<Verification, ReqError> {
        verification_of(&attributes(source)?, "a.req.md", "req-x-8cda")
    }

    /// R11 — the block is however many `key: value` lines sit in attribute position.
    #[test]
    fn a_block_is_the_attribute_lines_and_stops_at_the_first_line_that_is_not_one() {
        // zero: the next line is prose, so the block is empty.
        let none: Attributes = attributes("Elaboration follows.\n").expect("prose is not an error");
        assert_eq!(none.verification, None);
        assert_eq!(none.reason, None);
        // one: a single attribute.
        let one: Attributes = attributes("verification: test\n").expect("a legal key");
        assert_eq!(one.verification.as_deref(), Some("test"));
        // many: two attributes, then prose, which ends the block.
        let two: Attributes =
            attributes("verification: exempt\nverification-reason: audited\n\nProse.\n")
                .expect("two legal keys");
        assert_eq!(two.verification.as_deref(), Some("exempt"));
        assert_eq!(two.reason.as_deref(), Some("audited"));
    }

    /// R14 — a blank line ends the block, so a key-looking line past it is prose. The blank
    /// line is the first line of the tail, and it is not attribute-shaped.
    #[test]
    fn a_blank_line_ends_the_block() {
        // one: the key sits one blank line too far down.
        let past: Attributes = attributes("\nverification: exempt\n").expect("prose is not an error");
        assert_eq!(past.verification, None);
    }

    /// R11 — a key outside the closed set is a refusal that names the key.
    #[test]
    fn a_key_outside_the_closed_set_is_refused() {
        // one: the typo that would otherwise move a requirement into the required set.
        assert!(matches!(
            attributes("verifcation: exempt\n"),
            Err(ReqError::UnknownAttribute { .. })
        ));
    }

    /// R12, R13 — the two words, and the reason each one demands.
    #[test]
    fn the_verification_words_and_their_reasons() {
        // zero: no attribute at all is the default.
        assert_eq!(verification("Prose.\n").ok(), Some(Verification::Test));
        // one: the default stated explicitly.
        assert_eq!(
            verification("verification: test\n").ok(),
            Some(Verification::Test)
        );
        // many: an exemption with its reason.
        assert_eq!(
            verification("verification: exempt\nverification-reason: audited\n").ok(),
            Some(Verification::Exempt {
                reason: "audited".to_owned()
            })
        );
    }

    /// R13 — the reason is required exactly when the requirement is exempt.
    #[test]
    fn a_reason_is_required_by_an_exemption_and_forbidden_without_one() {
        // zero: exempt with no reason line at all.
        assert!(matches!(
            verification("verification: exempt\n"),
            Err(ReqError::ExemptWithoutReason { .. })
        ));
        // one: exempt with an empty reason is the same hole.
        assert!(matches!(
            verification("verification: exempt\nverification-reason:\n"),
            Err(ReqError::ExemptWithoutReason { .. })
        ));
        // many: a reason without an exemption, whatever the verification word was.
        assert!(matches!(
            verification("verification-reason: audited\n"),
            Err(ReqError::ReasonWithoutExemption { .. })
        ));
        assert!(matches!(
            verification("verification: test\nverification-reason: audited\n"),
            Err(ReqError::ReasonWithoutExemption { .. })
        ));
    }

    /// R12 — a third word is a refusal naming the word, not a silent third state.
    #[test]
    fn a_verification_value_outside_the_closed_set_is_refused() {
        // one: the plausible-looking value that would otherwise be swallowed.
        assert!(matches!(
            verification("verification: manual\n"),
            Err(ReqError::UnknownVerification { .. })
        ));
    }

    /// R28 — the emitter writes a reason on one line, so a line break in one is refused at
    /// parse rather than assumed away at emit.
    #[test]
    fn a_reason_holding_a_line_break_is_refused() {
        // one: a reason assembled with a break in it.
        let broken: Attributes = Attributes {
            verification: Some("exempt".to_owned()),
            reason: Some("first\nsecond".to_owned()),
        };
        assert!(matches!(
            verification_of(&broken, "a.req.md", "req-x-8cda"),
            Err(ReqError::ReasonHoldsNewline { .. })
        ));
    }
}
