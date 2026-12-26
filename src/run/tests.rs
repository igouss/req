#![allow(
    clippy::expect_used,
    reason = "test code — a terse panic on a broken invariant beats Result plumbing"
)]

use super::{execute, Failure};
use crate::cli::{Format, Invocation, Mode};
use crate::report::Outcome;
use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};

/// The instant every run in this module happens at.
fn instant() -> DateTime<Utc> {
    "2026-07-10T12:34:56.789012345Z"
        .parse::<DateTime<Utc>>()
        .expect("a fixed instant")
}

/// A scratch directory of this test's own, holding `files`.
fn scratch(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("run")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("the root");
    for (path, text) in files {
        let target: PathBuf = root.join(path);
        std::fs::create_dir_all(target.parent().expect("a parent")).expect("a directory");
        std::fs::write(&target, text).expect("a file");
    }
    std::fs::create_dir_all(root.join(crate::fsio::REGISTRY)).expect("the registry");
    root
}

/// The same, with no registry at all.
fn uninitialised(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root: PathBuf = scratch(name, files);
    std::fs::remove_dir_all(root.join(".req")).expect("no registry");
    root
}

/// The names of every record in the registry under `root`.
fn recorded(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root.join(crate::fsio::REGISTRY))
        .expect("a registry")
        .map(|entry: std::io::Result<std::fs::DirEntry>| {
            entry.expect("an entry").file_name().to_string_lossy().into_owned()
        })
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

/// A document holding `body` under the `req-x` namespace.
fn document(body: &str) -> String {
    format!("---\nprefix: req-x\n---\n\n{body}")
}

/// R49 — a missing committed projection is a tool error. A first run that quietly wrote
/// one would make `check` unable to fail on the day it matters most.
#[test]
fn a_missing_committed_projection_is_a_failure_and_writes_nothing() {
    // zero: the file is not there at all.
    let root: PathBuf = scratch(
        "missing-projection",
        &[("a.req.md", &document("## `req-x-8cda` A requirement\n"))],
    );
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
    // one: a projection that agrees.
    let agreeing: PathBuf = scratch(
        "check-clean",
        &[
            ("a.req.md", &document("## `req-x-8cda` A requirement\n")),
            (
                "requirements.toon",
                "format: 3\nrequirements[1]{id,kind,verification,claim,digest}:\n  req-x-8cda,requirement,test,none,b277e79ed07d8137\ncriteria[0]{id,requirement,digest}:\ncriteria_exempt[0]{id,requirement,digest,reason}:\n",
            ),
        ],
    );
    execute(&agreeing, &invocation(Mode::Init, None, Format::Text), instant())
        .expect("an init");
    let clean: Outcome = execute(
        &agreeing,
        &invocation(Mode::Check, Some("requirements.toon"), Format::Text),
        instant(),
    )
    .expect("a verdict");
    assert_eq!(clean.code, 0);
    assert_eq!(clean.stderr, "");
    // The verdict line has to say which of the two answers this was. A line that read
    // "findings" on a clean run would be a false red, and its mirror image a false green.
    assert!(clean.stdout.contains("check clean"), "{}", clean.stdout);

    // many: a projection naming a different id drifts, and both ids reach stderr.
    let drifting: PathBuf = scratch(
        "check-drift",
        &[
            ("a.req.md", &document("## `req-x-8cda` A requirement\n")),
            (
                "requirements.toon",
                "format: 3\nrequirements[1]{id,kind,verification,claim,digest}:\n  req-x-9zzz,requirement,test,none,b277e79ed07d8137\ncriteria[0]{id,requirement,digest}:\ncriteria_exempt[0]{id,requirement,digest,reason}:\n",
            ),
        ],
    );
    execute(&drifting, &invocation(Mode::Init, None, Format::Text), instant())
        .expect("an init");
    let drift: Outcome = execute(
        &drifting,
        &invocation(Mode::Check, Some("requirements.toon"), Format::Text),
        instant(),
    )
    .expect("a verdict");
    assert_eq!(drift.code, 1);
    assert!(drift.stdout.contains("check findings"), "{}", drift.stdout);
    assert!(drift.stderr.contains("req-x-9zzz"), "{}", drift.stderr);
    assert!(drift.stderr.contains("req-x-8cda"), "{}", drift.stderr);
}

/// R34, R42 — a refusing document set leaves every document exactly as it was.
#[test]
fn a_refusing_mint_writes_no_document_at_all() {
    // many: one document that would mint cleanly, beside one that cannot.
    let first: String = document("## A requirement\n");
    let second: String = document(
        "## `req-x-q11c` Another\n\n### Acceptance\n\n1. `req-x-q11c.1` One.\n",
    );
    let root: PathBuf = scratch(
        "mint-refuses",
        &[("a.req.md", &first), ("b.req.md", &second)],
    );
    let refused: Result<Outcome, Failure> =
        execute(&root, &invocation(Mode::Mint, None, Format::Text), instant());
    assert!(matches!(refused, Err(Failure::Domain(_))));
    assert_eq!(std::fs::read_to_string(root.join("a.req.md")).ok(), Some(first));
    assert_eq!(std::fs::read_to_string(root.join("b.req.md")).ok(), Some(second));
}

