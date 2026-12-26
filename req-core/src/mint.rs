//! The `mint` use case: a complete plan, or nothing at all.
//!
//! Every document in the default set is parsed, whether the glob selected it or not, because
//! an id living in an unselected document is still live. Every edit for every selected
//! document is computed before a single byte is written — this function writes nothing, and
//! the shell writes only a plan that came back whole. A partially minted document set is a
//! defect: half the citations in the tree would resolve and half would not.
//!
//! Ledger: R1, R2, R19, R20, R21, R34, R38, R40, R41, R42.

use chrono::{DateTime, Utc};
use std::collections::BTreeSet;

use hashid::{Id, IdConfig, Minter, Request, StoreError};

use crate::document::{
    assign_id, CriterionSlot, Document, MintedRequirement, RequirementSlot, UnmintedRequirement,
};
use crate::error::ReqError;
use crate::numbering::next_children;
use crate::declared;
use crate::parse;
use crate::registry::{self, Issued, Record, Registry};
use crate::source::SourceSet;
use crate::splice::{self, Edit};

/// The instant a mint runs at. `hashid` disambiguates two same-titled requirements by their
/// creation time, so the instant is an input — and it arrives as a value, because the domain
/// never reads a clock.
#[derive(Debug, Clone, Copy)]
pub struct MintSeed {
    /// When the run happened.
    at: DateTime<Utc>,
}

impl MintSeed {
    /// Seed a mint with the instant the shell observed.
    #[must_use]
    pub fn at(instant: DateTime<Utc>) -> Self {
        Self { at: instant }
    }

    /// The instant.
    #[must_use]
    pub fn instant(&self) -> DateTime<Utc> {
        self.at
    }
}

/// One document a mint would rewrite, with the ids it gained.
#[derive(Debug, Clone)]
pub struct MintedDocument {
    /// Where the shell read it from, and where it must be written back.
    path: String,
    /// Its full text after every id has been spliced in.
    text: String,
    /// The ids this document gained, in source order.
    minted: Vec<Id>,
}

impl MintedDocument {
    /// Where the document must be written back.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Its full text after minting.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The ids it gained.
    #[must_use]
    pub fn minted(&self) -> &[Id] {
        &self.minted
    }
}

/// A complete mint: every document that changed, and every id that was issued.
///
/// A plan is total by construction. It exists only when every document in the set could be
/// planned, so the shell can write all of it without ever having to undo half of it.
#[derive(Debug, Clone, Default)]
pub struct MintPlan {
    /// The documents whose bytes changed, in discovery order.
    documents: Vec<MintedDocument>,
    /// Every id the run issued, across every document.
    minted: Vec<Id>,
    /// A registry record for every id the run issued.
    records: Vec<Record>,
}

impl MintPlan {
    /// The documents whose bytes changed. A document with nothing to mint is absent, so a
    /// clean run touches no file at all.
    #[must_use]
    pub fn documents(&self) -> &[MintedDocument] {
        &self.documents
    }

    /// Every id the run issued.
    #[must_use]
    pub fn minted_ids(&self) -> &[Id] {
        &self.minted
    }

    /// The registry record of every id the run issued. The shell writes these before the
    /// documents: a record without its construct is a retired id, harmless, while a construct
    /// without its record is a refusal on the next run.
    #[must_use]
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// Would this plan change anything?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.documents.is_empty()
    }
}

/// The edits and ids one document's mint produces.
#[derive(Default)]
struct DocumentMint {
    /// Where each new id is written.
    edits: Vec<Edit>,
    /// The ids issued, in source order.
    minted: Vec<Id>,
}

/// The child numbers of `parent` that are spent: every one a document declares or the
/// registry remembers, so a criterion deleted from its document keeps its number.
fn taken_children(parent: &Id, live: &BTreeSet<Id>) -> Vec<u32> {
    live.iter()
        .filter(|id: &&Id| id.parent().as_ref() == Some(parent))
        .filter_map(|id: &Id| id.child_path().last().copied())
        .collect()
}

