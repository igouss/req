//! Executable specs. `cucumber` parses `features/*.feature` and runs the step definitions
//! here, so the Gherkin **is** the behavioural test source.
//!
//! `fail_on_skipped()` is not decoration: without it a step whose definition is missing or
//! misspelled is silently *skipped*, and a feature file full of skipped steps reports green.
//! That is the exact false green this suite exists to prevent.
//!
//! Every scenario must be tagged with the acceptance id it covers
//! (`@req.acc.mint.refuses_to_overwrite`). That tag is the citation `../binding-contract`
//! reads; an untagged scenario proves nothing about the spec.
//!
//! # What a step drives
//!
//! Every scenario runs the real `req` binary in a scratch directory of its own, with that
//! directory as the working directory — the default glob is defined relative to the
//! *invocation* directory, and a test that passed a `--root` would be testing a flag the
//! spec forbids. Nothing here reaches into `req-core`: the domain is exercised by
//! `req-core/tests/`, and these scenarios pin what an operator sees.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code — a terse panic on a broken invariant beats Result plumbing"
)]
#![allow(
    clippy::needless_pass_by_ref_mut,
    clippy::needless_pass_by_value,
    reason = "cucumber mandates the step signature: `&mut World` plus owned captures \
              deserialized from the Gherkin"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::atomic::{AtomicUsize, Ordering};

use cucumber::gherkin::Step;
use cucumber::{given, then, when, World};
use hashid::Id;

/// Hands out one scratch directory per scenario. Scenarios run concurrently, so the
/// directory — not a shared process working directory — is what keeps them apart.
static SCRATCH_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// The state one scenario runs against.
#[derive(Debug, World)]
struct ReqWorld {
    /// The scratch project root. Every asserted path is relative to this. It is emptied when
    /// the scenario starts: the pid in its name repeats across runs inside a pid namespace,
    /// and a registry left by an earlier run would leak into this one.
    root: PathBuf,
    /// The directory `req` is invoked from. The default glob is relative to it.
    cwd: PathBuf,
    /// The bytes of every file a `Given` step wrote, as it wrote them.
    originals: BTreeMap<String, Vec<u8>>,
    /// The bytes a `When I remember` step froze.
    remembered: Option<Vec<u8>>,
    /// The last run's exit code. `None` until the scenario runs `req`.
    exit: Option<i32>,
    /// The last run's stdout.
    stdout: String,
    /// The last run's stderr.
    stderr: String,
}

impl Default for ReqWorld {
    fn default() -> Self {
        let n: usize = SCRATCH_COUNTER.fetch_add(1, Ordering::Relaxed);
        let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("scratch")
            .join(format!("{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("a scratch directory");
        Self {
            cwd: root.clone(),
            root,
            originals: BTreeMap::new(),
            remembered: None,
            exit: None,
            stdout: String::new(),
            stderr: String::new(),
        }
    }
}

impl ReqWorld {
    /// Write `text` plus a closing newline at `rel`, and remember the bytes as written.
    fn write(&mut self, rel: &str, text: &str) {
        let path: PathBuf = self.root.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent directory"))
            .expect("the parent directory is created");
        let bytes: Vec<u8> = format!("{text}\n").into_bytes();
        std::fs::write(&path, &bytes).expect("the file is written");
        self.originals.insert(rel.to_owned(), bytes);
    }

    /// The bytes at `rel`, or a panic naming the path.
    fn read(&self, rel: &str) -> Vec<u8> {
        std::fs::read(self.root.join(rel)).unwrap_or_else(|e: std::io::Error| {
            panic!("reading {rel}: {e}");
        })
    }

    /// The text at `rel`.
    fn read_text(&self, rel: &str) -> String {
        String::from_utf8(self.read(rel)).expect("utf-8")
    }
}

/// The leading code span of a heading or list item, parsed as an id.
///
/// `None` when the line's first inline element is not a code span holding an id — which is
/// exactly the definition of *unminted*.
fn leading_id(line: &str) -> Option<Id> {
    let body: &str = line.trim_start_matches(['#', '-', ' ']);
    let span: &str = body.strip_prefix('`')?.split('`').next()?;
    Id::parse(span).ok()
}

/// Every id sitting in the leading position of a requirement heading or acceptance item.
fn leading_ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|line: &&str| line.starts_with("## ") || line.starts_with("- "))
        .filter_map(leading_id)
        .map(|id: Id| id.to_string())
        .collect()
}

/// The lines that claim to be requirement headings.
fn requirement_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line: &&str| line.starts_with("## "))
        .collect()
}

/// The lines that claim to be acceptance items.
fn criterion_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line: &&str| line.starts_with("- "))
        .collect()
}

/// The docstring under a step. A step written without the docstring its definition needs
/// is a broken scenario, not an empty input.
fn docstring(step: &Step) -> &str {
    step.docstring
        .as_deref()
        .expect("the step carries a docstring")
        .trim_matches('\n')
}

