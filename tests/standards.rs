//! The house standards, pinned as tests.
//!
//! These are the ledger rows that are true of the *tree* rather than of a run: the crate
//! roots forbid unsafe, the domain crate reaches for no effect, every scenario carries the
//! citation `../binding-contract` reads, and the README says what a green run certifies in
//! the spec's own words.
//!
//! A rule nobody executes is a rule that drifts, which is the whole reason this file exists
//! instead of a paragraph in `CONTRIBUTING`.
//!
//! Ledger: R32 R33 R35 R36 R37

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code — a terse panic on a broken invariant beats Result plumbing"
)]

use std::collections::BTreeSet;
use std::path::PathBuf;

/// The package root, whatever directory the test runner was started from.
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The text at `rel`, or a panic naming it.
fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e: std::io::Error| {
        panic!("reading {rel}: {e}");
    })
}

/// Every file directly inside `rel` whose extension is `ext`, sorted.
fn files_in(rel: &str, ext: &str) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root().join(rel))
        .unwrap_or_else(|e: std::io::Error| panic!("listing {rel}: {e}"))
        .filter_map(Result::ok)
        .map(|entry: std::fs::DirEntry| entry.path())
        .filter(|path: &PathBuf| path.extension().is_some_and(|e: &std::ffi::OsStr| e == ext))
        .collect();
    found.sort();
    found
}

/// The concatenated text of every file directly inside `rel` with extension `ext`.
fn text_of(rel: &str, ext: &str) -> String {
    files_in(rel, ext)
        .iter()
        .map(|path: &PathBuf| std::fs::read_to_string(path).expect("a readable file"))
        .collect::<Vec<String>>()
        .join("\n")
}

/// `text` with its comment lines dropped, so a rule about the code is never satisfied — or
/// broken — by a sentence *about* the code. `//` covers Rust, `#` covers TOML.
fn code_only(text: &str) -> String {
    text.lines()
        .filter(|line: &&str| !line.trim_start().starts_with("//"))
        .filter(|line: &&str| !line.trim_start().starts_with('#'))
        .collect::<Vec<&str>>()
        .join("\n")
}

/// Whitespace collapsed to single spaces, so a wrapped sentence still compares equal.
fn unwrapped(text: &str) -> String {
    text.split_whitespace().collect::<Vec<&str>>().join(" ")
}

/// Every acceptance id `SPEC.md` declares, taken from the code spans it declares them in.
fn declared_acceptance_ids() -> BTreeSet<String> {
    read("SPEC.md")
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|span: &&str| span.starts_with("req.acc."))
        .map(str::to_owned)
        .collect()
}

/// Every file a citation may live in: the scenarios, the step definitions, the domain tests,
/// and the doctest sources.
fn test_corpus() -> String {
    [
        text_of("features", "feature"),
        text_of("tests", "rs"),
        text_of("req-core/tests", "rs"),
        text_of("req-core/doctests", "md"),
    ]
    .join("\n")
}

/// R33 — the spec asks for the attribute, not for a lint table entry that a later
/// `--no-default-features` build could drop.
#[test]
fn crate_roots_forbid_unsafe_code() {
    // one: the shell.
    assert!(
        read("src/main.rs").contains("#![forbid(unsafe_code)]"),
        "src/main.rs does not forbid unsafe code"
    );
    // many: the domain crate too — both roots, or the guarantee has a hole.
    assert!(
        read("req-core/src/lib.rs").contains("#![forbid(unsafe_code)]"),
        "req-core/src/lib.rs does not forbid unsafe code"
    );
}

/// R33 — dual MIT/Apache, stated in the manifest and present as files.
#[test]
fn the_licence_is_dual_and_present() {
    assert!(read("Cargo.toml").contains("license = \"MIT OR Apache-2.0\""));
    assert!(root().join("LICENSE-MIT").is_file());
    assert!(root().join("LICENSE-APACHE").is_file());
}

