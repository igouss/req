//! The laws. Where a rule holds for *every* document rather than for one, it is stated over
//! generated inputs instead of an example.
//!
//! Ledger: R2 R19 R25 R28 R45 R46
//!
//! Each property carries its own zero/one/many reasoning: the ordering law is only
//! interesting from two ids upward, the mint-nothing law starts at one, and the empty case
//! belongs to `domain_api.rs`, where zero documents is a single sharp assertion.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code — a terse panic on a broken invariant beats Result plumbing"
)]
#![allow(
    clippy::format_collect,
    reason = "the generators assemble a document out of blocks; an allocation per block is \
              the readable shape and nothing here is on a hot path"
)]

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use proptest::prelude::*;
use req_core::{
    generate, plan_init, plan_mint, MintPlan, MintSeed, Record, RecordFile, Registry, SourceDoc,
    SourceSet,
};

/// The instant every mint in this file runs at.
const INSTANT: &str = "2026-07-10T12:34:56.789012345Z";

/// The fixed instant, parsed.
fn instant() -> DateTime<Utc> {
    INSTANT.parse::<DateTime<Utc>>().expect("a fixed instant")
}

/// A fully addressed document holding one requirement per hash, each with one criterion,
/// in the order given.
fn document(hashes: &[String]) -> String {
    let blocks: String = hashes
        .iter()
        .map(|hash: &String| {
            format!(
                "\n## `req-x-{hash}` — A requirement\n\n### Acceptance\n\n- `req-x-{hash}.1` A criterion.\n"
            )
        })
        .collect();
    format!("---\nprefix: req-x\n---\n{blocks}")
}

/// A document whose single exempt requirement carries `reason`.
fn document_with_reason(reason: &str) -> String {
    format!(
        "---\nprefix: req-x\n---\n\n## `req-x-q11c` — A requirement\nverification: exempt\nverification-reason: {reason}\n\n### Acceptance\n\n- `req-x-q11c.1` A criterion.\n"
    )
}

/// The projection of one document.
fn projection_of(text: String) -> String {
    let sources: SourceSet = SourceSet::new(vec![SourceDoc::matched("a.req.md", text)]);
    String::from_utf8(generate(&sources).expect("a projection")).expect("utf-8")
}

/// The registry `req init` would leave for `sources`.
fn registry_of(sources: &SourceSet) -> Registry {
    let files: Vec<RecordFile> = plan_init(sources, &Registry::default())
        .expect("an init plan")
        .iter()
        .map(|record: &Record| RecordFile::new(record.file_name(), record.text()))
        .collect();
    Registry::read(&files).expect("a registry")
}

proptest! {
    /// R25, R45 — the row order comes from a sort over ids, so reversing the source order
    /// cannot move a byte. Two ids is already "many" for an ordering law.
    #[test]
    fn the_projection_does_not_depend_on_document_order(
        hashes in prop::collection::btree_set("[a-z0-9]{4}", 2..5)
    ) {
        let forward: Vec<String> = hashes.iter().cloned().collect();
        let backward: Vec<String> = forward.iter().rev().cloned().collect();
        prop_assert_eq!(projection_of(document(&forward)), projection_of(document(&backward)));
    }

    /// R28, R46 — `reason` is quoted because of the column it sits in, never because of what
    /// it holds, and an inner quote is doubled rather than escaped.
    #[test]
    fn a_reason_is_always_quoted_and_its_quotes_are_doubled(
        reason in "[a-zA-Z0-9,\"][a-zA-Z0-9,\" ]{0,30}[a-zA-Z0-9,\"]"
    ) {
        let projection: String = projection_of(document_with_reason(&reason));
        let expected: String = format!(",\"{}\"", reason.replace('"', "\"\""));
        prop_assert!(
            projection.contains(&expected),
            "expected {expected} in\n{projection}"
        );
    }

    /// R2, R19 — a document that is already addressed has nothing to mint, whatever it holds
    /// and however many requirements that is.
    #[test]
    fn an_addressed_document_mints_nothing(
        hashes in prop::collection::btree_set("[a-z0-9]{4}", 1..4)
    ) {
        let ids: Vec<String> = hashes.iter().cloned().collect();
        let sources: SourceSet = SourceSet::new(vec![SourceDoc::matched("a.req.md", document(&ids))]);
        let plan: MintPlan = plan_mint(&sources, &registry_of(&sources), MintSeed::at(instant())).expect("a plan");
        prop_assert!(plan.minted_ids().is_empty());
    }

    /// R25 — the projection lists every id it was given, exactly once. A sort that dropped or
    /// duplicated a row would still be "derived from the ids", and would still be wrong.
    #[test]
    fn every_id_reaches_the_projection_exactly_once(
        hashes in prop::collection::btree_set("[a-z0-9]{4}", 1..5)
    ) {
        let ids: Vec<String> = hashes.iter().cloned().collect();
        let projection: String = projection_of(document(&ids));
        let rows: BTreeSet<String> = projection
            .lines()
            .filter(|line: &&str| line.starts_with("  req-x-"))
            .map(str::to_owned)
            .collect();
        prop_assert_eq!(rows.len(), ids.len() * 2);
    }
}