/// R6 — the run reads the default set below the invocation directory, and writes the
/// projection where `--out` says relative to it.
#[test]
fn a_generate_writes_its_projection_under_the_invocation_directory() {
    // many: a nested document is read, a non-`.req.md` file is not.
    let root: PathBuf = scratch(
        "generate",
        &[
            ("a.req.md", &document("## `req-x-8cda` A requirement\n")),
            ("sub/b.req.md", &document("## `req-x-q11c` Another\n")),
            ("notes.md", &document("## `req-x-zzz9` Invisible\n")),
        ],
    );
    let outcome: Outcome = execute(
        &root,
        &invocation(Mode::Generate, Some("requirements.toon"), Format::Text),
        instant(),
    )
    .expect("a verdict");
    assert_eq!(outcome.code, 0);
    let written: String =
        std::fs::read_to_string(root.join("requirements.toon")).expect("a projection");
    assert!(written.contains("req-x-8cda,requirement,test,none"), "{written}");
    assert!(written.contains("req-x-q11c,requirement,test,none"), "{written}");
    assert!(!written.contains("req-x-zzz9"), "{written}");
}

/// R30 — the machine-readable verdict carries the mode and the exit code, whichever mode
/// produced it.
#[test]
fn the_json_verdict_names_its_mode_and_exit_code() {
    // one: a mint that issued one id.
    let root: PathBuf = scratch("json", &[("a.req.md", &document("## A requirement\n"))]);
    let outcome: Outcome =
        execute(&root, &invocation(Mode::Mint, None, Format::Json), instant())
            .expect("a verdict");
    assert!(outcome.stdout.contains("\"mode\":\"mint\""), "{}", outcome.stdout);
    assert!(outcome.stdout.contains("\"exit\":0"), "{}", outcome.stdout);
}

/// Without a registry, mint and check refuse and write nothing.
#[test]
fn mint_and_check_refuse_without_a_registry() {
    // one: an unminted document, no registry.
    let text: String = document("## A requirement\n");
    let root: PathBuf = uninitialised("no-registry", &[("a.req.md", &text)]);
    let minted: Result<Outcome, Failure> =
        execute(&root, &invocation(Mode::Mint, None, Format::Text), instant());
    assert!(matches!(minted, Err(Failure::NoRegistry)));
    assert_eq!(std::fs::read_to_string(root.join("a.req.md")).ok(), Some(text));
    assert!(!root.join(".req").exists());
    // many: check refuses the same way.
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
    // zero: no documents still creates an empty registry.
    let empty: PathBuf = uninitialised("init-empty", &[]);
    execute(&empty, &invocation(Mode::Init, None, Format::Text), instant()).expect("an init");
    assert_eq!(recorded(&empty).len(), 0);
    // many: two declared ids are recorded, and the second run records none.
    let root: PathBuf = uninitialised(
        "init",
        &[(
            "a.req.md",
            &document("## `req-x-8cda` A\n\n### Acceptance\n\n- `req-x-8cda.1` One.\n"),
        )],
    );
    let first: Outcome =
        execute(&root, &invocation(Mode::Init, None, Format::Text), instant())
            .expect("an init");
    assert!(first.stdout.contains("created, 2 ids recorded"), "{}", first.stdout);
    assert_eq!(recorded(&root), vec!["req-x-8cda", "req-x-8cda.1"]);
    let before: String =
        std::fs::read_to_string(root.join(".req/ids/req-x-8cda")).expect("a record");
    // one: the second run.
    let second: Outcome =
        execute(&root, &invocation(Mode::Init, None, Format::Text), instant())
            .expect("an init");
    assert!(second.stdout.contains("already there, 0 ids recorded"), "{}", second.stdout);
    assert_eq!(
        std::fs::read_to_string(root.join(".req/ids/req-x-8cda")).ok(),
        Some(before)
    );
}

/// Mint writes one record per id it issued, beside the documents.
#[test]
fn mint_records_every_id_it_issues() {
    // many: a requirement and one criterion.
    let root: PathBuf = scratch(
        "mint-records",
        &[("a.req.md", &document("## A\n\n### Acceptance\n\n- One.\n"))],
    );
    let outcome: Outcome =
        execute(&root, &invocation(Mode::Mint, None, Format::Json), instant())
            .expect("a mint");
    let names: Vec<String> = recorded(&root);
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(
        names
            .iter()
            .all(|name: &String| outcome.stdout.contains(name.as_str())),
        "{}",
        outcome.stdout
    );
}