/// The normative projection, read from the package's `fixtures/`.
fn normative_projection() -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/requirements.toon"))
        .expect("the normative projection")
}

// ---------------------------------------------------------------------------
// Given — the scratch project
// ---------------------------------------------------------------------------

#[given(expr = "a document {string} containing:")]
fn a_document(world: &mut ReqWorld, step: &Step, path: String) {
    world.write(&path, docstring(step));
}

#[given(expr = "a file {string} containing:")]
fn a_file(world: &mut ReqWorld, step: &Step, path: String) {
    world.write(&path, docstring(step));
}

#[given(expr = "the normative fixture at {string}")]
fn the_normative_fixture(world: &mut ReqWorld, path: String) {
    let fixture: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/order-intake.req.md");
    let bytes: Vec<u8> = std::fs::read(fixture).expect("the normative fixture");
    std::fs::write(world.root.join(&path), &bytes).expect("the fixture is copied");
    world.originals.insert(path, bytes);
}

#[given(expr = "the working directory is {string}")]
fn the_working_directory_is(world: &mut ReqWorld, path: String) {
    world.cwd = world.root.join(path);
}

// ---------------------------------------------------------------------------
// When — running the tool
// ---------------------------------------------------------------------------

#[when(expr = "I run req {string}")]
fn i_run_req(world: &mut ReqWorld, args: String) {
    let output: Output = std::process::Command::new(env!("CARGO_BIN_EXE_req"))
        .args(args.split_whitespace())
        .current_dir(&world.cwd)
        .output()
        .expect("the req binary runs");
    world.exit = output.status.code();
    world.stdout = String::from_utf8(output.stdout).expect("utf-8 stdout");
    world.stderr = String::from_utf8(output.stderr).expect("utf-8 stderr");
}

#[when(expr = "I remember {string}")]
fn i_remember(world: &mut ReqWorld, path: String) {
    world.remembered = Some(world.read(&path));
}

// ---------------------------------------------------------------------------
// Then — the verdict, the streams, the files
// ---------------------------------------------------------------------------

#[then(expr = "the exit code is {int}")]
fn the_exit_code_is(world: &mut ReqWorld, expected: i32) {
    assert_eq!(
        world.exit,
        Some(expected),
        "exit code\n--- stdout ---\n{}\n--- stderr ---\n{}",
        world.stdout,
        world.stderr
    );
}

#[then(expr = "stdout contains {string}")]
fn stdout_contains(world: &mut ReqWorld, needle: String) {
    assert!(
        world.stdout.contains(&needle),
        "stdout does not contain {needle:?}:\n{}",
        world.stdout
    );
}

#[then(expr = "stdout does not contain {string}")]
fn stdout_does_not_contain(world: &mut ReqWorld, needle: String) {
    assert!(
        !world.stdout.contains(&needle),
        "stdout unexpectedly contains {needle:?}:\n{}",
        world.stdout
    );
}

#[then(expr = "stderr contains {string}")]
fn stderr_contains(world: &mut ReqWorld, needle: String) {
    assert!(
        world.stderr.contains(&needle),
        "stderr does not contain {needle:?}:\n{}",
        world.stderr
    );
}

#[then(expr = "stdout is empty")]
fn stdout_is_empty(world: &mut ReqWorld) {
    assert!(
        world.stdout.is_empty(),
        "stdout should be empty:\n{}",
        world.stdout
    );
}

#[then(expr = "stdout is not empty")]
fn stdout_is_not_empty(world: &mut ReqWorld) {
    assert!(
        !world.stdout.is_empty(),
        "stdout should carry the verdict line"
    );
}

#[then(expr = "stderr is empty")]
fn stderr_is_empty(world: &mut ReqWorld) {
    assert!(
        world.stderr.is_empty(),
        "stderr should be empty:\n{}",
        world.stderr
    );
}

#[then(expr = "stdout has the json field {string} with value {string}")]
fn stdout_has_the_json_field(world: &mut ReqWorld, key: String, value: String) {
    let compact: String = world.stdout.split_whitespace().collect();
    let pair: String = format!("\"{key}\":\"{value}\"");
    assert!(
        compact.contains(&pair),
        "stdout carries no json pair {pair}:\n{}",
        world.stdout
    );
}

#[then(expr = "stdout has the json number {string} with value {int}")]
fn stdout_has_the_json_number(world: &mut ReqWorld, key: String, value: i64) {
    let compact: String = world.stdout.split_whitespace().collect();
    let pair: String = format!("\"{key}\":{value}");
    assert!(
        compact.contains(&pair),
        "stdout carries no json pair {pair}:\n{}",
        world.stdout
    );
}

