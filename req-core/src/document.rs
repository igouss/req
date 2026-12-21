//! The parsed model, and the type that makes re-minting unrepresentable.
//!
//! A heading slot is an enum: [`RequirementSlot::Minted`] carries a [`hashid::Id`] and offers
//! no way to replace it, [`RequirementSlot::Unminted`] carries none. [`assign_id`] accepts
//! only the unminted half, and nothing converts a minted requirement back. Overwriting an id
//! is therefore not a rule someone can forget to check — it is a program that does not
//! compile.
//!
//! Ledger: R2, R10, R19, R32, R39.

use hashid::{Id, Prefix};

/// The byte offset in a source document where a construct's text begins — the splice point an
/// id is written to when the construct is minted.
pub type Offset = usize;

/// How a requirement is verified. The set is closed: a value outside it is a refusal, never a
/// silent third state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verification {
    /// The default. The requirement's criteria belong to the required set.
    Test,
    /// Declared out of the required set, with the reason that decision was taken.
    Exempt {
        /// Why no test can discharge this requirement.
        reason: String,
    },
}

impl Verification {
    /// The word the projection carries in the `verification` column.
    #[must_use]
    pub fn word(&self) -> &'static str {
        match *self {
            Self::Test => "test",
            Self::Exempt { .. } => "exempt",
        }
    }

    /// The declared reason, present only on an exemption.
    #[must_use]
    pub fn reason(&self) -> Option<&str> {
        match *self {
            Self::Test => None,
            Self::Exempt { ref reason } => Some(reason),
        }
    }
}

/// An acceptance criterion that already carries its id.
#[derive(Debug, Clone)]
pub struct MintedCriterion {
    /// Its full absolute id, parsed from the code span written in the source.
    id: Id,
    /// What it says: the item's plain text after the id.
    statement: String,
}

impl MintedCriterion {
    /// Wrap an id that was read from the source, with the statement written after it.
    #[must_use]
    pub fn new(id: Id, statement: impl Into<String>) -> Self {
        Self {
            id,
            statement: statement.into(),
        }
    }

    /// Its id.
    #[must_use]
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// What it says. The projection carries a digest of this text, never the text.
    #[must_use]
    pub fn statement(&self) -> &str {
        &self.statement
    }
}

/// An acceptance criterion that carries no id yet.
#[derive(Debug, Clone)]
pub struct UnmintedCriterion {
    /// Where its text starts, so an id can be spliced in front of it.
    at: Offset,
    /// Its text, used only to name it in a refusal.
    text: String,
}

impl UnmintedCriterion {
    /// Record an unaddressed criterion and where its text begins.
    #[must_use]
    pub fn new(at: Offset, text: impl Into<String>) -> Self {
        Self {
            at,
            text: text.into(),
        }
    }

    /// Where its text begins.
    #[must_use]
    pub fn at(&self) -> Offset {
        self.at
    }

    /// Its text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// A criterion, addressed or not.
#[derive(Debug, Clone)]
pub enum CriterionSlot {
    /// It already has an id.
    Minted(MintedCriterion),
    /// It has none.
    Unminted(UnmintedCriterion),
}

/// A requirement that already carries its id.
#[derive(Debug, Clone)]
pub struct MintedRequirement {
    /// Its id, parsed from the code span written in the source.
    id: Id,
    /// What it says: the heading's plain text after the id.
    statement: String,
    /// How it is verified.
    verification: Verification,
    /// Its acceptance criteria, in source order.
    criteria: Vec<CriterionSlot>,
}

impl MintedRequirement {
    /// Wrap an id that was read from the source, with the statement written after it and the
    /// criteria written under it.
    #[must_use]
    pub fn new(
        id: Id,
        statement: impl Into<String>,
        verification: Verification,
        criteria: Vec<CriterionSlot>,
    ) -> Self {
        Self {
            id,
            statement: statement.into(),
            verification,
            criteria,
        }
    }

    /// What it says. The projection carries a digest of this text, never the text.
    #[must_use]
    pub fn statement(&self) -> &str {
        &self.statement
    }

    /// Its id. There is no setter, and that absence is the mint-once guarantee.
    #[must_use]
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// How it is verified.
    #[must_use]
    pub fn verification(&self) -> &Verification {
        &self.verification
    }

    /// Its acceptance criteria, in source order.
    #[must_use]
    pub fn criteria(&self) -> &[CriterionSlot] {
        &self.criteria
    }
}

/// A requirement that carries no id yet. Its criteria carry none either: a criterion cannot
/// name a parent that does not exist.
#[derive(Debug, Clone)]
pub struct UnmintedRequirement {
    /// The heading's plain text — the title an id is minted from.
    title: String,
    /// Where the heading's text starts, so an id can be spliced in front of it.
    at: Offset,
    /// How it is verified.
    verification: Verification,
    /// Its acceptance criteria, all unaddressed, in source order.
    criteria: Vec<UnmintedCriterion>,
}

impl UnmintedRequirement {
    /// Record an unaddressed requirement and where its heading text begins.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        at: Offset,
        verification: Verification,
        criteria: Vec<UnmintedCriterion>,
    ) -> Self {
        Self {
            title: title.into(),
            at,
            verification,
            criteria,
        }
    }

    /// The heading's plain text.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Where the heading's text begins.
    #[must_use]
    pub fn at(&self) -> Offset {
        self.at
    }

    /// How it is verified.
    #[must_use]
    pub fn verification(&self) -> &Verification {
        &self.verification
    }

