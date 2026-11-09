//! Then — the verdict, the streams, the files.

use std::collections::BTreeSet;

use cucumber::gherkin::Step;
use cucumber::then;

use super::{
    criterion_lines, docstring, leading_id, leading_ids, normative_projection, requirement_lines,
    ReqWorld,
};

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

#[then(expr = "the last git command exits {int}")]
fn the_last_git_command_exits(world: &mut ReqWorld, expected: i32) {
    assert_eq!(world.git_exit, Some(expected), "git exit code");
}

#[then(expr = "the id registry records every id in {string}")]
fn the_registry_records_every_id_in(world: &mut ReqWorld, path: String) {
    let declared: BTreeSet<String> = leading_ids(&world.read_text(&path));
    assert!(!declared.is_empty(), "{path} declares no id");
    let recorded: BTreeSet<String> = world.recorded();
    let missing: Vec<&String> = declared.difference(&recorded).collect();
    assert!(missing.is_empty(), "the registry lacks {missing:?}; it holds {recorded:?}");
}

#[then(expr = "the id registry holds {int} records")]
fn the_registry_holds(world: &mut ReqWorld, expected: usize) {
    let recorded: BTreeSet<String> = world.recorded();
    assert_eq!(recorded.len(), expected, "{recorded:?}");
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
