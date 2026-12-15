mod common;

use serde_json::{Value, json};
use std::process::Output;

fn convert(report: &str, extra: &[&str]) -> Output {
    let dir = (0..)
        .map(|id| std::env::temp_dir().join(format!("gate-junit-{}-{id}", std::process::id())))
        .find(|path| match std::fs::create_dir(path) {
            Ok(()) => true,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => false,
            Err(e) => panic!("creating test directory: {e}"),
        })
        .unwrap();
    std::fs::write(dir.join("gate.json"), report).unwrap();
    let out = common::cli()
        .current_dir(&dir)
        .args(["gate", "--junit-from", "gate.json"])
        .args(extra)
        .output()
        .unwrap();
    assert!(!dir.join(".rust-anything").exists());
    std::fs::remove_dir_all(dir).unwrap();
    out
}

#[test]
fn convert_only_complete_consistent_gate_results() {
    let mut report = json!({
        "schema": "rust-anything/gate@1", "at":"2026-01-01T00:00:00Z", "port":"abc",
        "passed":false, "failed":["a & <b> \"c\""],
        "checks":[{"name":"build","passed":true,"detail":"PRIVATE"},
                  {"name":"a & <b> \"c\"","passed":false,"fix":"PRIVATE"}]
    });
    let out = convert(&report.to_string(), &[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let xml = String::from_utf8(out.stdout).unwrap();
    assert!(xml.contains(r#"tests="2" failures="1""#));
    assert!(xml.contains(r#"name="a &amp; &lt;b&gt; &quot;c&quot;""#));
    assert_eq!(xml.matches("<failure ").count(), 1);
    assert!(!xml.contains("PRIVATE"));
    for (path, value) in [
        ("/schema", json!("rust-anything/history@1")),
        ("/port", json!("")),
        ("/checks/1/name", json!("build")),
        ("/checks/0/name", json!("bad\u{0001}")),
        ("/checks", json!([])),
        ("/failed", json!(["build"])),
        ("/passed", json!(true)),
        ("/checks/1/passed", Value::Null),
    ] {
        let mut bad = report.clone();
        *bad.pointer_mut(path).unwrap() = value;
        let out = convert(&bad.to_string(), &[]);
        assert!(!out.status.success() && out.stdout.is_empty(), "{path}");
    }
    assert!(!convert("{", &[]).status.success());
    for flag in [
        "--history",
        "--json",
        "--json-events",
        "--held-out-cases=0",
        ".",
    ] {
        assert!(
            !convert(&report.to_string(), &[flag]).status.success(),
            "{flag}"
        );
    }
    report["checks"][1]["passed"] = json!(true);
    report["passed"] = json!(true);
    report["failed"] = json!([]);
    let out = convert(&report.to_string(), &[]);
    assert!(out.status.success());
    let xml = String::from_utf8(out.stdout).unwrap();
    assert!(xml.contains(r#"tests="2" failures="0""#));
    assert!(!xml.contains("<failure "));
}
