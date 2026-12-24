//! A zero-argument Go export must generate a crate that passes
//! `cargo clippy --all-targets -- -D warnings`.
//!
//! Neither its wire wrapper nor a JSON dispatcher over such exports alone has an argument to
//! decode, so binding one would leave an unused variable in the generated `src/lib.rs` and fail
//! the lint gate.

mod common;

use rust_anything::bridge;
use rust_anything::process;
use std::process::Command;

const SOURCE: &str = "package counts

func Numbers() []int { return []int{1, 2} }

// Add keeps the JSON dispatcher's `args` used, so only the wire wrapper can leave one unused.
func Add(x int) int { return x + 1 }
";

const PORT: &str = "#![forbid(unsafe_code)]

pub fn numbers() -> Result<Vec<i64>, String> {
    Ok(vec![1, 2])
}

pub fn add(x: i64) -> Result<i64, String> {
    Ok(x + 1)
}
";

/// Bounded tool check: a stalled probe times out instead of hanging the test. A missing
/// executable (launch error saying it was not found) or an unsuccessful version check skips with
/// a note, or fails when `RUST_ANYTHING_REQUIRE` names the runtime; other runner errors fail.
fn tool_available(
    runtime: &str,
    program: &str,
    args: &[&str],
    dir: Option<&std::path::Path>,
) -> bool {
    let required = std::env::var("RUST_ANYTHING_REQUIRE").is_ok_and(|list| {
        list.split(',')
            .any(|r| r.trim().eq_ignore_ascii_case(runtime))
    });
    let mut cmd = Command::new(program);
    cmd.args(args);
    if let Some(dir) = dir {
        cmd.current_dir(dir);
    }
    let available = match process::output(&mut cmd, process::QUICK) {
        Ok(out) => out.status.success(),
        Err(e) if format!("{e:#}").contains("not found") => false,
        Err(e) => panic!("running {program} {}: {e}", args.join(" ")),
    };
    if available {
        return true;
    }
    assert!(
        !required,
        "{runtime} is required (RUST_ANYTHING_REQUIRE) but {program} {} was not found",
        args.join(" ")
    );
    eprintln!("skipped: {runtime} was not found");
    false
}

/// Bridges `source`, a one-file Go package, writes `port` into the crate and runs the gate's
/// clippy check on it, if clippy is there. Returns the generated `src/lib.rs`, or `None` without
/// Go or cargo.
fn bridge_and_lint(label: &str, source: &str, port: &str) -> Option<String> {
    if !tool_available("go", "go", &["version"], None)
        || !tool_available("cargo", "cargo", &["--version"], None)
    {
        return None;
    }
    let root = common::Scratch::unique(label);
    std::fs::write(
        root.join("go.mod"),
        "module example.com/counts\n\ngo 1.21\n",
    )
    .unwrap();
    std::fs::write(root.join("counts.go"), source).unwrap();
    let out = root.join("port");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "counts.go",
        kind: None,
        out: Some(out.clone()),
        name: Some("go-counts-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let lib = std::fs::read_to_string(out.join("src/lib.rs")).unwrap();
    std::fs::write(out.join("src/port.rs"), port).unwrap();
    if !tool_available("clippy", "cargo", &["clippy", "--version"], Some(&out)) {
        return Some(lib);
    }
    let output = process::output(
        Command::new("cargo")
            .args(["clippy", "--all-targets", "--", "-D", "warnings"])
            .current_dir(&out),
        process::BUILD,
    )
    .unwrap();
    assert!(output.status.success(), "{}", output.stderr_text());
    Some(lib)
}

#[test]
fn a_zero_argument_go_export_passes_clippy() {
    let Some(lib) = bridge_and_lint("rust-anything-go-zero-arg", SOURCE, PORT) else {
        return;
    };
    assert!(
        lib.contains("pub unsafe extern \"C\" fn rust_anything_w_Numbers("),
        "Numbers did not take the wire path:\n{lib}"
    );
}

/// #2921: with no parameter in the whole unit, the JSON dispatcher reads no argument either.
#[test]
fn a_go_unit_without_any_parameter_passes_clippy() {
    let source = "package counts\n\nfunc Numbers() []int { return []int{1, 2} }\n";
    let port = "#![forbid(unsafe_code)]

pub fn numbers() -> Result<Vec<i64>, String> {
    Ok(vec![1, 2])
}
";
    bridge_and_lint("rust-anything-go-no-params", source, port);
}