/// Number every unaddressed criterion of `requirement`, in source order.
fn mint_criteria(
    requirement: &MintedRequirement,
    live: &mut BTreeSet<Id>,
    into: &mut DocumentMint,
) {
    let unaddressed: Vec<usize> = requirement
        .criteria()
        .iter()
        .filter_map(|slot: &CriterionSlot| match *slot {
            CriterionSlot::Unminted(ref criterion) => Some(criterion.at()),
            CriterionSlot::Minted(_) => None,
        })
        .collect();
    let numbers: Vec<u32> =
        next_children(&taken_children(requirement.id(), live), unaddressed.len());
    for (at, number) in unaddressed.into_iter().zip(numbers) {
        let id: Id = requirement.id().child(number);
        into.edits.push(Edit::address(at, &id.to_string()));
        live.insert(id.clone());
        into.minted.push(id);
    }
}

/// Issue an id for `requirement`, and record it as live before anything else is minted.
fn mint_requirement(
    requirement: &UnmintedRequirement,
    minter: &Minter,
    seed: MintSeed,
    live: &mut BTreeSet<Id>,
) -> Result<Id, ReqError> {
    let request: Request<'_> = Request::new(requirement.title())
        .at(seed.instant())?
        .with_population(live.len());
    let id: Id = minter.mint(&request, |candidate: &Id| -> Result<bool, StoreError> {
        Ok(live.contains(candidate))
    })?;
    live.insert(id.clone());
    Ok(id)
}

/// Plan every edit one document needs.
fn mint_document(
    document: &Document,
    seed: MintSeed,
    live: &mut BTreeSet<Id>,
) -> Result<DocumentMint, ReqError> {
    let issuer: Minter = Minter::with_config(IdConfig::new(document.prefix().clone()));
    let mut mint: DocumentMint = DocumentMint::default();
    for slot in document.requirements() {
        match *slot {
            RequirementSlot::Minted(ref minted) => mint_criteria(minted, live, &mut mint),
            RequirementSlot::Unminted(ref unminted) => {
                let id: Id = mint_requirement(unminted, &issuer, seed, live)?;
                mint.edits.push(Edit::address(unminted.at(), &id.to_string()));
                mint.minted.push(id.clone());
                let addressed: MintedRequirement = assign_id(unminted.clone(), id);
                mint_criteria(&addressed, live, &mut mint);
            }
        }
    }
    Ok(mint)
}

/// Plan the ids every unaddressed requirement and criterion in the matched documents needs.
///
/// # Errors
///
/// Any [`ReqError`] a document in the **full** set earns, including
/// [`ReqError::DuplicateId`], [`ReqError::Unrecorded`] when a declared id has no registry
/// record, and [`ReqError::IdSpace`] when `hashid` runs out of room rather than reissue a live
/// id.
pub fn plan_mint(
    sources: &SourceSet,
    registry: &Registry,
    seed: MintSeed,
) -> Result<MintPlan, ReqError> {
    let documents: Vec<Document> = sources
        .documents()
        .iter()
        .map(parse::document)
        .collect::<Result<Vec<Document>, ReqError>>()?;
    let mut live: BTreeSet<Id> = registry::live(&declared::build(&documents)?, registry)?;

    let mut plan: MintPlan = MintPlan::default();
    for document in documents.iter().filter(|document: &&Document| document.is_matched()) {
        let mint: DocumentMint = mint_document(document, seed, &mut live)?;
        if mint.edits.is_empty() {
            continue;
        }
        plan.minted.extend(mint.minted.iter().cloned());
        plan.records.extend(mint.minted.iter().map(|id: &Id| {
            Record::new(id.clone(), document.path(), Issued::Minted(seed.instant()))
        }));
        plan.documents.push(MintedDocument {
            path: document.path().to_owned(),
            text: splice::apply(document.text(), mint.edits),
            minted: mint.minted,
        });
    }
    Ok(plan)
}
