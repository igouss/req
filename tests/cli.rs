//! End-to-end CLI integration tests against the real `req` binary.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code — concise assertions beat Result plumbing"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use hashid::Id;
use tempfile::TempDir;

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn req(cwd: &Path, args: &[&str]) -> Run {
    let out: Output = Command::new(env!("CARGO_BIN_EXE_req"))
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("req binary runs");
    Run {
        code: out.status.code().expect("exit code"),
        stdout: String::from_utf8(out.stdout).expect("utf-8 stdout"),
        stderr: String::from_utf8(out.stderr).expect("utf-8 stderr"),
    }
}

fn write_file(root: &Path, rel: &str, content: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(path, content).expect("write file");
}

fn read_text(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).expect("read file")
}

fn leading_ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|l| l.starts_with("## ") || l.starts_with("- "))
        .filter_map(|l| l.trim_start_matches(['#', '-', ' ']).strip_prefix('`')?.split('`').next())
        .filter_map(|span| Id::parse(span).ok().map(|id| id.to_string()))
        .collect()
}

fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(name);
    fs::read_to_string(path).expect("read fixture")
}

#[test]
fn generate_matches_normative_fixture_and_is_repeatable() {
    let dir = TempDir::new().expect("tempdir");
    write_file(dir.path(), "order-intake.req.md", &fixture("order-intake.req.md"));
    let expected = fixture("requirements.toon");

    for _ in 0..2 {
        let run = req(dir.path(), &["generate", "--out", "requirements.toon"]);
        assert_eq!(run.code, 0, "stderr: {}", run.stderr);
        assert_eq!(run.stderr, "");
        assert_eq!(read_text(dir.path(), "requirements.toon"), expected);
    }
}

#[test]
fn generate_handles_empty_ordering_quoting_and_statement_digests() {
    let dir = TempDir::new().expect("tempdir");
    write_file(dir.path(), "notes.md", "Not a requirements document.\n");
    assert_eq!(req(dir.path(), &["generate", "--out", "empty.toon"]).code, 0);
    assert_eq!(
        read_text(dir.path(), "empty.toon"),
        "format: 2\nrequirements[0]{id,verification,digest}:\ncriteria[0]{id,requirement,digest}:\ncriteria_exempt[0]{id,requirement,digest,reason}:\n"
    );

    let one = "---\nprefix: req-x\n---\n\n\
               ## `req-x-q11c` — Retain orders\nverification: exempt\nverification-reason: checked by \"quarterly\" audit, not tests\n\n\
               ### Acceptance\n\n- `req-x-q11c.1` Retained for seven years.\n\n\
               ## `req-x-8cda` — Accept orders\n\nElaboration A.\n\n\
               ### Acceptance\n\n- `req-x-8cda.10` Retrievable by id.\n- `req-x-8cda.2` Empty order rejected.\n";
    let two = "---\nprefix: req-x\n---\n\n\
               ## `req-x-8cda` — Accept *orders*\n\nCompletely different elaboration.\n\n\
               ### Acceptance\n\n- `req-x-8cda.2` Empty   order\n  rejected.\n- `req-x-8cda.10` Retrievable by `id`.\n\n\
               ## `req-x-q11c` — Retain orders\nverification: exempt\nverification-reason: checked by \"quarterly\" audit, not tests\n\n\
               ### Acceptance\n\n- `req-x-q11c.1` Retained for seven years.\n";
    write_file(dir.path(), "one.req.md", one);
    write_file(dir.path(), "two.req.md", two);
    assert_eq!(req(dir.path(), &["generate", "one.req.md", "--out", "a.toon"]).code, 0);
    assert_eq!(req(dir.path(), &["generate", "two.req.md", "--out", "b.toon"]).code, 0);

    let toon = read_text(dir.path(), "a.toon");
    assert_eq!(toon, read_text(dir.path(), "b.toon"));
    assert!(toon.find("req-x-8cda.2,").expect(".2") < toon.find("req-x-8cda.10,").expect(".10"));
    assert!(toon.contains("\"checked by \"\"quarterly\"\" audit, not tests\""), "{toon}");
}

