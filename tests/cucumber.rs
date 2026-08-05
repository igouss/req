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
//! Scaffold only — the step definitions arrive with the tests stage.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code — a terse panic on a broken invariant beats Result plumbing"
)]

use std::path::Path;

use cucumber::World;

/// The state one scenario runs against.
#[derive(Debug, Default, World)]
struct ReqWorld {}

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

    ReqWorld::cucumber()
        .fail_on_skipped()
        .run_and_exit(features)
        .await;
}
