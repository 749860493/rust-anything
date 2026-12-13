//! Check which deliberate changes to a trusted N-API port its recording can distinguish.
//! Cargo and Node execute local code. The copies protect the working files from edits,
//! not the host from untrusted code.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::bridge::{Kind, Manifest};
use crate::{contract, harness, process, recording, state};

mod edits;
mod stage;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Detected,
    Surviving,
    Invalid,
    Inconclusive,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Mutant {
    pub label: String,
    /// Digest of the complete replacement for src/port.rs.
    pub sha256: String,
    pub status: Status,
    pub detail: String,
    pub mismatches: usize,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Report {
    pub schema: String,
    pub at: String,
    pub port: String,
    pub inputs: String,
    /// Same digest as the original-side contract.
    pub sha256: String,
    pub cases: usize,
    pub detected: usize,
    pub surviving: usize,
    pub invalid: usize,
    pub inconclusive: usize,
    pub mutants: Vec<Mutant>,
    pub passed: bool,
}

pub fn text(report: &Report) -> String {
    let mut lines = vec![format!(
        "Baseline matched {} recorded calls. {} detected, {} surviving, {} invalid, {} inconclusive.",
        report.cases, report.detected, report.surviving, report.invalid, report.inconclusive
    )];
    for mutant in &report.mutants {
        lines.push(format!("  {} — {}", mutant.label, mutant.detail));
    }
    if report.surviving > 0 {
        lines.push("Review surviving changes. Add inputs that distinguish them, or check whether they are equivalent.".into());
    }
    lines.join("\n")
}

fn no_interrupted_recording(dir: &Path) -> Result<()> {
    ensure!(
        !dir.join(harness::WORK_DIR)
            .join("fuzz-restore")
            .try_exists()?,
        "a recording round is in progress or was interrupted. Finish it or run diff to recover the recording first"
    );
    Ok(())
}

/// No lockfile, recovery or state writes in the real bridge. Verify the private
/// copy against the manifest resolved at its original location (root may be relative).
fn verify(copy: &Path, manifest: &Manifest, digest: &str) -> Result<usize> {
    ensure!(
        contract::fingerprint(copy, contract::FILES)? == digest,
        "the recording changed"
    );
    ensure!(
        manifest.root.join(&manifest.unit).try_exists()?,
        "the original unit is missing"
    );
    let check = recording::verify(
        copy,
        manifest,
        recording::VerifyOptions {
            per_export: true,
            ..Default::default()
        },
    );
    ensure!(check.ok(), "{}", check.refusal());
    ensure!(
        !check.legacy && check.cases > 0,
        "mutation testing requires a fingerprinted recording"
    );
    Ok(check.cases)
}

/// Shared dependencies are fine. A fresh bridge artifact is mandatory, including
/// when Cargo's timestamp check sees two writes in the same clock tick.
fn build(dir: &Path, target: &Path, lib: &str) -> Result<bool> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(dir)
        .args([
            "build",
            "--release",
            "--lib",
            "--locked",
            "--message-format=json",
            "--target-dir",
        ])
        .arg(target)
        .env("CARGO_TARGET_DIR", target)
        .env_remove("CARGO_BUILD_BUILD_DIR");
    let started = SystemTime::now();
    let output = process::output(&mut cmd, process::BUILD)?;
    let cargo = dir.join("Cargo.toml");
    let built = target.join("release").join(format!(
        "{}{lib}{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    ));
    let mut fresh_build = false;
    let mut compile_error = false;
    for msg in output
        .stdout
        .split(|b| *b == b'\n')
        .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
    {
        if msg["manifest_path"].as_str().map(Path::new) != Some(&cargo)
            || msg["target"]["name"] != lib
        {
            continue;
        }
        if msg["reason"] == "compiler-message" && msg["message"]["level"] == "error" {
            compile_error = true;
        }
        if msg["reason"] == "compiler-artifact"
            && msg["fresh"] == false
            && msg["filenames"].as_array().is_some_and(|files| {
                files
                    .iter()
                    .any(|p| p.as_str().map(Path::new) == Some(&built))
            })
        {
            fresh_build = true;
        }
    }
    if !output.success() && compile_error {
        return Ok(false);
    }
    ensure!(
        output.success(),
        "Cargo failed to build the isolated bridge. Check the toolchain and Cargo.lock with a normal build"
    );
    ensure!(
        fresh_build && built.is_file(),
        "Cargo did not report a newly compiled native library"
    );
    let deps =
        fs::read_to_string(built.with_extension("d")).context("reading Cargo build inputs")?;
    let port = dir.join("src/port.rs");
    ensure!(
        deps.replace("\\ ", " ")
            .contains(port.to_str().context("non-UTF-8 temporary path")?),
        "Cargo did not compile the trial's src/port.rs"
    );
    harness::install_dated(&built, &dir.join(format!("{lib}.node")), dir, started)?;
    Ok(true)
}

fn returned(actual: &Value) -> bool {
    match actual {
        Value::Array(steps) => !steps.is_empty() && steps.iter().all(returned),
        _ => {
            actual.get("ok").is_some()
                && actual.get("error").is_none()
                && actual.get("panic").is_none()
        }
    }
}

fn classify(diff: harness::DiffOutcome, cases: usize) -> Result<(Status, usize)> {
    ensure!(
        cases > 0
            && diff.total == cases
            && diff.passed.checked_add(diff.failed) == Some(cases)
            && diff.missing.is_empty()
            && diff.left_out.is_empty()
            && diff.not_rerun == 0
            && diff.accepted == 0
            && diff.failed == diff.mismatches.len(),
        "incomplete mutation replay"
    );
    if diff.all_replayed() {
        return Ok((Status::Surviving, 0));
    }
    ensure!(
        diff.mismatches.iter().all(|m| returned(&m["actual"])),
        "the port threw an error or panicked during replay"
    );
    Ok((Status::Detected, diff.failed))
}

struct Trial<'a> {
    template: &'a Path,
    root: &'a Path,
    lib: &'a str,
    cases: usize,
    digest: &'a str,
}

impl Trial<'_> {
    fn run(&self, index: usize, source: &str) -> Result<(Status, usize)> {
        let dir = self.root.join(format!("trial-{index}"));
        fs::create_dir(&dir)?;
        let trial = harness::Scratch(dir);
        let dir = trial.path();
        crate::http::copy_tree(self.template, dir)?;
        // A read-only checkout still permits editing our own private copy.
        let port = dir.join("src/port.rs");
        fs::remove_file(&port)?;
        fs::write(port, source)?;
        ensure!(
            contract::fingerprint(dir, contract::FILES)? == self.digest,
            "trial recording changed"
        );
        let inputs = state::evidence_id(dir)?;
        if !build(dir, &self.root.join("target"), self.lib)? {
            return Ok((Status::Invalid, 0));
        }
        ensure!(
            state::evidence_id(dir)? == inputs,
            "build changed the trial inputs"
        );
        let opts = harness::DiffOptions {
            crate_dir: dir,
            module: None,
            node_args: &[],
            ignore_key_order: false,
            float_tolerance: None,
        };
        let diff = harness::settle_replay(&opts, harness::diff_exact(&opts)?, &[], None)?;
        ensure!(
            state::evidence_id(dir)? == inputs,
            "replay changed the trial inputs"
        );
        classify(diff, self.cases)
    }
}