#[test]
fn init_and_mint_record_ids_are_idempotent_and_never_reuse_retired_numbers() {
    let dir = TempDir::new().expect("tempdir");
    let doc = "---\nprefix: req-x\n---\n\n## `req-x-8cda` — Accept submitted order\n\n\
               ### Acceptance\n\n- `req-x-8cda.1` Response carries order id.\n- Reject order with no items.\n\n\
               ## Retain accepted order\n\n### Acceptance\n\n- Retrieval returns order unchanged.\n";
    write_file(dir.path(), "a.req.md", doc);

    let init1 = req(dir.path(), &["init"]);
    assert_eq!(init1.code, 0, "stderr: {}", init1.stderr);
    assert!(init1.stdout.contains("created, 2 ids recorded"), "{}", init1.stdout);
    assert_eq!(read_text(dir.path(), "a.req.md"), doc);

    let init2 = req(dir.path(), &["init"]);
    assert_eq!(init2.code, 0);
    assert!(init2.stdout.contains("already there, 0 ids recorded"), "{}", init2.stdout);

    write_file(dir.path(), ".req/ids/req-x-8cda.2", "id: req-x-8cda.2\ndocument: a.req.md\nminted: before-registry\n");

    let mint1 = req(dir.path(), &["mint"]);
    assert_eq!(mint1.code, 0, "stderr: {}", mint1.stderr);
    assert_eq!(mint1.stderr, "");
    assert!(mint1.stdout.contains("a.req.md"), "{}", mint1.stdout);

    let after = read_text(dir.path(), "a.req.md");
    assert!(after.contains("## `req-x-8cda` — Accept submitted order"));
    assert!(after.contains("`req-x-8cda.3` Reject order with no items."), "{after}");
    assert!(!after.contains("`req-x-8cda.2`"));
    let ids = leading_ids(&after);
    assert_eq!(ids.len(), 5, "{ids:?}");
    for id in &ids {
        assert!(dir.path().join(".req/ids").join(id).exists(), "missing record {id}");
    }

    let mint2 = req(dir.path(), &["mint"]);
    assert_eq!(mint2.code, 0);
    assert_eq!(read_text(dir.path(), "a.req.md"), after);
    assert!(!mint2.stdout.contains("req-x-8cda"), "{}", mint2.stdout);
}

#[test]
fn mint_requires_registry_and_is_atomic_on_error() {
    let dir = TempDir::new().expect("tempdir");
    let valid = "---\nprefix: req-x\n---\n\n## Unminted requirement\n";
    write_file(dir.path(), "a.req.md", valid);

    let no_reg = req(dir.path(), &["mint"]);
    assert_eq!(no_reg.code, 2);
    assert_eq!(no_reg.stdout, "");
    assert!(no_reg.stderr.contains("req init"), "{}", no_reg.stderr);
    assert_eq!(read_text(dir.path(), "a.req.md"), valid);
    assert!(!dir.path().join(".req").exists());

    assert_eq!(req(dir.path(), &["init"]).code, 0);
    let invalid = "---\nprefix: req-x\n---\n\n## `req-x-q11c` — Bad\n\n### Acceptance\n\n1. `req-x-q11c.1` Ordered.\n";
    write_file(dir.path(), "b.req.md", invalid);

    let atomic = req(dir.path(), &["mint"]);
    assert_eq!(atomic.code, 2);
    assert_eq!(atomic.stdout, "");
    assert!(atomic.stderr.contains("b.req.md"), "{}", atomic.stderr);
    assert_eq!(read_text(dir.path(), "a.req.md"), valid);
    assert_eq!(read_text(dir.path(), "b.req.md"), invalid);
}

