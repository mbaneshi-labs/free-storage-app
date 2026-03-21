//! Integration tests for the `fs` CLI binary.
//!
//! These tests exercise the compiled binary via `assert_cmd`, verifying that
//! each subcommand exits cleanly and produces expected output.

use assert_cmd::Command;
use predicates::prelude::*;

/// Helper: return a `Command` for the `fs` binary.
fn fs_cmd() -> Command {
    Command::cargo_bin("fs").expect("binary `fs` should be built")
}

/// Path to this crate's directory — a known Rust project we can point commands at.
fn crate_dir() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

// ── help & version ──────────────────────────────────────────────────────────

#[test]
fn help_exits_0_and_contains_unified() {
    fs_cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Unified"));
}

#[test]
fn version_exits_0_and_contains_version() {
    fs_cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

// ── find ────────────────────────────────────────────────────────────────────

#[test]
fn find_toml_in_crate_dir() {
    fs_cmd()
        .args(["find", "*.toml", crate_dir()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Cargo.toml"));
}

// ── grep ────────────────────────────────────────────────────────────────────

#[test]
fn grep_pub_fn_in_src() {
    let src = format!("{}/src", crate_dir());
    fs_cmd()
        .args(["grep", "pub fn", &src])
        .assert()
        .success();
    // We don't check stdout content because grep may print to stderr too,
    // but exit 0 means matches were found.
}

// ── disks ───────────────────────────────────────────────────────────────────

#[test]
fn disks_exits_0() {
    fs_cmd()
        .arg("disks")
        .assert()
        .success();
}

#[test]
fn disks_json_is_valid() {
    let output = fs_cmd()
        .args(["disks", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let parsed: serde_json::Value =
        serde_json::from_slice(&output).expect("disks --json should produce valid JSON");
    assert!(parsed.is_array(), "disks --json should return a JSON array");
}

// ── stats ───────────────────────────────────────────────────────────────────

#[test]
fn stats_contains_rust() {
    fs_cmd()
        .args(["stats", crate_dir()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Rust"));
}

// ── completions ─────────────────────────────────────────────────────────────

#[test]
fn completions_zsh_is_nonempty() {
    fs_cmd()
        .args(["completions", "zsh"])
        .assert()
        .success()
        .stdout(predicate::str::is_empty().not());
}
