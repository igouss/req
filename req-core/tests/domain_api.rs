//! The domain's driving port, exercised as what it is: pure functions over values.
//!
//! Everything here is a law the CLI cannot show. A scenario runs `req` against real files
//! and sees whatever ids the clock produced; these tests hold the instant still and can
//! therefore ask the sharp questions — did the registry really see the unmatched document,
//! is an id really a `hashid::Id`, is drift really a byte comparison.
//!
//! Ledger: R5 R18 R20 R24 R26 R27 R31 R32 R40

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code — a terse panic on a broken invariant beats Result plumbing"
)]

use chrono::{DateTime, Utc};
use hashid::{Id, IdError};
use req_core::{
    check, generate, plan_init, plan_mint, CheckVerdict, MintPlan, MintSeed, Record, RecordFile,
    Registry, ReqError, SourceDoc, SourceSet,
};

/// The instant every mint in this file runs at. The shell supplies the clock; the domain
/// takes the instant as a value, which is the whole reason these tests can exist.
const INSTANT: &str = "2026-07-10T12:34:56.789012345Z";

/// One unaddressed requirement.
const UNMINTED: &str = "---\nprefix: req-x\n---\n\n## The system shall accept a submitted order\n";

/// The projection of nothing at all.
const EMPTY_PROJECTION: &str = "format: 3\nrequirements[0]{id,kind,verification,claim,digest}:\ncriteria[0]{id,requirement,digest}:\ncriteria_exempt[0]{id,requirement,digest,reason}:\n";

/// The registry `req init` would leave for `sources`.
fn registry_of(sources: &SourceSet) -> Registry {
    let files: Vec<RecordFile> = plan_init(sources, &Registry::default())
        .expect("an init plan")
        .iter()
        .map(|record: &Record| RecordFile::new(record.file_name(), record.text()))
        .collect();
    Registry::read(&files).expect("a registry")
}

/// The fixed instant, parsed.
fn instant() -> DateTime<Utc> {
    INSTANT.parse::<DateTime<Utc>>().expect("a fixed instant")
}

/// R20, R40 — uniqueness is decided against the full default document set.
///
/// The same seed against the same matched document must not produce the same id twice once
/// the first result is live in an *unmatched* document. An implementation that builds its
/// registry from the matched files only is deterministic, so it hands back the same id — and
/// this test is the only place that difference is visible.
#[test]
fn a_narrowed_mint_never_reissues_an_id_that_is_live_elsewhere() {
    // one: a single matched document mints its first id.
    let alone: SourceSet = SourceSet::new(vec![SourceDoc::matched("a.req.md", UNMINTED)]);
    let first: MintPlan = plan_mint(&alone, &registry_of(&alone), MintSeed::at(instant())).expect("a plan");
    let issued: Id = first.minted_ids().first().expect("one minted id").clone();

    // many: a second unmatched neighbour holding that id forces escalation to a distinct id.
    let elsewhere: String =
        format!("---\nprefix: req-x\n---\n\n## `{issued}` — The system shall retain an order\n");
    let with_neighbour: SourceSet = SourceSet::new(vec![
        SourceDoc::matched("a.req.md", UNMINTED),
        SourceDoc::unmatched("b.req.md", elsewhere),
    ]);
    let second: MintPlan = plan_mint(&with_neighbour, &registry_of(&with_neighbour), MintSeed::at(instant())).expect("a plan");
    let reissued: Id = second.minted_ids().first().expect("one minted id").clone();

    assert_ne!(
        reissued, issued,
        "an id live in an unmatched document was issued again"
    );
}

/// R18 — ids are `hashid` values, not strings this crate assembles. The type is the proof.
#[test]
fn a_minted_id_is_a_hashid_value() {
    let sources: SourceSet = SourceSet::new(vec![SourceDoc::matched("a.req.md", UNMINTED)]);
    let plan: MintPlan = plan_mint(&sources, &registry_of(&sources), MintSeed::at(instant())).expect("a plan");
    let ids: &[Id] = plan.minted_ids();
    let round_tripped: Id = Id::parse(&ids[0].to_string()).expect("a well-formed id");
    assert_eq!(&round_tripped, &ids[0]);
    assert_eq!(round_tripped.prefix().as_str(), "req-x");
}

