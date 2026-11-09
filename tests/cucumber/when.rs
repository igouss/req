//! When — running the tool.

use std::process::Output;

use cucumber::gherkin::Step;
use cucumber::when;

use super::{docstring, ReqWorld};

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

/// Run git in the scratch root with a fixed identity and no user or system config, so a
/// scenario's merge depends on git's merge rules alone.
pub(super) fn git(world: &mut ReqWorld, args: &str) {
    let output: Output = std::process::Command::new("git")
        .args(args.split_whitespace())
        .current_dir(&world.root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", world.root.parent().expect("a parent"))
        .env("GIT_AUTHOR_NAME", "req")
        .env("GIT_AUTHOR_EMAIL", "req@example.invalid")
        .env("GIT_COMMITTER_NAME", "req")
        .env("GIT_COMMITTER_EMAIL", "req@example.invalid")
        .output()
        .expect("git runs");
    world.git_exit = output.status.code();
}

#[when(expr = "I run git {string}")]
fn i_run_git(world: &mut ReqWorld, args: String) {
    git(world, &args);
}

#[when(expr = "I commit everything as {string}")]
fn i_commit_everything(world: &mut ReqWorld, message: String) {
    git(world, "add -A");
    git(world, &format!("commit -q -m {message}"));
    assert_eq!(world.git_exit, Some(0), "the commit {message} failed");
}

#[when(expr = "I append to {string}:")]
fn i_append_to(world: &mut ReqWorld, step: &Step, path: String) {
    let mut text: String = world.read_text(&path);
    text.push_str(docstring(step));
    text.push('\n');
    std::fs::write(world.root.join(&path), text).expect("the file is written");
}

#[when(expr = "I remember {string}")]
fn i_remember(world: &mut ReqWorld, path: String) {
    world.remembered = Some(world.read(&path));
}
