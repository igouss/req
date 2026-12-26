//! End-to-end shell integration tests against the `req` library entrypoint and fixed fixtures.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code — concise assertions beat Result plumbing"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use hashid::Id;
use req::dispatch_in;
use req::report::Outcome;
use tempfile::TempDir;

fn instant() -> DateTime<Utc> {
    "2026-07-10T12:34:56.789012345Z"
        .parse::<DateTime<Utc>>()
        .expect("fixed instant")
}

fn run_req(root: &Path, args: &[&str]) -> Outcome {
    let owned: Vec<String> = args.iter().map(|arg: &&str| (*arg).to_owned()).collect();
    dispatch_in(root, &owned, instant())
}

fn repo_fixture(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn case_fixture(name: &str) -> PathBuf {
    repo_fixture("tests/fixtures").join(name)
}

fn read_text(path: &Path) -> String {
    fs::read_to_string(path).expect("read file")
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("create dir");
    for entry in fs::read_dir(src).expect("read dir") {
        let entry: fs::DirEntry = entry.expect("dir entry");
        let src_path: PathBuf = entry.path();
        let dst_path: PathBuf = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path);
        } else {
            fs::copy(&src_path, &dst_path).expect("copy fixture file");
        }
    }
}

fn copy_fixture(name: &str) -> TempDir {
    let dir: TempDir = TempDir::new().expect("tempdir");
    copy_dir_recursive(&case_fixture(name), dir.path());
    dir
}

fn leading_ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|l: &&str| l.starts_with("## ") || l.starts_with("- "))
        .filter_map(|l: &str| {
            l.trim_start_matches(['#', '-', ' '])
                .strip_prefix('`')?
                .split('`')
                .next()
        })
        .filter_map(|span: &str| Id::parse(span).ok().map(|id: Id| id.to_string()))
        .collect()
}

#[test]
fn generate_matches_normative_fixture_and_is_repeatable() {
    let root: PathBuf = repo_fixture("fixtures");
    let expected: String = read_text(&root.join("requirements.toon"));
    let out_dir: TempDir = TempDir::new().expect("tempdir");
    let out_path: PathBuf = out_dir.path().join("requirements.toon");
    let out_arg: String = out_path.to_string_lossy().into_owned();

    for _ in 0..2 {
        let run: Outcome = run_req(&root, &["generate", "--out", &out_arg]);
        assert_eq!(run.code, 0, "stderr: {}", run.stderr);
        assert_eq!(run.stderr, "");
        assert_eq!(read_text(&out_path), expected);
    }
}

#[test]
fn generate_handles_empty_ordering_quoting_and_statement_digests() {
    let out_dir: TempDir = TempDir::new().expect("tempdir");

    let empty_out: PathBuf = out_dir.path().join("empty.toon");
    let empty_arg: String = empty_out.to_string_lossy().into_owned();
    let empty_run: Outcome = run_req(&case_fixture("empty_notes"), &["generate", "--out", &empty_arg]);
    assert_eq!(empty_run.code, 0, "stderr: {}", empty_run.stderr);
    assert_eq!(
        read_text(&empty_out),
        read_text(&case_fixture("expected/empty.toon"))
    );

    let ordering_root: PathBuf = case_fixture("ordering_and_digests");
    let a_out: PathBuf = out_dir.path().join("a.toon");
    let b_out: PathBuf = out_dir.path().join("b.toon");
    let a_arg: String = a_out.to_string_lossy().into_owned();
    let b_arg: String = b_out.to_string_lossy().into_owned();

    assert_eq!(run_req(&ordering_root, &["generate", "one.req.md", "--out", &a_arg]).code, 0);
    assert_eq!(run_req(&ordering_root, &["generate", "two.req.md", "--out", &b_arg]).code, 0);

    let toon: String = read_text(&a_out);
    assert_eq!(toon, read_text(&b_out));
    assert!(toon.find("req-x-8cda.2,").expect(".2") < toon.find("req-x-8cda.10,").expect(".10"));
    assert!(
        toon.contains("\"checked by \"\"quarterly\"\" audit, not tests\""),
        "{toon}"
    );
}

#[test]
fn init_creates_registry_idempotently_without_editing_documents() {
    let dir: TempDir = copy_fixture("init_uninitialized");
    let before: String = read_text(&dir.path().join("a.req.md"));

    let init1: Outcome = run_req(dir.path(), &["init"]);
    assert_eq!(init1.code, 0, "stderr: {}", init1.stderr);
    assert!(init1.stdout.contains("created, 2 ids recorded"), "{}", init1.stdout);
    assert_eq!(read_text(&dir.path().join("a.req.md")), before);

    let init2: Outcome = run_req(dir.path(), &["init"]);
    assert_eq!(init2.code, 0);
    assert!(
        init2.stdout.contains("already there, 0 ids recorded"),
        "{}",
        init2.stdout
    );
    assert_eq!(read_text(&dir.path().join("a.req.md")), before);
}

