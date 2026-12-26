#![allow(
    clippy::expect_used,
    reason = "test code — a terse panic on a broken invariant beats Result plumbing"
)]

use super::{execute, Failure};
use crate::cli::{Format, Invocation, Mode};
use crate::report::Outcome;
use chrono::{DateTime, Utc};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// The instant every run in this module happens at.
fn instant() -> DateTime<Utc> {
    "2026-07-10T12:34:56.789012345Z"
        .parse::<DateTime<Utc>>()
        .expect("a fixed instant")
}

/// Fixed fixture directory under `tests/fixtures/`.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Copy a fixed fixture directory into a fresh temporary workspace for mutating commands.
fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("a directory");
    for entry in fs::read_dir(src).expect("a listing") {
        let entry: fs::DirEntry = entry.expect("an entry");
        let from: PathBuf = entry.path();
        let to: PathBuf = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to);
        } else {
            fs::copy(&from, &to).expect("a copy");
        }
    }
}

/// A fresh mutable copy of the fixed fixture `name`.
fn copy_fixture(name: &str) -> TempDir {
    let dir: TempDir = TempDir::new().expect("a tempdir");
    copy_dir(&fixture(name), dir.path());
    dir
}

/// The names of every record in the registry under `root`.
fn recorded(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root.join(crate::fsio::REGISTRY))
        .expect("a registry")
        .map(|entry: std::io::Result<fs::DirEntry>| {
            entry.expect("an entry").file_name().to_string_lossy().into_owned()
        })
        .filter(|name: &String| !name.starts_with('.'))
        .collect();
    names.sort();
    names
}

/// An invocation of `mode`, with `out` where the mode needs one.
fn invocation(mode: Mode, out: Option<&str>, format: Format) -> Invocation {
    Invocation {
        mode,
        glob: None,
        out: out.map(PathBuf::from),
        format,
    }
}

/// R49 — a missing committed projection is a tool error. A first run that quietly wrote
/// one would make `check` unable to fail on the day it matters most.
#[test]
fn a_missing_committed_projection_is_a_failure_and_writes_nothing() {
    let root: PathBuf = fixture("check_missing");
    let failed: Result<Outcome, Failure> = execute(
        &root,
        &invocation(Mode::Check, Some("requirements.toon"), Format::Text),
        instant(),
    );
    assert!(matches!(failed, Err(Failure::MissingProjection(_))));
    assert!(!root.join("requirements.toon").exists());
}

/// R5 — a committed projection that agrees is clean, and one that does not is a finding
/// with the difference on stderr.
#[test]
fn check_reports_agreement_and_drift_without_writing() {
    let clean: Outcome = execute(
        &fixture("check_clean"),
        &invocation(Mode::Check, Some("requirements.toon"), Format::Text),
        instant(),
    )
    .expect("a verdict");
    assert_eq!(clean.code, 0);
    assert_eq!(clean.stderr, "");
    assert!(clean.stdout.contains("check clean"), "{}", clean.stdout);

    let drift: Outcome = execute(
        &fixture("check_drift"),
        &invocation(Mode::Check, Some("requirements.toon"), Format::Text),
        instant(),
    )
    .expect("a verdict");
    assert_eq!(drift.code, 1);
    assert!(drift.stdout.contains("check findings"), "{}", drift.stdout);
    assert!(drift.stderr.contains("req-x-8cda.1"), "{}", drift.stderr);
}

/// R34, R42 — a refusing document set leaves every document exactly as it was.
#[test]
fn a_refusing_mint_writes_no_document_at_all() {
    let root: PathBuf = fixture("mint_atomic_error");
    let first: String = fs::read_to_string(root.join("a.req.md")).expect("first doc");
    let second: String = fs::read_to_string(root.join("b.req.md")).expect("second doc");
    let refused: Result<Outcome, Failure> =
        execute(&root, &invocation(Mode::Mint, None, Format::Text), instant());
    assert!(matches!(refused, Err(Failure::Domain(_))));
    assert_eq!(fs::read_to_string(root.join("a.req.md")).ok(), Some(first));
    assert_eq!(fs::read_to_string(root.join("b.req.md")).ok(), Some(second));
}

