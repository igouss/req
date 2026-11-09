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
use std::sync::atomic::{AtomicUsize, Ordering};

use cucumber::gherkin::Step;
use cucumber::World;
use hashid::Id;

/// Where `req` keeps its id registry, relative to the invocation directory.
const REGISTRY: &str = ".req/ids";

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
    /// The last git command's exit code.
    git_exit: Option<i32>,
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
            git_exit: None,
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

    /// Write the registry record of `id`, declared in `document`, as `req init` would adopt
    /// it. Written by hand here, not by `req`, so a scenario's premise does not depend on the
    /// code it is testing.
    fn record(&mut self, id: &str, document: &str) {
        self.write(
            &format!("{REGISTRY}/{id}"),
            &format!("id: {id}\ndocument: {document}\nminted: before-registry"),
        );
    }

    /// The ids the registry under the scratch root records, by file name.
    fn recorded(&self) -> BTreeSet<String> {
        std::fs::read_dir(self.root.join(REGISTRY))
            .map(|entries: std::fs::ReadDir| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry: std::fs::DirEntry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default()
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

#[path = "cucumber/given.rs"]
mod given;
#[path = "cucumber/then.rs"]
mod then;
#[path = "cucumber/when.rs"]
mod when;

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