#[test]
fn mint_records_ids_is_idempotent_and_never_reuses_retired_numbers() {
    let dir: TempDir = copy_fixture("mint_with_retired");

    let mint1: Outcome = run_req(dir.path(), &["mint"]);
    assert_eq!(mint1.code, 0, "stderr: {}", mint1.stderr);
    assert_eq!(mint1.stderr, "");
    assert!(mint1.stdout.contains("a.req.md"), "{}", mint1.stdout);

    let after: String = read_text(&dir.path().join("a.req.md"));
    assert!(after.contains("## `req-x-8cda` — Accept submitted order"));
    assert!(
        after.contains("`req-x-8cda.3` Reject order with no items."),
        "{after}"
    );
    assert!(!after.contains("`req-x-8cda.2`"));

    let ids: BTreeSet<String> = leading_ids(&after);
    assert_eq!(ids.len(), 5, "{ids:?}");
    for id in &ids {
        assert!(
            dir.path().join(".req/ids").join(id).exists(),
            "missing record {id}"
        );
    }

    let mint2: Outcome = run_req(dir.path(), &["mint"]);
    assert_eq!(mint2.code, 0);
    assert_eq!(read_text(&dir.path().join("a.req.md")), after);
    assert!(!mint2.stdout.contains("req-x-8cda"), "{}", mint2.stdout);
}

#[test]
fn mint_requires_registry_and_is_atomic_on_error() {
    let no_reg_root: PathBuf = case_fixture("no_registry");
    let before_no_reg: String = read_text(&no_reg_root.join("a.req.md"));

    let no_reg: Outcome = run_req(&no_reg_root, &["mint"]);
    assert_eq!(no_reg.code, 2);
    assert_eq!(no_reg.stdout, "");
    assert!(no_reg.stderr.contains("req init"), "{}", no_reg.stderr);
    assert_eq!(read_text(&no_reg_root.join("a.req.md")), before_no_reg);
    assert!(!no_reg_root.join(".req").exists());

    let atomic_root: PathBuf = case_fixture("mint_atomic_error");
    let before_a: String = read_text(&atomic_root.join("a.req.md"));
    let before_b: String = read_text(&atomic_root.join("b.req.md"));

    let atomic: Outcome = run_req(&atomic_root, &["mint"]);
    assert_eq!(atomic.code, 2);
    assert_eq!(atomic.stdout, "");
    assert!(atomic.stderr.contains("b.req.md"), "{}", atomic.stderr);
    assert_eq!(read_text(&atomic_root.join("a.req.md")), before_a);
    assert_eq!(read_text(&atomic_root.join("b.req.md")), before_b);
}

#[test]
fn check_reports_clean_drift_missing_and_registry_errors() {
    let missing_root: PathBuf = case_fixture("check_missing");
    let missing: Outcome = run_req(&missing_root, &["check", "--out", "requirements.toon"]);
    assert_eq!(missing.code, 2);
    assert!(missing.stderr.contains("requirements.toon"), "{}", missing.stderr);
    assert!(!missing_root.join("requirements.toon").exists());

    let clean_root: PathBuf = case_fixture("check_clean");
    let clean: Outcome = run_req(&clean_root, &["check", "--out", "requirements.toon"]);
    assert_eq!(clean.code, 0, "stderr: {}", clean.stderr);
    assert_eq!(clean.stderr, "");
    assert_ne!(clean.stdout, "");

    let drift_root: PathBuf = case_fixture("check_drift");
    let committed: String = read_text(&drift_root.join("requirements.toon"));
    let drift: Outcome = run_req(
        &drift_root,
        &["check", "--out", "requirements.toon", "--format", "json"],
    );
    assert_eq!(drift.code, 1);
    assert!(drift.stdout.contains("\"mode\":\"check\""), "{}", drift.stdout);
    assert!(drift.stdout.contains("\"exit\":1"), "{}", drift.stdout);
    assert!(drift.stderr.contains("req-x-8cda.1"), "{}", drift.stderr);
    assert_eq!(read_text(&drift_root.join("requirements.toon")), committed);

    let conflict_root: PathBuf = case_fixture("check_conflict");
    let conflict: Outcome = run_req(&conflict_root, &["check", "--out", "requirements.toon"]);
    assert_eq!(conflict.code, 2);
    assert_eq!(conflict.stdout, "");
    assert!(conflict.stderr.contains("conflict"), "{}", conflict.stderr);
}

#[test]
fn refuses_invalid_documents_and_flags_with_exit_2() {
    let cases: [(&str, &str); 8] = [
        ("dot_prefix", "req.x"),
        ("wrong_parent", "req-x-9zzz"),
        ("ordered_list", "renumber"),
        ("exempt_no_reason", "verification-reason"),
        ("reason_not_exempt", "verification-reason"),
        ("unknown_attr", "kind"),
        ("unknown_verif", "manual"),
        ("duplicate_id", "req-x-8cda"),
    ];
    let out_dir: TempDir = TempDir::new().expect("tempdir");
    for (label, needle) in cases {
        let root: PathBuf = case_fixture("invalid").join(label);
        let out_path: PathBuf = out_dir.path().join(format!("{label}.toon"));
        let out_arg: String = out_path.to_string_lossy().into_owned();
        let run: Outcome = run_req(&root, &["generate", "--out", &out_arg]);
        assert_eq!(run.code, 2, "{label}: expected exit 2, stderr={}", run.stderr);
        assert_eq!(run.stdout, "", "{label}: stdout should be empty");
        assert!(
            run.stderr.contains(needle),
            "{label}: stderr missing {needle:?}:\n{}",
            run.stderr
        );
        assert!(!out_path.exists(), "{label}: should not write output");
    }

    let bad_flag: Outcome = run_req(
        &case_fixture("empty_notes"),
        &["generate", "--root", ".", "--out", "requirements.toon"],
    );
    assert_eq!(bad_flag.code, 2);
    assert_eq!(bad_flag.stdout, "");
    assert!(bad_flag.stderr.contains("--root"), "{}", bad_flag.stderr);
}
