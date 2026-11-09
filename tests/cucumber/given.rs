//! Given — the scratch project.

use std::path::{Path, PathBuf};

use cucumber::gherkin::Step;
use cucumber::given;

use super::when::git;
use super::{docstring, leading_ids, ReqWorld, REGISTRY};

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

#[given(expr = "the id registry records every id in the documents")]
fn the_registry_records_every_id(world: &mut ReqWorld) {
    let declared: Vec<(String, String)> = world
        .originals
        .iter()
        .filter(|&(path, _): &(&String, &Vec<u8>)| path.ends_with(".req.md"))
        .flat_map(|(path, bytes): (&String, &Vec<u8>)| {
            leading_ids(&String::from_utf8_lossy(bytes))
                .into_iter()
                .map(|id: String| (id, path.clone()))
                .collect::<Vec<(String, String)>>()
        })
        .collect();
    std::fs::create_dir_all(world.root.join(REGISTRY)).expect("the registry");
    for (id, path) in declared {
        world.record(&id, &path);
    }
}

#[given(expr = "the id registry also records {string}, retired from {string}")]
fn the_registry_also_records(world: &mut ReqWorld, id: String, document: String) {
    world.record(&id, &document);
}

#[given(expr = "a git repository holding every file, committed on {string}")]
fn a_git_repository(world: &mut ReqWorld, branch: String) {
    git(world, &format!("init -q -b {branch}"));
    git(world, "add -A");
    git(world, "commit -q -m base");
    assert_eq!(world.git_exit, Some(0), "the base commit failed");
}

#[given(expr = "the working directory is {string}")]
fn the_working_directory_is(world: &mut ReqWorld, path: String) {
    world.cwd = world.root.join(path);
}