#[test]
fn check_reports_clean_drift_missing_and_registry_errors() {
    let dir = TempDir::new().expect("tempdir");
    let doc = "---\nprefix: req-x\n---\n\n## `req-x-8cda` — Accept order\n\n### Acceptance\n\n- `req-x-8cda.1` Carries order id.\n";
    write_file(dir.path(), "a.req.md", doc);
    assert_eq!(req(dir.path(), &["init"]).code, 0);

    let missing = req(dir.path(), &["check", "--out", "requirements.toon"]);
    assert_eq!(missing.code, 2);
    assert!(missing.stderr.contains("requirements.toon"), "{}", missing.stderr);
    assert!(!dir.path().join("requirements.toon").exists());

    assert_eq!(req(dir.path(), &["generate", "--out", "requirements.toon"]).code, 0);
    let committed = read_text(dir.path(), "requirements.toon");

    let clean = req(dir.path(), &["check", "--out", "requirements.toon"]);
    assert_eq!(clean.code, 0, "stderr: {}", clean.stderr);
    assert_eq!(clean.stderr, "");
    assert_ne!(clean.stdout, "");

    write_file(dir.path(), "a.req.md", &doc.replace("Carries", "Omits"));
    let drift = req(dir.path(), &["check", "--out", "requirements.toon", "--format", "json"]);
    assert_eq!(drift.code, 1);
    assert!(drift.stdout.contains("\"mode\":\"check\""), "{}", drift.stdout);
    assert!(drift.stdout.contains("\"exit\":1"), "{}", drift.stdout);
    assert!(drift.stderr.contains("req-x-8cda.1"), "{}", drift.stderr);
    assert_eq!(read_text(dir.path(), "requirements.toon"), committed);

    write_file(dir.path(), "a.req.md", doc);
    write_file(dir.path(), ".req/ids/req-x-8cda.2", "<<<<<<< HEAD\nid: req-x-8cda.2\n=======\n>>>>>>> other\n");
    let conflict = req(dir.path(), &["check", "--out", "requirements.toon"]);
    assert_eq!(conflict.code, 2);
    assert_eq!(conflict.stdout, "");
    assert!(conflict.stderr.contains("conflict"), "{}", conflict.stderr);
}

#[test]
fn refuses_invalid_documents_and_flags_with_exit_2() {
    let cases = [
        ("dot-prefix", "---\nprefix: req.x\n---\n\n## `req-x-8cda` — A\n", "req.x"),
        ("wrong-parent", "---\nprefix: req-x\n---\n\n## `req-x-8cda` — A\n\n### Acceptance\n\n- `req-x-9zzz.1` Bad.\n", "req-x-9zzz"),
        ("ordered-list", "---\nprefix: req-x\n---\n\n## `req-x-8cda` — A\n\n### Acceptance\n\n1. `req-x-8cda.1` Bad.\n", "renumber"),
        ("exempt-no-reason", "---\nprefix: req-x\n---\n\n## `req-x-8cda` — A\nverification: exempt\n", "verification-reason"),
        ("reason-not-exempt", "---\nprefix: req-x\n---\n\n## `req-x-8cda` — A\nverification-reason: oops\n", "verification-reason"),
        ("unknown-attr", "---\nprefix: req-x\n---\n\n## `req-x-8cda` — A\nkind: invariant\n", "kind"),
        ("unknown-verif", "---\nprefix: req-x\n---\n\n## `req-x-8cda` — A\nverification: manual\n", "manual"),
        ("duplicate-id", "---\nprefix: req-x\n---\n\n## `req-x-8cda` — A\n\n## `req-x-8cda` — B\n", "req-x-8cda"),
    ];
    for (label, content, needle) in cases {
        let dir = TempDir::new().expect("tempdir");
        write_file(dir.path(), "a.req.md", content);
        let run = req(dir.path(), &["generate", "--out", "requirements.toon"]);
        assert_eq!(run.code, 2, "{label}: expected exit 2, stderr={}", run.stderr);
        assert_eq!(run.stdout, "", "{label}: stdout should be empty");
        assert!(run.stderr.contains(needle), "{label}: stderr missing {needle:?}:\n{}", run.stderr);
        assert!(!dir.path().join("requirements.toon").exists(), "{label}: should not write output");
    }

    let dir = TempDir::new().expect("tempdir");
    let bad_flag = req(dir.path(), &["generate", "--root", ".", "--out", "requirements.toon"]);
    assert_eq!(bad_flag.code, 2);
    assert_eq!(bad_flag.stdout, "");
    assert!(bad_flag.stderr.contains("--root"), "{}", bad_flag.stderr);
}
