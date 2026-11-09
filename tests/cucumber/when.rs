//! When — running the tool.

use std::process::Output;

use cucumber::when;

use super::{ReqWorld};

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