/// R24, R26, R27 — zero documents is still a conforming projection: three empty tables under
/// the format line. A tool that refused here would make "no requirements yet" unrepresentable.
#[test]
fn generating_from_zero_documents_emits_three_empty_tables() {
    // zero: empty source set produces the three empty tables under format: 2.
    let sources: SourceSet = SourceSet::new(Vec::new());
    let bytes: Vec<u8> = generate(&sources).expect("a projection");
    assert_eq!(String::from_utf8(bytes).expect("utf-8"), EMPTY_PROJECTION);
}

/// R5 — drift is byte inequality, decided in the domain. Nothing is parsed back.
#[test]
fn check_agrees_when_the_committed_bytes_are_the_generated_bytes() {
    let sources: SourceSet = SourceSet::new(Vec::new());
    let verdict: CheckVerdict =
        check(&sources, &Registry::default(), EMPTY_PROJECTION.as_bytes()).expect("a verdict");
    assert!(!verdict.has_drift());
}

/// R5 — and one byte is enough to disagree.
#[test]
fn check_reports_drift_when_one_byte_differs() {
    let sources: SourceSet = SourceSet::new(Vec::new());
    let committed: String = EMPTY_PROJECTION.replace("format: 3", "format: 4");
    let verdict: CheckVerdict = check(&sources, &Registry::default(), committed.as_bytes()).expect("a verdict");
    assert!(verdict.has_drift());
}

/// R31 — `hashid` running out of id space is part of the exit-2 taxonomy, not a panic and
/// not a retry. The conversion is the seam that guarantees it.
#[test]
fn the_taxonomy_absorbs_an_exhausted_id_space() {
    let exhausted: IdError = IdError::Exhausted {
        prefix: "req-x".to_owned(),
        attempts: 4096,
    };
    let refusal: ReqError = ReqError::from(exhausted);
    assert!(format!("{refusal}").contains("req-x"));
}

/// Closed-set `kind:` and `claim:` attributes project into TOON `format: 3`, and values outside
/// either closed set are refused.
#[test]
fn kind_and_claim_attributes_project_to_format_3_and_reject_unknown_values() {
    let valid = SourceSet::new(vec![SourceDoc::matched(
        "a.req.md",
        "---\nprefix: req-x\n---\n\n\
         ## `req-x-8cda` Default requirement\n\n\
         ## `req-x-q11c` Invariant with proof claim\n\
         kind: invariant\n\
         claim: proof\n\n\
         ### Acceptance\n\n\
         - `req-x-q11c.1` Holds across all states.\n",
    )]);
    let toon = String::from_utf8(generate(&valid).expect("projection")).expect("utf-8");
    assert!(toon.starts_with("format: 3\nrequirements[2]{id,kind,verification,claim,digest}:\n"));
    assert!(toon.contains("  req-x-8cda,requirement,test,none,"));
    assert!(toon.contains("  req-x-q11c,invariant,test,proof,"));

    let bad_kind = SourceSet::new(vec![SourceDoc::matched(
        "a.req.md",
        "---\nprefix: req-x\n---\n\n## `req-x-8cda` Bad kind\nkind: epic\n",
    )]);
    assert!(matches!(generate(&bad_kind), Err(ReqError::UnknownKind { .. })));

    let bad_claim = SourceSet::new(vec![SourceDoc::matched(
        "a.req.md",
        "---\nprefix: req-x\n---\n\n## `req-x-8cda` Bad claim\nclaim: vibes\n",
    )]);
    assert!(matches!(generate(&bad_claim), Err(ReqError::UnknownClaim { .. })));

    assert_eq!(req_core::ClaimClass::None.rank(), None);
    assert!(req_core::ClaimClass::Benchmark.rank() < req_core::ClaimClass::Slo.rank());
    assert!(req_core::ClaimClass::Slo.rank() < req_core::ClaimClass::Statistical.rank());
    assert!(req_core::ClaimClass::Statistical.rank() < req_core::ClaimClass::BoundedModel.rank());
    assert!(req_core::ClaimClass::BoundedModel.rank() < req_core::ClaimClass::Proof.rank());
    assert!(req_core::ClaimClass::Proof.rank() < req_core::ClaimClass::Invariant.rank());
    assert_eq!(req_core::RequirementKind::Decision.word(), "decision");
}
