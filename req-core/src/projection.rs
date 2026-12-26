//! The projection value: the rows, ordered by id and by nothing else.
//!
//! Row order is derived from the ids alone, by a sort. It is never parse order — a document
//! whose requirements are reordered, or a glob that reaches its files in a different sequence,
//! must not move a byte. `hashid::Id`'s derived `Ord` reads prefix, then hash, then child path
//! numerically, so `.2` sorts before `.10` (Spike A3).
//!
//! A criterion is exempt exactly when its requirement is: the exemption is a property of the
//! obligation, and a criterion cannot be excused on its own.
//!
//! Every row carries the digest of its own statement. The id says which obligation the row
//! is; the digest says which wording of it the documents hold.
//!
//! Ledger: R25, R26, R27, R29, R45.

use hashid::Id;

use crate::digest::Digest;
use crate::document::{
    CriterionSlot, Document, MintedCriterion, MintedRequirement, RequirementSlot,
};
use crate::error::ReqError;

/// One row of the `requirements` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RequirementRow {
    /// Its id.
    pub(crate) id: Id,
    /// `requirement`, `invariant`, `property`, or `decision`.
    pub(crate) kind: &'static str,
    /// `test` or `exempt`.
    pub(crate) verification: &'static str,
    /// `none`, `benchmark`, `slo`, `statistical`, `bounded_model`, `proof`, or `invariant`.
    pub(crate) claim: &'static str,
    /// The digest of what it says.
    pub(crate) digest: Digest,
}

/// One row of the `criteria` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CriterionRow {
    /// Its id.
    pub(crate) id: Id,
    /// The requirement it belongs to.
    pub(crate) requirement: Id,
    /// The digest of what it says.
    pub(crate) digest: Digest,
}

/// One row of the `criteria_exempt` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExemptRow {
    /// Its id.
    pub(crate) id: Id,
    /// The requirement it belongs to.
    pub(crate) requirement: Id,
    /// The digest of what it says.
    pub(crate) digest: Digest,
    /// Why that requirement is out of the required set.
    pub(crate) reason: String,
}

/// The three tables, each already in id order.
#[derive(Debug, Default)]
pub(crate) struct Projection {
    /// Every requirement, exempt or not.
    pub(crate) requirements: Vec<RequirementRow>,
    /// The criteria of the requirements that are verified by test.
    pub(crate) criteria: Vec<CriterionRow>,
    /// The criteria of the requirements that are exempt.
    pub(crate) criteria_exempt: Vec<ExemptRow>,
}

/// An addressed criterion, or the refusal an unaddressed one earns.
fn addressed<'slot>(slot: &'slot CriterionSlot, path: &str) -> Result<&'slot MintedCriterion, ReqError> {
    match *slot {
        CriterionSlot::Minted(ref minted) => Ok(minted),
        CriterionSlot::Unminted(ref unminted) => Err(ReqError::NotAddressed {
            path: path.to_owned(),
            construct: unminted.text().to_owned(),
        }),
    }
}

/// Collect the rows one requirement contributes.
fn absorb(
    projection: &mut Projection,
    slot: &RequirementSlot,
    path: &str,
) -> Result<(), ReqError> {
    let minted: &MintedRequirement = match *slot {
        RequirementSlot::Minted(ref minted) => minted,
        RequirementSlot::Unminted(ref unminted) => {
            return Err(ReqError::NotAddressed {
                path: path.to_owned(),
                construct: unminted.title().to_owned(),
            })
        }
    };
    projection.requirements.push(RequirementRow {
        id: minted.id().clone(),
        kind: minted.kind().word(),
        verification: minted.verification().word(),
        claim: minted.claim().word(),
        digest: Digest::of(minted.statement()),
    });
    for slot in minted.criteria() {
        let criterion: &MintedCriterion = addressed(slot, path)?;
        let id: Id = criterion.id().clone();
        let digest: Digest = Digest::of(criterion.statement());
        match minted.verification().reason() {
            None => projection.criteria.push(CriterionRow {
                id,
                requirement: minted.id().clone(),
                digest,
            }),
            Some(reason) => projection.criteria_exempt.push(ExemptRow {
                id,
                requirement: minted.id().clone(),
                digest,
                reason: reason.to_owned(),
            }),
        }
    }
    Ok(())
}

/// Project `documents` into the three tables, sorted by id.
///
/// # Errors
///
/// [`ReqError::NotAddressed`] when a requirement or criterion carries no id, because a
/// construct with no address cannot be projected and dropping it silently would be exactly the
/// false green this tool removes.
pub(crate) fn project(documents: &[Document]) -> Result<Projection, ReqError> {
    let mut projection: Projection = Projection::default();
    for document in documents {
        for slot in document.requirements() {
            absorb(&mut projection, slot, document.path())?;
        }
    }
    projection
        .requirements
        .sort_by(|left: &RequirementRow, right: &RequirementRow| left.id.cmp(&right.id));
    projection
        .criteria
        .sort_by(|left: &CriterionRow, right: &CriterionRow| left.id.cmp(&right.id));
    projection
        .criteria_exempt
        .sort_by(|left: &ExemptRow, right: &ExemptRow| left.id.cmp(&right.id));
    Ok(projection)
}