#[then(expr = "{string} contains {string}")]
fn file_contains(world: &mut ReqWorld, path: String, needle: String) {
    let text: String = world.read_text(&path);
    assert!(
        text.contains(&needle),
        "{path} does not contain {needle:?}:\n{text}"
    );
}

#[then(expr = "{string} does not contain {string}")]
fn file_does_not_contain(world: &mut ReqWorld, path: String, needle: String) {
    let text: String = world.read_text(&path);
    assert!(
        !text.contains(&needle),
        "{path} unexpectedly contains {needle:?}:\n{text}"
    );
}

#[then(expr = "{string} is:")]
fn file_is(world: &mut ReqWorld, step: &Step, path: String) {
    let expected: String = format!("{}\n", docstring(step));
    assert_eq!(world.read_text(&path), expected, "{path}");
}

#[then(expr = "{string} is byte-unchanged")]
fn file_is_byte_unchanged(world: &mut ReqWorld, path: String) {
    let original: Vec<u8> = world
        .originals
        .get(&path)
        .unwrap_or_else(|| panic!("{path} was never written by a Given step"))
        .clone();
    assert_eq!(world.read(&path), original, "{path} changed on disk");
}

#[then(expr = "{string} is byte-identical to what I remembered")]
fn file_is_byte_identical_to_remembered(world: &mut ReqWorld, path: String) {
    let remembered: Vec<u8> = world
        .remembered
        .clone()
        .expect("an earlier step remembered a file");
    assert_eq!(world.read(&path), remembered, "{path} moved between runs");
}

#[then(expr = "{string} is byte-identical to {string}")]
fn file_is_byte_identical_to(world: &mut ReqWorld, left: String, right: String) {
    assert_eq!(world.read(&left), world.read(&right), "{left} vs {right}");
}

#[then(expr = "{string} matches the normative projection")]
fn file_matches_the_normative_projection(world: &mut ReqWorld, path: String) {
    assert_eq!(
        world.read_text(&path),
        String::from_utf8(normative_projection()).expect("utf-8"),
        "{path} is not fixtures/requirements.toon"
    );
}

#[then(expr = "{string} does not exist")]
fn file_does_not_exist(world: &mut ReqWorld, path: String) {
    assert!(
        !world.root.join(&path).exists(),
        "{path} exists and should not"
    );
}

#[then(expr = "every requirement in {string} carries an id")]
fn every_requirement_carries_an_id(world: &mut ReqWorld, path: String) {
    let text: String = world.read_text(&path);
    let lines: Vec<&str> = requirement_lines(&text);
    assert!(!lines.is_empty(), "{path} holds no requirement heading");
    assert!(
        lines.iter().all(|line: &&str| leading_id(line).is_some()),
        "a requirement heading in {path} carries no leading id:\n{lines:#?}"
    );
}

#[then(expr = "every acceptance criterion in {string} carries an id")]
fn every_criterion_carries_an_id(world: &mut ReqWorld, path: String) {
    let text: String = world.read_text(&path);
    let lines: Vec<&str> = criterion_lines(&text);
    assert!(!lines.is_empty(), "{path} holds no acceptance item");
    assert!(
        lines.iter().all(|line: &&str| leading_id(line).is_some()),
        "an acceptance item in {path} carries no leading id:\n{lines:#?}"
    );
}

#[then(expr = "{string} carries {int} distinct ids")]
fn file_carries_distinct_ids(world: &mut ReqWorld, path: String, expected: usize) {
    let text: String = world.read_text(&path);
    let ids: BTreeSet<String> = leading_ids(&text);
    assert_eq!(ids.len(), expected, "{path} carries {ids:?}");
}

// ---------------------------------------------------------------------------
// The runner
// ---------------------------------------------------------------------------

/// An empty `features/` directory makes `run_and_exit` report success over zero scenarios.
/// A suite that passes because it ran nothing is the false green this crate is built to
/// remove, so the runner refuses to start until at least one feature file exists.
fn feature_files_present(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries
        .filter_map(Result::ok)
        .any(|entry: std::fs::DirEntry| {
            entry.path().extension().is_some_and(|ext: &std::ffi::OsStr| ext == "feature")
        })
}

#[tokio::test]
async fn executable_specs() {
    let features: &Path = Path::new("features");
    assert!(
        feature_files_present(features),
        "no *.feature file in {}/ — a green run over zero scenarios certifies nothing",
        features.display()
    );

    // `with_default_cli` is not decoration either: without it the runner parses the *test
    // binary's* argv as its own options, so `cargo test --quiet` — which the quality gate
    // runs — dies on an unexpected argument before a single scenario starts. The suite must
    // answer to the feature files, not to whichever flag the runner was invoked with.
    ReqWorld::cucumber()
        .with_default_cli()
        .fail_on_skipped()
        .run_and_exit(features)
        .await;
}
