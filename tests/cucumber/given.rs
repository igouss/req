//! Given — the scratch project.

use std::path::{Path, PathBuf};

use cucumber::gherkin::Step;
use cucumber::given;

use super::{docstring, ReqWorld};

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