    /// Its unaddressed acceptance criteria, in source order.
    #[must_use]
    pub fn criteria(&self) -> &[UnmintedCriterion] {
        &self.criteria
    }
}

/// Give an unaddressed requirement its id.
///
/// This is the whole mint-once seam. It consumes the [`UnmintedRequirement`] and there is no
/// path back from a [`MintedRequirement`], so no call site can overwrite an id that is already
/// there — the compiler refuses the program rather than a runtime guard refusing the run.
#[must_use]
pub fn assign_id(requirement: UnmintedRequirement, id: Id) -> MintedRequirement {
    let criteria: Vec<CriterionSlot> = requirement
        .criteria
        .into_iter()
        .map(CriterionSlot::Unminted)
        .collect();
    MintedRequirement::new(id, requirement.title, requirement.verification, criteria)
}

/// A requirement, addressed or not.
#[derive(Debug, Clone)]
pub enum RequirementSlot {
    /// It already has an id.
    Minted(MintedRequirement),
    /// It has none.
    Unminted(UnmintedRequirement),
}

/// One parsed requirements document.
#[derive(Debug, Clone)]
pub struct Document {
    /// Where the shell read it from.
    path: String,
    /// Its text, kept so the mint plan can splice into it.
    text: String,
    /// The namespace every id in it belongs to.
    prefix: Prefix,
    /// Whether the invocation's glob selected it.
    matched: bool,
    /// Its requirements, in source order.
    requirements: Vec<RequirementSlot>,
}

impl Document {
    /// Assemble a parsed document.
    #[must_use]
    pub fn new(
        path: impl Into<String>,
        text: impl Into<String>,
        prefix: Prefix,
        matched: bool,
        requirements: Vec<RequirementSlot>,
    ) -> Self {
        Self {
            path: path.into(),
            text: text.into(),
            prefix,
            matched,
            requirements,
        }
    }

    /// Where the shell read it from.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Its text, verbatim.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The namespace every id in it belongs to.
    #[must_use]
    pub fn prefix(&self) -> &Prefix {
        &self.prefix
    }

    /// Whether the invocation's glob selected it.
    #[must_use]
    pub fn is_matched(&self) -> bool {
        self.matched
    }

    /// Its requirements, in source order.
    #[must_use]
    pub fn requirements(&self) -> &[RequirementSlot] {
        &self.requirements
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{
        assign_id, CriterionSlot, MintedRequirement, UnmintedCriterion, UnmintedRequirement,
        Verification,
    };
    use hashid::Id;

    /// The id an assignment carries through, parsed once for the whole module.
    fn an_id() -> Id {
        Id::parse("req-x-8cda").expect("a literal id parses")
    }

    /// R19, R39 — assignment carries every criterion across, still unaddressed, so the mint
    /// arithmetic that follows sees exactly what the source held.
    #[test]
    fn assignment_carries_the_criteria_across_unaddressed() {
        // zero: a requirement with no acceptance list.
        let bare: MintedRequirement =
            assign_id(UnmintedRequirement::new("A", 0, Verification::Test, Vec::new()), an_id());
        assert_eq!(bare.criteria().len(), 0);
        assert_eq!(bare.id(), &an_id());

        // one: a single criterion.
        let single: MintedRequirement = assign_id(
            UnmintedRequirement::new(
                "A",
                0,
                Verification::Test,
                vec![UnmintedCriterion::new(7, "first")],
            ),
            an_id(),
        );
        assert_eq!(single.criteria().len(), 1);
        assert!(matches!(single.criteria()[0], CriterionSlot::Unminted(_)));

        // many: two criteria keep their source order and their offsets.
        let pair: MintedRequirement = assign_id(
            UnmintedRequirement::new(
                "A",
                0,
                Verification::Test,
                vec![
                    UnmintedCriterion::new(7, "first"),
                    UnmintedCriterion::new(21, "second"),
                ],
            ),
            an_id(),
        );
        let offsets: Vec<usize> = pair
            .criteria()
            .iter()
            .filter_map(|slot: &CriterionSlot| match *slot {
                CriterionSlot::Unminted(ref criterion) => Some(criterion.at()),
                CriterionSlot::Minted(_) => None,
            })
            .collect();
        assert_eq!(offsets, vec![7, 21]);
    }

    /// Assignment preserves the verification decision; minting an address is not a licence to
    /// change what the requirement claims.
    #[test]
    fn assignment_preserves_the_verification() {
        // one: an exemption survives the assignment with its reason intact.
        let exempt: MintedRequirement = assign_id(
            UnmintedRequirement::new(
                "A",
                0,
                Verification::Exempt {
                    reason: "no test can wait seven years".to_owned(),
                },
                Vec::new(),
            ),
            an_id(),
        );
        assert_eq!(exempt.verification().word(), "exempt");
        assert_eq!(
            exempt.verification().reason(),
            Some("no test can wait seven years")
        );
    }

    /// The two words the projection may carry, and the one that carries a reason.
    #[test]
    fn a_verification_renders_as_one_of_two_words() {
        // zero: the default carries no reason.
        assert_eq!(Verification::Test.word(), "test");
        assert_eq!(Verification::Test.reason(), None);
        // one: the exemption carries exactly one.
        let exempt: Verification = Verification::Exempt {
            reason: "audited".to_owned(),
        };
        assert_eq!(exempt.word(), "exempt");
        assert_eq!(exempt.reason(), Some("audited"));
    }
}