/// R32 — the functional core reaches for nothing. A domain that can read a file can hide a
/// dependency on the machine it runs on, and this crate exists to be the part that cannot.
#[test]
fn the_domain_crate_names_no_effect() {
    let domain: String = code_only(&text_of("req-core/src", "rs"));
    assert!(!domain.contains("std::fs"), "req-core touches the filesystem");
    assert!(!domain.contains("std::net"), "req-core touches the network");
    assert!(!domain.contains("std::process"), "req-core spawns processes");
    assert!(!domain.contains("Utc::now"), "req-core reads the clock");
    assert!(
        !code_only(&read("req-core/Cargo.toml")).contains("clock"),
        "req-core enables chrono's clock feature"
    );
}

/// R32 — the three use cases are the domain's driving port, exported from the crate root.
/// Named here so a refactor that buries them behind the shell fails a test rather than a
/// review.
#[test]
fn the_domain_exports_its_three_use_cases() {
    let core: String = code_only(&text_of("req-core/src", "rs"));
    assert!(core.contains("pub fn plan_mint"), "no plan_mint use case");
    assert!(core.contains("pub fn generate"), "no generate use case");
    assert!(core.contains("pub fn check"), "no check use case");
}

/// R35 — the acceptance suite is the feature files, run with `fail_on_skipped`.
#[test]
fn the_acceptance_suite_cannot_pass_by_skipping() {
    assert!(
        !files_in("features", "feature").is_empty(),
        "no feature file — a green run over zero scenarios certifies nothing"
    );
    assert!(read("tests/cucumber.rs").contains(".fail_on_skipped()"));
}

/// R35 — external behaviour tests in `req-core/tests/`, labelled `// zero:` `// one:` `// many:`,
/// exercise the domain solely through its public API (`arch::inline_core_tests`).
#[test]
fn the_domain_carries_labelled_external_behaviour_tests() {
    let domain_tests: String = text_of("req-core/tests", "rs");
    assert!(domain_tests.contains("// zero:"), "no `// zero:` case in req-core/tests");
    assert!(domain_tests.contains("// one:"), "no `// one:` case in req-core/tests");
    assert!(domain_tests.contains("// many:"), "no `// many:` case in req-core/tests");
}

/// R36 — an untagged scenario proves nothing about the spec, so every scenario is preceded
/// by a tag line.
#[test]
fn every_scenario_carries_a_tag() {
    let lines: Vec<String> = text_of("features", "feature")
        .lines()
        .map(str::trim)
        .map(str::to_owned)
        .collect();
    let scenarios: usize = lines
        .iter()
        .filter(|line: &&String| line.starts_with("Scenario:"))
        .count();
    let tagged: usize = lines
        .windows(2)
        .filter(|pair: &&[String]| pair[1].starts_with("Scenario:") && pair[0].starts_with('@'))
        .count();
    assert!(scenarios > 0, "no scenario at all");
    assert_eq!(tagged, scenarios, "an untagged scenario is a dangling test");
}

/// R36 — and every acceptance id the spec declares is cited by something that runs.
#[test]
fn every_acceptance_id_is_cited_by_a_test() {
    let declared: BTreeSet<String> = declared_acceptance_ids();
    assert_eq!(
        declared.len(),
        29,
        "SPEC.md declares 29 acceptance ids; the extractor found {declared:?}"
    );
    let corpus: String = test_corpus();
    let uncited: Vec<&String> = declared
        .iter()
        .filter(|id: &&String| !corpus.contains(id.as_str()))
        .collect();
    assert!(uncited.is_empty(), "acceptance ids nothing cites: {uncited:?}");
}

/// R37 — the README says what a green run certifies, in the spec's words, and what it does
/// not. Wrapped differently is fine; said differently is not.
#[test]
fn the_readme_states_what_a_green_run_certifies() {
    let readme: String = unwrapped(&read("README.md"));
    assert!(
        readme.contains(&unwrapped(
            "Every requirement and criterion in the matched documents has a unique, stable, \
             resolvable address, and the committed projection is that set."
        )),
        "README.md does not state what a green run certifies"
    );
    assert!(
        readme.contains(&unwrapped(
            "It does **not** certify that the requirements are good, that they are complete, \
             that anything implements them, or that any test covers them. It cannot see a \
             requirement nobody wrote down."
        )),
        "README.md does not state what a green run does not certify"
    );
}
