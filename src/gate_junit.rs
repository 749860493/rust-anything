//! Convert a complete saved gate verdict. Never rerun the gate or copy its diagnostics.
use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct Report<'a> {
    schema: String,
    at: String,
    port: String,
    passed: bool,
    failed: Vec<String>,
    #[serde(rename = "notes")]
    _notes: Vec<String>,
    #[serde(rename = "comparison")]
    _comparison: serde_json::Map<String, serde_json::Value>,
    #[serde(borrow)]
    checks: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct Check {
    name: String,
    passed: bool,
    #[serde(rename = "detail")]
    _detail: String,
    #[serde(rename = "fix")]
    _fix: Option<String>,
}

// Serde also accepts positional arrays for structs. A gate and its checks are objects.
// Do not echo the offending value from a deserialization error to the CI log.
fn object<'a, T: Deserialize<'a>>(input: &'a str) -> Result<T> {
    ensure!(
        input.trim_start().starts_with('{'),
        "expected a gate JSON object"
    );
    serde_json::from_str(input).map_err(|_| anyhow::anyhow!("invalid or incomplete gate JSON"))
}

fn checks(input: &str) -> Result<Vec<Check>> {
    let report: Report<'_> = object(input)?;
    ensure!(
        report.schema == rust_anything::state::schema("gate"),
        "expected gate JSON from `gate --json`"
    );
    ensure!(
        !report.at.trim().is_empty() && !report.port.trim().is_empty(),
        "incomplete gate stamp"
    );
    let checks = report
        .checks
        .iter()
        .map(|raw| object::<Check>(raw.get()))
        .collect::<Result<Vec<_>>>()?;
    let mut names = HashSet::new();
    for check in &checks {
        let id = check.name.as_str();
        ensure!(
            !id.is_empty()
                && id.trim() == id
                && !id
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}')),
            "invalid gate check name"
        );
        ensure!(names.insert(id), "duplicate gate check");
    }
    let failures = checks.iter().filter(|c| !c.passed).map(|c| &c.name);
    ensure!(
        failures.eq(&report.failed) && report.passed == report.failed.is_empty(),
        "gate verdict disagrees with the checks"
    );

    // Only require checks the gate always emits on that path. A failed
    // build can prevent replay, and lifted crates have no bindings.
    let failed = |name: &str| report.failed.iter().any(|check| check == name);
    let mut required = vec!["fmt", "clippy", "cargo test", "unsafe", "ported"];
    if names.contains("lifted") {
        let replay = ["build", "behavior", "api", "batch", "held-out", "coverage"];
        ensure!(
            !replay.iter().any(|id| names.contains(id)),
            "mixed lifted and bound gate checks"
        );
    } else {
        required.extend(["runtime", "spawns", "tests", "error cases", "panics"]);
        required.extend(["build", "coverage"]);
        // When cases are absent the gate reports a behavior failure even
        // after a failed build. A successful replay still requires a build.
        if failed("build") {
            ensure!(
                !names.contains("api") && (!names.contains("behavior") || failed("behavior")),
                "replay cannot succeed after a failed build"
            );
        } else {
            required.push("behavior");
            if !failed("behavior") {
                required.push("api");
            }
        }
        ensure!(
            !names.contains("batch") || names.contains("api"),
            "batch check without a replay"
        );
        let clean = !failed("build") && !failed("behavior") && !failed("api") && !failed("batch");
        ensure!(
            names.contains("held-out") == clean,
            "held-out check disagrees with replay outcome"
        );
    }
    for name in required {
        ensure!(names.contains(name), "missing gate check: {name}");
    }
    Ok(checks)
}

pub(crate) fn write(path: &Path) -> Result<()> {
    const LIMIT: u64 = 8 * 1024 * 1024;
    let mut input = String::new();
    File::open(path)
        .context("opening gate JSON")?
        .take(LIMIT + 1)
        .read_to_string(&mut input)
        .context("reading gate JSON")?;
    ensure!(input.len() as u64 <= LIMIT, "gate JSON exceeds 8 MiB");

    // Validate the entire report before emitting even a partial test suite.
    let checks = checks(&input)?;
    let failures = checks.iter().filter(|c| !c.passed).count();
    let mut out = std::io::stdout().lock();
    writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#)?;
    writeln!(
        out,
        r#"<testsuite name="rust-anything gate" tests="{}" failures="{failures}" errors="0">"#,
        checks.len()
    )?;
    for check in checks {
        let name = check
            .name
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;");
        write!(
            out,
            r#"  <testcase classname="rust-anything.gate" name="{name}""#
        )?;
        if check.passed {
            writeln!(out, "/>")?;
        } else {
            writeln!(out, r#"><failure message="Gate check failed"/></testcase>"#)?;
        }
    }
    writeln!(out, "</testsuite>")?;
    out.flush()?;
    Ok(())
}