/// With no variants, make at most `limit` deterministic edits. Explicit files
/// replace the complete port, one per trial. Never execute a variant until the
/// unmodified bridge has been rebuilt and passed the very same replay.
pub fn run(dir: &Path, limit: usize, variants: &[PathBuf]) -> Result<Report> {
    let dir = dir.canonicalize().context("locating the bridge")?;
    no_interrupted_recording(&dir)?;
    let manifest = Manifest::load(&dir)?;
    ensure!(
        manifest.kind == Kind::Napi && manifest.language == crate::lang::Lang::Ts,
        "mutate currently supports generated TypeScript/JavaScript N-API bridges"
    );
    ensure!(
        !manifest.exports.is_empty() || !manifest.classes.is_empty(),
        "bridge has no exports"
    );
    let port = state::port_version(&dir);
    let inputs = state::evidence_id(&dir)?;
    let sha256 = contract::fingerprint(&dir, contract::FILES)?;
    let scratch = stage::scratch(&dir)?;
    let root = scratch.path();
    let template = stage::prepare(&dir, root)?;
    let cases = verify(&template, &manifest, &sha256)?;
    let source = fs::read_to_string(template.join("src/port.rs")).context("reading src/port.rs")?;
    let changes = edits::plan(&source, limit, variants)?;
    let lib = manifest.lib_name();
    let loader = fs::read_to_string(template.join("index.cjs")).context("reading N-API loader")?;
    ensure!(
        loader.contains(&format!("require('./{lib}.node')")),
        "expected a generated N-API loader"
    );
    if !template.join("Cargo.lock").try_exists()? {
        let out = process::output(
            Command::new("cargo")
                .arg("generate-lockfile")
                .current_dir(&template),
            process::BUILD,
        )?;
        ensure!(
            out.success(),
            "could not resolve dependencies for the private mutation build"
        );
    }
    let template_inputs = state::evidence_id(&template)?;
    let trial = Trial {
        template: &template,
        root,
        lib: &lib,
        cases,
        digest: &sha256,
    };
    match trial.run(0, &source).context("mutation baseline failed")? {
        (Status::Surviving, _) => {}
        (Status::Invalid, _) => {
            bail!("mutation baseline did not compile. Fix the port before testing mutations")
        }
        (_, failures) => bail!(
            "mutation baseline differs on {failures} of {cases} calls. Fix the port before testing mutations"
        ),
    }

    let mut mutants = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (i, edit) in changes.into_iter().enumerate() {
        ensure!(!crate::mcp::cancelled(), "mutation testing was cancelled");
        let changed = edit.apply(&source);
        let hash = Sha256::digest(&changed);
        // Removing either inversion from !!flag would produce the same trial.
        if !seen.insert(hash) {
            continue;
        }
        let result = trial.run(i + 1, &changed);
        let (status, mismatches) = result
            .as_ref()
            .copied()
            .unwrap_or((Status::Inconclusive, 0));
        let detail = match status {
            Status::Detected => format!("detected by {mismatches} of {cases} calls"),
            Status::Surviving => "survived every recorded call".into(),
            Status::Invalid => "invalid, the changed code did not compile".into(),
            Status::Inconclusive => {
                // A driver's failure can contain arguments, file names and
                // arbitrary port output. Keep only the category in receipts.
                let error = result.err().map(|e| e.to_string()).unwrap_or_default();
                if error.contains(harness::DIFF_STOPPED) || error.contains("was stopped") {
                    "inconclusive, a command or case timed out".into()
                } else if error.contains("the port threw") {
                    "inconclusive, the port threw an error or panicked".into()
                } else if error.contains("Cargo") {
                    "inconclusive, could not verify a fresh Cargo build".into()
                } else {
                    "inconclusive, could not verify a complete replay".into()
                }
            }
        };
        mutants.push(Mutant {
            label: edit.label,
            sha256: hash.iter().map(|b| format!("{b:02x}")).collect(),
            status,
            detail,
            mismatches,
        });
    }

    no_interrupted_recording(&dir)?;
    ensure!(
        template_inputs == state::evidence_id(&template)?,
        "shared mutation inputs changed during the trials"
    );
    ensure!(
        port == state::port_version(&dir)
            && inputs == state::evidence_id(&dir)?
            && sha256 == contract::fingerprint(&dir, contract::FILES)?,
        "bridge or recording changed during mutation testing"
    );
    verify(&template, &manifest, &sha256)?;
    let count = |status| mutants.iter().filter(|m| m.status == status).count();
    let detected = count(Status::Detected);
    Ok(Report {
        schema: state::schema("mutate"),
        at: state::now(),
        port,
        inputs,
        sha256,
        cases,
        detected,
        surviving: count(Status::Surviving),
        invalid: count(Status::Invalid),
        inconclusive: count(Status::Inconclusive),
        passed: detected > 0 && detected == mutants.len(),
        mutants,
    })
}

#[cfg(test)]
mod tests;
