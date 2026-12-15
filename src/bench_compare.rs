//! Compare the two sides independently. The speedup can stay flat when both slow down.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result, ensure};
use rust_anything::harness::BenchRow;
use serde::Serialize;

#[derive(Serialize)]
pub struct Comparison<'a> {
    #[serde(rename = "fn")]
    name: &'a str,
    status: &'static str,
    before: Option<&'a BenchRow>,
    after: Option<&'a BenchRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    change_pct: Option<f64>,
}

pub fn load(path: &Path) -> Result<BTreeMap<String, BenchRow>> {
    let read = || -> Result<_> {
        let rows: Vec<BenchRow> = serde_json::from_slice(&std::fs::read(path)?)
            .context("expected the array from bench --json (without --baseline)")?;
        ensure!(!rows.is_empty(), "empty bench report");
        let mut by_name = BTreeMap::new();
        for row in rows {
            ensure!(!row.name.trim().is_empty(), "missing function name");
            let name = row.name.clone();
            ensure!(
                by_name.insert(name.clone(), row).is_none(),
                "duplicate function {name:?}"
            );
        }
        Ok(by_name)
    };
    read().with_context(|| format!("reading {}", path.display()))
}

pub fn compare<'a>(
    before: &'a BTreeMap<String, BenchRow>,
    after: &'a BTreeMap<String, BenchRow>,
) -> Vec<Comparison<'a>> {
    let names: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    names
        .into_iter()
        .map(|name| {
            let before = before.get(name);
            let after = after.get(name);
            let (status, change_pct) = match (before, after) {
                (None, _) => ("added", None),
                (_, None) => ("removed", None),
                (Some(a), Some(b)) if a.failing || b.failing => ("failing", None),
                (Some(a), Some(b)) if a.cases != b.cases => ("cases_changed", None),
                (Some(a), _) if a.cases == 0 => ("no_cases", None),
                (Some(a), Some(b)) => {
                    let pct = (b.rust_ns - a.rust_ns) / a.rust_ns * 100.0;
                    if a.rust_ns > 0.0 && b.rust_ns > 0.0 && pct.is_finite() {
                        ("compared", Some(pct))
                    } else {
                        ("invalid_time", None)
                    }
                }
            };
            Comparison {
                name,
                status,
                before,
                after,
                change_pct,
            }
        })
        .collect()
}

impl Comparison<'_> {
    pub fn line(&self) -> String {
        let side = |row: Option<&BenchRow>| match row {
            Some(r) => format!(
                "{} cases, Rust {:.2} ns, original {:.2} ns",
                r.cases, r.rust_ns, r.original_ns
            ),
            None => "-".to_owned(),
        };
        let change = match self.change_pct {
            Some(pct) => format!("{pct:+.1}% Rust time"),
            None => self.status.to_owned(),
        };
        format!(
            "{}  {change}  {} -> {}",
            self.name,
            side(self.before),
            side(self.after)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_matching_successful_measurements_get_a_percentage() {
        let row = |cases, rust_ns, failing| BenchRow {
            cases,
            rust_ns,
            failing,
            ..Default::default()
        };
        for (a, b, expected) in [
            (row(2, 10., true), row(2, 9., false), "failing"),
            (row(2, 10., false), row(2, 9., true), "failing"),
            (row(1, 10., false), row(2, 9., false), "cases_changed"),
            (row(0, 10., false), row(0, 9., false), "no_cases"),
            (row(2, 0., false), row(2, 9., false), "invalid_time"),
            (row(2, 5., false), row(2, -1., false), "invalid_time"),
            (
                row(2, f64::MIN_POSITIVE, false),
                row(2, 100., false),
                "invalid_time",
            ),
        ] {
            let old = BTreeMap::from([("f".into(), a)]);
            let new = BTreeMap::from([("f".into(), b)]);
            let result = compare(&old, &new);
            assert_eq!(result[0].status, expected);
            assert!(result[0].change_pct.is_none());
        }
    }
}
