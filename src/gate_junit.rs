//! Read only the verdict and check identities. Diagnostics can contain recorded inputs.
use std::{collections::BTreeSet, fmt::Write as _, path::Path};

use anyhow::{Context, Result, ensure};
use rust_anything::state;
use serde::Deserialize;

#[derive(Deserialize)]
struct Report {
    #[serde(flatten)]
    stamp: state::Stamp,
    passed: bool,
    failed: Vec<String>,
    checks: Vec<Check>,
}

#[derive(Deserialize)]
struct Check {
    name: String,
    passed: bool,
}

pub fn convert(path: &Path) -> Result<String> {
    let report: Report =
        serde_json::from_slice(&std::fs::read(path).context("reading gate report")?)
            .context("expected one complete gate --json report")?;
    let stamp = report.stamp;
    ensure!(
        stamp.schema == state::schema("gate")
            && !stamp.at.trim().is_empty()
            && !stamp.port.trim().is_empty(),
        "expected a stamped gate result"
    );
    ensure!(!report.checks.is_empty(), "gate report has no checks");

    let mut names = BTreeSet::new();
    let mut failed = BTreeSet::new();
    for check in &report.checks {
        let name = check.name.as_str();
        ensure!(
            !name.trim().is_empty()
                && !name.contains(['\u{fffe}', '\u{ffff}'])
                && !name.contains(char::is_control),
            "invalid gate check name"
        );
        ensure!(names.insert(name), "duplicate gate check");
        if !check.passed {
            failed.insert(name);
        }
    }
    ensure!(
        report.passed == failed.is_empty()
            && failed.len() == report.failed.len()
            && report
                .failed
                .iter()
                .all(|name| failed.remove(name.as_str())),
        "gate verdict and failing checks disagree"
    );

    let mut xml = format!(
        "<testsuite name=\"rust-anything gate\" tests=\"{}\" failures=\"{}\">\n",
        report.checks.len(),
        report.failed.len()
    );
    for check in report.checks {
        let name = check
            .name
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;");
        write!(xml, "  <testcase classname=\"gate\" name=\"{name}\">")?;
        if !check.passed {
            xml.push_str("<failure message=\"Gate check failed\"/>");
        }
        xml.push_str("</testcase>\n");
    }
    xml.push_str("</testsuite>\n");
    Ok(xml)
}
