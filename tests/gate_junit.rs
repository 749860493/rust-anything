mod common;

use rust_anything::gate::{Check, GateOutcome};
use serde_json::{Value, json};
use std::process::Output;

const BASE: &[&str] = &["fmt", "clippy", "cargo test", "unsafe", "ported"];
const PORT: &[&str] = &[
    "runtime",
    "spawns",
    "tests",
    "error cases",
    "panics",
    "build",
    "coverage",
];

// Use the real serializer so changes to gate --json exercise the converter.
fn report(extra: &[&'static str], failed: &[&'static str]) -> Value {
    let checks = BASE
        .iter()
        .chain(extra)
        .map(|&name| Check {
            name,
            passed: !failed.contains(&name),
            detail: "PRIVATE recorded input".into(),
            fix: Some("PRIVATE command".into()),
        })
        .collect();
    serde_json::to_value(GateOutcome {
        stamp: rust_anything::state::Stamp::of("0123456789abcdef".into(), "gate"),
        checks,
        failed: failed.to_vec(),
        passed: failed.is_empty(),
        notes: vec!["PRIVATE note".into()],
        ..GateOutcome::default()
    })
    .unwrap()
}

fn convert(label: &str, input: &str) -> Output {
    let dir = common::Scratch::new(
        std::env::temp_dir().join(format!("ra-gate-junit-{label}-{}", std::process::id())),
    );
    let path = dir.join("gate.json");
    std::fs::write(&path, input).unwrap();
    let out = common::cli()
        .current_dir(&dir)
        .args(["gate", "--junit-from", "gate.json"])
        .output()
        .unwrap();
    assert!(!dir.join(".rust-anything").exists());
    out
}

#[test]
fn reports_failure_by_name_without_replaying_or_leaking_details() {
    let value = report(&[PORT, &["api", "behavior"]].concat(), &["behavior"]);
    let out = convert("red", &value.to_string());
    assert!(out.status.success(), "{:?}", out.stderr);
    let xml = String::from_utf8(out.stdout).unwrap();
    assert!(xml.starts_with("<?xml"));
    assert!(xml.contains(r#"tests="14" failures="1" errors="0""#));
    assert_eq!(xml.matches("<testcase ").count(), 14);
    assert_eq!(xml.matches("<failure ").count(), 1);
    assert!(xml.contains(r#"name="behavior"><failure "#));
    assert!(!xml.contains("PRIVATE"));
    assert!(xml.ends_with("</testsuite>\n"));
}

#[test]
fn handles_lifted_crates_and_build_failures_without_inventing_replay() {
    let lifted = report(&["a & b < \"x\"> '", "lifted"], &[]);
    let out = convert("lifted", &lifted.to_string());
    assert!(out.status.success());
    let xml = String::from_utf8(out.stdout).unwrap();
    assert!(xml.contains(r#"tests="7" failures="0""#));
    assert!(xml.contains("a &amp; b &lt; &quot;x&quot;&gt; &apos;"));
    assert!(!xml.contains("<failure"));
    let build = report(PORT, &["clippy", "build"]);
    let out = convert("build", &build.to_string());
    assert!(out.status.success());
    let xml = String::from_utf8(out.stdout).unwrap();
    assert_eq!(xml.matches("<failure ").count(), 2);
    assert!(!xml.contains("behavior"));
    let missing = report(&[PORT, &["behavior"]].concat(), &["build", "behavior"]);
    assert!(convert("absent", &missing.to_string()).status.success());
}

#[test]
fn rejects_partial_or_contradictory_results_before_writing_xml() {
    let green = report(&[PORT, &["api", "behavior", "held-out"]].concat(), &[]);
    let valid = green.to_string();
    assert!(convert("bad", &valid).status.success());
    let mut invalid = vec![
        String::new(),
        valid[..valid.len() - 1].to_string(),
        format!("{valid}\n{valid}"),
        format!("{valid}{}", " ".repeat(8 * 1024 * 1024)),
        valid.replacen(r#""passed":true"#, r#""passed":false,"passed":true"#, 1),
        report(PORT, &[]).to_string(),
        report(&[PORT, &["behavior"]].concat(), &["build"]).to_string(),
        report(
            &[PORT, &["api", "behavior"]].concat(),
            &["build", "behavior"],
        )
        .to_string(),
        report(
            &[PORT, &["api", "behavior", "held-out"]].concat(),
            &["behavior"],
        )
        .to_string(),
        report(&[PORT, &["batch", "behavior"]].concat(), &["behavior"]).to_string(),
        report(&[PORT, &["api", "behavior"]].concat(), &[]).to_string(),
    ];
    for (key, value) in [
        ("schema", json!("rust-anything/diff@1")),
        ("failed", json!(["fmt"])),
        ("checks", json!([])),
        ("comparison", Value::Null),
        ("notes", Value::Null),
        ("passed", json!(false)),
    ] {
        let mut bad = green.clone();
        bad[key] = value;
        invalid.push(bad.to_string());
    }
    for (key, value) in [
        ("name", json!("")),
        ("name", json!("a\0b")),
        ("name", json!("fmt")),
        ("passed", json!("PRIVATE")),
        ("passed", json!(false)),
        ("detail", Value::Null),
    ] {
        let mut bad = green.clone();
        bad["checks"][1][key] = value;
        invalid.push(bad.to_string());
    }
    let mut partial = green;
    partial["checks"][0]
        .as_object_mut()
        .unwrap()
        .remove("passed");
    invalid.push(partial.to_string());
    for (i, raw) in invalid.iter().enumerate() {
        let out = convert("bad", raw);
        assert!(!out.status.success(), "accepted malformed report {i}");
        assert!(out.stdout.is_empty(), "partial XML for report {i}");
        assert!(!String::from_utf8_lossy(&out.stderr).contains("PRIVATE"));
    }
}

#[test]
fn conversion_cannot_be_combined_with_running_a_gate() {
    let dir = common::Scratch::new(
        std::env::temp_dir().join(format!("ra-gate-junit-flags-{}", std::process::id())),
    );
    let input = report(&[PORT, &["api", "behavior", "held-out"]].concat(), &[]);
    std::fs::write(dir.join("gate.json"), input.to_string()).unwrap();
    for flag in [
        "--history",
        "--json",
        "--json-events",
        "--held-out-cases=0",
        ".",
    ] {
        let out = common::cli()
            .current_dir(&dir)
            .args(["gate", "--junit-from", "gate.json", flag])
            .output()
            .unwrap();
        assert!(!out.status.success(), "{flag}");
        assert!(
            !String::from_utf8_lossy(&out.stdout).contains("<testsuite"),
            "{flag}"
        );
    }
    assert!(!dir.join(".rust-anything").exists());
}
