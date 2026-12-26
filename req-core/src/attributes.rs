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

use crate::document::{ClaimClass, RequirementKind, Verification};
use crate::error::ReqError;

/// The attribute that decides which set a requirement's criteria belong to.
const VERIFICATION: &str = "verification";
/// The attribute that explains an exemption.
const VERIFICATION_REASON: &str = "verification-reason";
/// The attribute that classifies what kind of specification construct a heading declares.
const KIND: &str = "kind";
/// The attribute that declares the epistemic claim-strength class.
const CLAIM: &str = "claim";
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
    /// The `kind:` value, if the block declared one.
    kind: Option<String>,
    /// The `claim:` value, if the block declared one.
    claim: Option<String>,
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
            KIND => attributes.kind = Some(value.to_owned()),
            CLAIM => attributes.claim = Some(value.to_owned()),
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

/// Decide the requirement kind from the attributes it declared.
///
/// # Errors
///
/// [`ReqError::UnknownKind`] when `kind:` is outside the closed set.
pub(crate) fn kind_of(attributes: &Attributes, path: &str) -> Result<RequirementKind, ReqError> {
    match attributes.kind.as_deref() {
        None | Some("requirement") => Ok(RequirementKind::Requirement),
        Some("invariant") => Ok(RequirementKind::Invariant),
        Some("property") => Ok(RequirementKind::Property),
        Some("decision") => Ok(RequirementKind::Decision),
        Some(other) => Err(ReqError::UnknownKind {
            path: path.to_owned(),
            value: other.to_owned(),
        }),
    }
}

/// Decide the epistemic claim class from the attributes it declared.
///
/// # Errors
///
/// [`ReqError::UnknownClaim`] when `claim:` is outside the closed set.
pub(crate) fn claim_of(attributes: &Attributes, path: &str) -> Result<ClaimClass, ReqError> {
    match attributes.claim.as_deref() {
        None | Some("none") => Ok(ClaimClass::None),
        Some("benchmark") => Ok(ClaimClass::Benchmark),
        Some("slo") => Ok(ClaimClass::Slo),
        Some("statistical") => Ok(ClaimClass::Statistical),
        Some("bounded_model") => Ok(ClaimClass::BoundedModel),
        Some("proof") => Ok(ClaimClass::Proof),
        Some("invariant") => Ok(ClaimClass::Invariant),
        Some(other) => Err(ReqError::UnknownClaim {
            path: path.to_owned(),
            value: other.to_owned(),
        }),
    }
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
