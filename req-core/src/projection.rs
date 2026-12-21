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
    /// `test` or `exempt`.
    pub(crate) verification: &'static str,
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
        verification: minted.verification().word(),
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

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{project, CriterionRow, ExemptRow, Projection, RequirementRow};
    use crate::document::Document;
    use crate::error::ReqError;
    use crate::parse;
    use crate::source::SourceDoc;

    /// Parse `body` under the `req-x` namespace.
    fn parsed(body: &str) -> Document {
        parse::document(&SourceDoc::matched(
            "a.req.md",
            format!("---\nprefix: req-x\n---\n\n{body}"),
        ))
        .expect("a parseable document")
    }

    /// The ids of the `requirements` table, in row order.
    fn requirement_order(projection: &Projection) -> Vec<String> {
        projection
            .requirements
            .iter()
            .map(|row: &RequirementRow| row.id.to_string())
            .collect()
    }

    /// The ids of the `criteria` table, in row order.
    fn criteria_order(projection: &Projection) -> Vec<String> {
        projection
            .criteria
            .iter()
            .map(|row: &CriterionRow| row.id.to_string())
            .collect()
    }

    /// R25, R45 — the rows are sorted by id, so source order cannot reach the output.
    #[test]
    fn rows_are_ordered_by_id_and_not_by_source_order() {
        // zero: no requirement, no rows.
        let empty: Projection = project(&[parsed("# A title\n")]).expect("a projection");
        assert_eq!(requirement_order(&empty), Vec::<String>::new());
        // one: a single row is trivially ordered.
        let single: Projection =
            project(&[parsed("## `req-x-8cda` A requirement\n")]).expect("a projection");
        assert_eq!(requirement_order(&single), vec!["req-x-8cda".to_owned()]);
        // many: written high-then-low, projected low-then-high.
        let pair: Projection = project(&[parsed(
            "## `req-x-zzz9` Second\n\n## `req-x-aaa1` First\n",
        )])
        .expect("a projection");
        assert_eq!(
            requirement_order(&pair),
            vec!["req-x-aaa1".to_owned(), "req-x-zzz9".to_owned()]
        );
    }

    /// R25 — a child path sorts numerically, so `.2` precedes `.10`.
    #[test]
    fn child_numbers_sort_numerically() {
        // many: two children whose lexical order is the reverse of their numeric order.
        let projection: Projection = project(&[parsed(
            "## `req-x-8cda` A requirement\n\n### Acceptance\n\n- `req-x-8cda.10` Ten.\n- `req-x-8cda.2` Two.\n",
        )])
        .expect("a projection");
        assert_eq!(
            criteria_order(&projection),
            vec!["req-x-8cda.2".to_owned(), "req-x-8cda.10".to_owned()]
        );
    }

    /// R27 — a criterion is exempt exactly when its requirement is.
    #[test]
    fn criteria_follow_their_requirements_exemption() {
        // one: an exempt requirement sends its criterion to the exempt table.
        let exempt: Projection = project(&[parsed(
            "## `req-x-q11c` A requirement\nverification: exempt\nverification-reason: audited\n\n### Acceptance\n\n- `req-x-q11c.1` One.\n",
        )])
        .expect("a projection");
        assert_eq!(exempt.criteria.len(), 0);
        assert_eq!(exempt.criteria_exempt.len(), 1);
        assert_eq!(
            exempt
                .criteria_exempt
                .first()
                .map(|row: &ExemptRow| row.reason.clone()),
            Some("audited".to_owned())
        );
        // many: a required requirement alongside it keeps its own criterion in `criteria`.
        let both: Projection = project(&[
            parsed(
                "## `req-x-q11c` A requirement\nverification: exempt\nverification-reason: audited\n\n### Acceptance\n\n- `req-x-q11c.1` One.\n",
            ),
            parse::document(&SourceDoc::matched(
                "b.req.md",
                "---\nprefix: req-x\n---\n\n## `req-x-8cda` Another\n\n### Acceptance\n\n- `req-x-8cda.1` One.\n",
            ))
            .expect("a parseable document"),
        ])
        .expect("a projection");
        assert_eq!(both.criteria.len(), 1);
        assert_eq!(both.criteria_exempt.len(), 1);
        assert_eq!(both.requirements.len(), 2);
    }

    /// A construct with no address cannot be projected, and dropping it silently would be the
    /// false green this tool exists to remove.
    #[test]
    fn an_unaddressed_construct_is_refused_rather_than_dropped() {
        // one: an unaddressed requirement.
        assert!(matches!(
            project(&[parsed("## A requirement\n")]),
            Err(ReqError::NotAddressed { .. })
        ));
        // many: an addressed requirement with one unaddressed criterion under it.
        assert!(matches!(
            project(&[parsed(
                "## `req-x-8cda` A requirement\n\n### Acceptance\n\n- `req-x-8cda.1` One.\n- Two.\n"
            )]),
            Err(ReqError::NotAddressed { .. })
        ));
    }
}
