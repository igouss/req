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

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{plan_mint, MintPlan, MintSeed};
    use crate::declared;
    use crate::error::ReqError;
    use crate::parse;
    use crate::registry::{adopt, Issued, Record, RecordFile, Registry};
    use crate::source::{SourceDoc, SourceSet};
    use chrono::{DateTime, Utc};

    /// The instant every mint in this module runs at.
    fn instant() -> MintSeed {
        MintSeed::at(
            "2026-07-10T12:34:56.789012345Z"
                .parse::<DateTime<Utc>>()
                .expect("a fixed instant"),
        )
    }

    /// A matched document holding `body` under the `req-x` namespace.
    fn doc(path: &str, body: &str) -> SourceDoc {
        SourceDoc::matched(path, format!("---\nprefix: req-x\n---\n\n{body}"))
    }

    /// The registry recording every id `documents` declare, plus `retired`.
    fn recording(documents: &[SourceDoc], retired: &[&str]) -> Registry {
        let parsed: Vec<crate::document::Document> = documents
            .iter()
            .filter_map(|source: &SourceDoc| parse::document(source).ok())
            .collect();
        let declared_ids: std::collections::BTreeMap<hashid::Id, String> =
            declared::build(&parsed).unwrap_or_default();
        let mut records: Vec<Record> = adopt(&declared_ids, &Registry::default());
        records.extend(retired.iter().map(|text: &&str| {
            Record::new(
                hashid::Id::parse(text).expect("an id"),
                "gone.req.md",
                Issued::BeforeRegistry,
            )
        }));
        let files: Vec<RecordFile> = records
            .iter()
            .map(|record: &Record| RecordFile::new(record.file_name(), record.text()))
            .collect();
        Registry::read(&files).expect("a registry")
    }

    /// The plan for `documents`, against a registry recording what they declare.
    fn plan(documents: Vec<SourceDoc>) -> MintPlan {
        let registry: Registry = recording(&documents, &[]);
        plan_mint(&SourceSet::new(documents), &registry, instant()).expect("a plan")
    }

    /// R2, R19 — a document with nothing to mint yields no edit, so the shell writes no file
    /// and the bytes on disk cannot move.
    #[test]
    fn a_document_with_nothing_to_mint_is_absent_from_the_plan() {
        // zero: no document at all.
        assert!(plan(Vec::new()).is_empty());
        // one: one fully addressed document.
        assert!(plan(vec![doc("a.req.md", "## `req-x-8cda` A requirement\n")]).is_empty());
        // many: two of them.
        assert!(plan(vec![
            doc("a.req.md", "## `req-x-8cda` A requirement\n"),
            doc("b.req.md", "## `req-x-q11c` Another\n"),
        ])
        .is_empty());
    }

    /// R1, R38 — an unaddressed requirement gains an id; the addressed one beside it does not
    /// move a byte.
    #[test]
    fn only_the_unaddressed_gains_an_id() {
        // one: one addressed heading, one unaddressed heading.
        let planned: MintPlan = plan(vec![doc(
            "a.req.md",
            "## `req-x-8cda` A requirement\n\n## Another requirement\n",
        )]);
        assert_eq!(planned.minted_ids().len(), 1);
        let text: String = planned
            .documents()
            .first()
            .map(|document: &super::MintedDocument| document.text().to_owned())
            .unwrap_or_default();
        assert!(text.contains("## `req-x-8cda` A requirement"), "{text}");
        assert!(text.contains("Another requirement"), "{text}");
    }

    /// R21, R41 — a retired child number is spent. `.1` and `.3` present means the next one is
    /// `.4`, and `.2` never comes back.
    #[test]
    fn a_retired_child_number_is_never_reissued() {
        // many: two numbers taken with a gap between them, one criterion to number.
        let planned: MintPlan = plan(vec![doc(
            "a.req.md",
            "## `req-x-8cda` A requirement\n\n### Acceptance\n\n- `req-x-8cda.1` One.\n- `req-x-8cda.3` Three.\n- Four.\n",
        )]);
        let minted: Vec<String> = planned
            .minted_ids()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(minted, vec!["req-x-8cda.4".to_owned()]);
    }

    /// R16, R21 — the first criterion of a requirement takes `.1`, and several take
    /// consecutive numbers.
    #[test]
    fn criteria_are_numbered_from_one_upwards() {
        // zero: no criterion, no child id.
        assert_eq!(
            plan(vec![doc("a.req.md", "## `req-x-8cda` A requirement\n")])
                .minted_ids()
                .len(),
            0
        );
        // many: two unaddressed criteria under an addressed requirement.
        let planned: MintPlan = plan(vec![doc(
            "a.req.md",
            "## `req-x-8cda` A requirement\n\n### Acceptance\n\n- One.\n- Two.\n",
        )]);
        let minted: Vec<String> = planned
            .minted_ids()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            minted,
            vec!["req-x-8cda.1".to_owned(), "req-x-8cda.2".to_owned()]
        );
    }

    /// R20, R40 — the registry is the full default set. An id live in a document the glob did
    /// not select is still live, and the same seed must not hand it out again.
    #[test]
    fn an_id_live_in_an_unmatched_document_is_never_reissued() {
        // one: one matched document, one unmatched neighbour holding the id.
        let alone: MintPlan = plan(vec![doc("a.req.md", "## A requirement\n")]);
        let issued: String = alone
            .minted_ids()
            .first()
            .map(ToString::to_string)
            .unwrap_or_default();
        let neighbour: SourceDoc = SourceDoc::unmatched(
            "b.req.md",
            format!("---\nprefix: req-x\n---\n\n## `{issued}` Another\n"),
        );
        let beside: MintPlan = plan(vec![doc("a.req.md", "## A requirement\n"), neighbour]);
        let reissued: String = beside
            .minted_ids()
            .first()
            .map(ToString::to_string)
            .unwrap_or_default();
        assert_ne!(reissued, issued);
        assert_ne!(reissued, "");
    }

    /// R20 — an unmatched document is never edited, however much it has to mint.
    #[test]
    fn an_unmatched_document_is_never_edited() {
        // one: the only unaddressed requirement sits in the unmatched document.
        let planned: MintPlan = plan(vec![SourceDoc::unmatched(
            "b.req.md",
            "---\nprefix: req-x\n---\n\n## A requirement\n",
        )]);
        assert!(planned.is_empty());
    }

    /// R34, R42 — a plan is total or it does not exist. One refusing document means no plan,
    /// so the shell has nothing to write and no document can be half-minted.
    #[test]
    fn one_refusing_document_means_no_plan_at_all() {
        // many: a document that would mint cleanly beside one that cannot.
        let refused: Result<MintPlan, ReqError> = plan_mint(
            &SourceSet::new(vec![
                doc("a.req.md", "## A requirement\n"),
                doc(
                    "b.req.md",
                    "## `req-x-q11c` Another\n\n### Acceptance\n\n1. `req-x-q11c.1` One.\n",
                ),
            ]),
            &Registry::default(),
            instant(),
        );
        assert!(matches!(
            refused,
            Err(ReqError::OrderedAcceptanceList { .. })
        ));
    }

    /// R1 — a freshly minted requirement numbers its own criteria from one, in the same run.
    #[test]
    fn a_fresh_requirement_and_its_criteria_are_minted_together() {
        // many: one unaddressed heading with two unaddressed criteria under it.
        let planned: MintPlan = plan(vec![doc(
            "a.req.md",
            "## A requirement\n\n### Acceptance\n\n- One.\n- Two.\n",
        )]);
        assert_eq!(planned.minted_ids().len(), 3);
        let text: String = planned
            .documents()
            .first()
            .map(|document: &super::MintedDocument| document.text().to_owned())
            .unwrap_or_default();
        let root: String = planned
            .minted_ids()
            .first()
            .map(ToString::to_string)
            .unwrap_or_default();
        assert!(text.contains(&format!("`{root}.1`")), "{text}");
        assert!(text.contains(&format!("`{root}.2`")), "{text}");
    }

    /// A number the registry remembers is spent even after its criterion left the document.
    #[test]
    fn a_child_number_only_the_registry_remembers_is_never_reissued() {
        // one: `.3` was deleted from the document; the next criterion takes `.4`.
        let documents: Vec<SourceDoc> = vec![doc(
            "a.req.md",
            "## `req-x-8cda` A requirement\n\n### Acceptance\n\n- `req-x-8cda.1` One.\n- `req-x-8cda.2` Two.\n- Four.\n",
        )];
        let registry: Registry = recording(&documents, &["req-x-8cda.3"]);
        let planned: MintPlan =
            plan_mint(&SourceSet::new(documents), &registry, instant()).expect("a plan");
        let minted: Vec<String> = planned.minted_ids().iter().map(ToString::to_string).collect();
        assert_eq!(minted, vec!["req-x-8cda.4".to_owned()]);
    }

    /// A requirement id only the registry remembers is never issued again.
    #[test]
    fn a_requirement_id_only_the_registry_remembers_is_never_reissued() {
        // one: the id the same seed issues against an empty registry, retired.
        let first: String = plan(vec![doc("a.req.md", "## A requirement\n")])
            .minted_ids()
            .first()
            .map(ToString::to_string)
            .unwrap_or_default();
        let documents: Vec<SourceDoc> = vec![doc("a.req.md", "## A requirement\n")];
        let registry: Registry = recording(&documents, &[&first]);
        let second: String = plan_mint(&SourceSet::new(documents), &registry, instant())
            .expect("a plan")
            .minted_ids()
            .first()
            .map(ToString::to_string)
            .unwrap_or_default();
        assert_ne!(second, first);
        assert_ne!(second, "");
    }

    /// Every issued id comes with exactly one record, naming its document and instant.
    #[test]
    fn every_issued_id_has_a_record() {
        // zero: nothing issued, nothing recorded.
        assert_eq!(plan(vec![doc("a.req.md", "## `req-x-8cda` A\n")]).records().len(), 0);
        // many: a requirement and two criteria.
        let planned: MintPlan = plan(vec![doc(
            "a.req.md",
            "## A requirement\n\n### Acceptance\n\n- One.\n- Two.\n",
        )]);
        let recorded: Vec<hashid::Id> = planned
            .records()
            .iter()
            .map(|record: &Record| record.id().clone())
            .collect();
        assert_eq!(recorded, planned.minted_ids().to_vec());
        assert!(planned.records().iter().all(|record: &Record| record
            .text()
            .contains("document: a.req.md\nminted: 2026-07-10T12:34:56.789012345Z")));
    }

    /// A declared id with no record refuses the whole mint.
    #[test]
    fn a_declared_id_with_no_record_refuses_the_mint() {
        // one: the registry is empty, the document declares one id.
        let refused: Result<MintPlan, ReqError> = plan_mint(
            &SourceSet::new(vec![doc("a.req.md", "## `req-x-8cda` A\n\n## B\n")]),
            &Registry::default(),
            instant(),
        );
        assert!(matches!(refused, Err(ReqError::Unrecorded { .. })));
    }
}
