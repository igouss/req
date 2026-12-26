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

/// What kind of specification construct a requirement heading declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RequirementKind {
    /// A behavioural or product requirement (default).
    #[default]
    Requirement,
    /// A system invariant that must hold across all valid states.
    Invariant,
    /// A formal or property-based specification property.
    Property,
    /// An architectural or design decision.
    Decision,
}

impl RequirementKind {
    /// The word the projection carries in the `kind` column.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Requirement => "requirement",
            Self::Invariant => "invariant",
            Self::Property => "property",
            Self::Decision => "decision",
        }
    }
}

/// Epistemic claim-strength class declared for a requirement (`benchmark < slo < statistical < bounded_model < proof < invariant`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClaimClass {
    /// No lattice claim class declared (default).
    #[default]
    None,
    /// Reproducible benchmark claim (rank 1).
    Benchmark,
    /// Operational SLO claim (rank 2).
    Slo,
    /// Statistical evidence claim (rank 3).
    Statistical,
    /// Bounded model-checking claim (rank 4).
    BoundedModel,
    /// Formal proof claim (rank 5).
    Proof,
    /// Exhaustive invariant claim (rank 6).
    Invariant,
}

impl ClaimClass {
    /// The word the projection carries in the `claim` column.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Benchmark => "benchmark",
            Self::Slo => "slo",
            Self::Statistical => "statistical",
            Self::BoundedModel => "bounded_model",
            Self::Proof => "proof",
            Self::Invariant => "invariant",
        }
    }

    /// Lattice rank (`1..=6`), or `None` when no epistemic claim class is declared.
    #[must_use]
    pub const fn rank(self) -> Option<u8> {
        match self {
            Self::None => None,
            Self::Benchmark => Some(1),
            Self::Slo => Some(2),
            Self::Statistical => Some(3),
            Self::BoundedModel => Some(4),
            Self::Proof => Some(5),
            Self::Invariant => Some(6),
        }
    }
}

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
    /// What kind of specification construct it declares.
    kind: RequirementKind,
    /// How it is verified.
    verification: Verification,
    /// Its epistemic claim class.
    claim: ClaimClass,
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
        kind: RequirementKind,
        verification: Verification,
        claim: ClaimClass,
        criteria: Vec<CriterionSlot>,
    ) -> Self {
        Self {
            id,
            statement: statement.into(),
            kind,
            verification,
            claim,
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

    /// What kind of specification construct it declares.
    #[must_use]
    pub const fn kind(&self) -> RequirementKind {
        self.kind
    }

    /// How it is verified.
    #[must_use]
    pub fn verification(&self) -> &Verification {
        &self.verification
    }

    /// Its epistemic claim class.
    #[must_use]
    pub const fn claim(&self) -> ClaimClass {
        self.claim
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
    /// What kind of specification construct it declares.
    kind: RequirementKind,
    /// How it is verified.
    verification: Verification,
    /// Its epistemic claim class.
    claim: ClaimClass,
    /// Its acceptance criteria, all unaddressed, in source order.
    criteria: Vec<UnmintedCriterion>,
}

impl UnmintedRequirement {
    /// Record an unaddressed requirement and where its heading text begins.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        at: Offset,
        kind: RequirementKind,
        verification: Verification,
        claim: ClaimClass,
        criteria: Vec<UnmintedCriterion>,
    ) -> Self {
        Self {
            title: title.into(),
            at,
            kind,
            verification,
            claim,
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

    /// What kind of specification construct it declares.
    #[must_use]
    pub const fn kind(&self) -> RequirementKind {
        self.kind
    }

    /// How it is verified.
    #[must_use]
    pub fn verification(&self) -> &Verification {
        &self.verification
    }

    /// Its epistemic claim class.
    #[must_use]
    pub const fn claim(&self) -> ClaimClass {
        self.claim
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
    MintedRequirement::new(
        id,
        requirement.title,
        requirement.kind,
        requirement.verification,
        requirement.claim,
        criteria,
    )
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
