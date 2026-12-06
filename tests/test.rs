// SPDX-License-Identifier: Apache-2.0 OR MIT

#![cfg(not(miri))] // Miri doesn't support std::process::Command: https://github.com/rust-lang/miri/issues/3374

use std::{ffi::OsStr, path::Path, process::Command};

use test_helper::cli::CommandExt as _;

fn fixtures_dir() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"))
}

fn cargo_minimal_versions<O: AsRef<OsStr>>(args: impl AsRef<[O]>) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cargo-minimal-versions"));
    cmd.env("CARGO_MINIMAL_VERSIONS_DENY_WARNINGS", "1");
    cmd.env_remove("RUSTFLAGS");
    cmd.env_remove("CARGO_ENCODED_RUSTFLAGS");
    cmd.env_remove("CARGO_TERM_COLOR");
    cmd.env_remove("GITHUB_ACTIONS");
    cmd.current_dir(env!("CARGO_MANIFEST_DIR"));
    cmd.arg("minimal-versions");
    cmd.args(args.as_ref());
    cmd
}

#[track_caller]
fn test_project(model: &str) -> tempfile::TempDir {
    let tmpdir = tempfile::tempdir().unwrap();
    test_helper::git::copy_tracked_files(fixtures_dir().join(model), tmpdir.path());
    tmpdir
}

#[track_caller]
fn check_or_build(project: &Path, subcommand: &str, direct: bool) {
    let mut cmd = cargo_minimal_versions([
        subcommand,
        "--workspace",
        "--no-private",
        "--detach-path-deps=skip-exact",
        "--all-features",
        "-v",
    ]);
    if direct {
        cmd.arg("--direct");
    }
    let mode = if direct { "direct-minimal-versions" } else { "minimal-versions" };
    let output = cmd.current_dir(project).assert_success();
    output.stderr_contains(format!("update -Z {mode}`"));
    output.stderr_contains(format!("hack {subcommand} --workspace --all-features`"));
    output.stderr_contains("itoa v1.0.0");
    output.stderr_not_contains("itoa v1.0.99");
}

#[test]
fn build() {
    for direct in [false, true] {
        let project = test_project("workspace");
        check_or_build(project.path(), "build", direct);
    }
}

#[test]
fn check_then_test() {
    let project = test_project("workspace");
    check_or_build(project.path(), "check", false);
    // Path dependency and dev-dependency restored after check.
    cargo_minimal_versions(["test", "--workspace", "--all-features", "-v"])
        .current_dir(project.path())
        .assert_success()
        .stdout_contains("test local_and_dev_dependencies ... ok");
}

#[test]
fn help() {
    let short = cargo_minimal_versions(["-h"]).assert_success();
    let long = cargo_minimal_versions(["--help"]).assert_success();
    assert_eq!(short.stdout, long.stdout);
}

#[test]
fn version() {
    let expected = &format!("cargo-minimal-versions {}", env!("CARGO_PKG_VERSION"));
    cargo_minimal_versions(["-V"]).assert_success().stdout_eq(expected);
    cargo_minimal_versions(["--version"]).assert_success().stdout_eq(expected);
}

#[test]
fn update_readme() {
    let new = cargo_minimal_versions(["--help"]).assert_success().stdout;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md");
    let command = "cargo minimal-versions --help";
    test_helper::doc::sync_command_output_to_markdown(path, "readme-long-help", command, new);
}