/// R6 — the run reads the default set below the invocation directory, and writes the
/// projection where `--out` says relative to it.
#[test]
fn a_generate_writes_its_projection_under_the_invocation_directory() {
    let dir: TempDir = copy_fixture("generate_nested");
    let outcome: Outcome = execute(
        dir.path(),
        &invocation(Mode::Generate, Some("requirements.toon"), Format::Text),
        instant(),
    )
    .expect("a verdict");
    assert_eq!(outcome.code, 0);
    let written: String =
        fs::read_to_string(dir.path().join("requirements.toon")).expect("a projection");
    assert!(written.contains("req-x-8cda,test"), "{written}");
    assert!(written.contains("req-x-q11c,test"), "{written}");
    assert!(!written.contains("req-x-zzz9"), "{written}");
}

/// R30 — the machine-readable verdict carries the mode and the exit code, whichever mode
/// produced it.
#[test]
fn the_json_verdict_names_its_mode_and_exit_code() {
    let dir: TempDir = copy_fixture("mint_single");
    let outcome: Outcome = execute(
        dir.path(),
        &invocation(Mode::Mint, None, Format::Json),
        instant(),
    )
    .expect("a verdict");
    assert!(outcome.stdout.contains("\"mode\":\"mint\""), "{}", outcome.stdout);
    assert!(outcome.stdout.contains("\"exit\":0"), "{}", outcome.stdout);
}

/// Without a registry, mint and check refuse and write nothing.
#[test]
fn mint_and_check_refuse_without_a_registry() {
    let root: PathBuf = fixture("no_registry");
    let text: String = fs::read_to_string(root.join("a.req.md")).expect("a document");
    let minted: Result<Outcome, Failure> =
        execute(&root, &invocation(Mode::Mint, None, Format::Text), instant());
    assert!(matches!(minted, Err(Failure::NoRegistry)));
    assert_eq!(fs::read_to_string(root.join("a.req.md")).ok(), Some(text));
    assert!(!root.join(".req").exists());
    let checked: Result<Outcome, Failure> = execute(
        &root,
        &invocation(Mode::Check, Some("requirements.toon"), Format::Text),
        instant(),
    );
    assert!(matches!(checked, Err(Failure::NoRegistry)));
}

/// Init creates the registry, records every declared id, and a second init is a no-op.
#[test]
fn init_creates_the_registry_and_is_idempotent() {
    let empty: TempDir = copy_fixture("empty_notes");
    execute(
        empty.path(),
        &invocation(Mode::Init, None, Format::Text),
        instant(),
    )
    .expect("an init");
    assert_eq!(recorded(empty.path()).len(), 0);

    let dir: TempDir = copy_fixture("init_uninitialized");
    let first: Outcome = execute(
        dir.path(),
        &invocation(Mode::Init, None, Format::Text),
        instant(),
    )
    .expect("an init");
    assert!(first.stdout.contains("created, 2 ids recorded"), "{}", first.stdout);
    assert_eq!(recorded(dir.path()), vec!["req-x-8cda", "req-x-8cda.1"]);
    let before: String =
        fs::read_to_string(dir.path().join(".req/ids/req-x-8cda")).expect("a record");
    let second: Outcome = execute(
        dir.path(),
        &invocation(Mode::Init, None, Format::Text),
        instant(),
    )
    .expect("an init");
    assert!(
        second.stdout.contains("already there, 0 ids recorded"),
        "{}",
        second.stdout
    );
    assert_eq!(
        fs::read_to_string(dir.path().join(".req/ids/req-x-8cda")).ok(),
        Some(before)
    );
}

/// Mint writes one record per id it issued, beside the documents.
#[test]
fn mint_records_every_id_it_issues() {
    let dir: TempDir = copy_fixture("mint_single");
    let outcome: Outcome = execute(
        dir.path(),
        &invocation(Mode::Mint, None, Format::Json),
        instant(),
    )
    .expect("a mint");
    let names: Vec<String> = recorded(dir.path());
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(
        names
            .iter()
            .all(|name: &String| outcome.stdout.contains(name.as_str())),
        "{}",
        outcome.stdout
    );
}
