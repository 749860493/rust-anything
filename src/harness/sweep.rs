//! Time the public batch constructor and run method over the same cases as JS.
//! This is an experiment, never a row in the scalar bench used by go or gate.
use super::{BenchOptions, CASES, Kind, Manifest};
use crate::{bench, codegen, codegen_batch, contract, recording};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Serialize, Deserialize)]
pub struct Sample {
    pub original_ns: f64,
    pub batch_ns: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Row {
    pub size: usize,
    pub tail: usize,
    pub original_ns: f64,
    pub batch_ns: f64,
    pub speedup: f64,
    pub wins: usize,
    pub samples: Vec<Sample>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Timings {
    pub cases: usize,
    pub trials: usize,
    pub recommended_size: Option<usize>,
    pub rows: Vec<Row>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub schema: String,
    pub function: String,
    pub parameter: String,
    pub original_file: String,
    pub machine: bench::Machine,
    pub notes: Vec<String>,
    #[serde(flatten)]
    pub timings: Timings,
}

#[derive(Clone, Copy)]
pub enum Input {
    Cli,
    Mcp,
}

fn shell_function(name: &str) -> String {
    if name
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
    {
        name.to_owned()
    } else {
        format!("'{}'", name.replace('\'', r"'\''"))
    }
}

pub fn validate_function(function: &str, input: Input) -> Result<()> {
    let name = function
        .split_once(':')
        .map_or(function, |(name, _)| name)
        .trim();
    if name.is_empty() {
        anyhow::bail!(match input {
            Input::Cli => "--batch-sweep needs a non-empty function name",
            Input::Mcp => "`batch_sweep` must be a non-empty function name",
        });
    }
    if function.contains(':') {
        anyhow::bail!(match input {
            Input::Cli => format!(
                "batch sweep takes the function name alone; use --batch-sweep {}",
                shell_function(name)
            ),
            Input::Mcp => format!(
                "`batch_sweep` must be the function name alone; use \"batch_sweep\": {}",
                serde_json::to_string(name)?
            ),
        });
    }
    Ok(())
}

impl Report {
    pub fn lines(&self) -> Vec<String> {
        let t = &self.timings;
        let mut lines = bench::machine_lines(&self.machine);
        lines.extend(self.notes.iter().cloned());
        lines.push(format!("JavaScript baseline from {}", self.original_file));
        lines.push(format!(
            "{} over {} recorded calls, batching {}. Includes construction, packing and readback.",
            self.function, t.cases, self.parameter
        ));
        lines.push("size   tail   JS ns/item   batch ns/item   speedup   wins".into());
        for row in &t.rows {
            lines.push(format!(
                "{:>4}   {:>4}   {:>10.2}   {:>13.2}   {:>6.2}x   {}/{}",
                row.size, row.tail, row.original_ns, row.batch_ns, row.speedup, row.wins, t.trials
            ));
        }
        lines.push(match t.recommended_size {
            Some(size) => format!("Smallest sustained win among tested sizes: {size}."),
            None => {
                "No sustained win at the tested sizes. Keep the scalar JS path for this workload."
                    .to_owned()
            }
        });
        lines.push("A sustained win needs at least 4/5 faster trials and 1.05x median paired speedup at this size and every larger tested size.".into());
        lines
    }
}

fn sizes(list: Option<&str>) -> Result<Vec<usize>> {
    let mut sizes = Vec::new();
    if let Some(list) = list {
        for raw in list.split(',') {
            let n = raw
                .trim()
                .parse::<usize>()
                .context("batch sizes must be comma-separated positive integers")?;
            ensure!(
                n > 0 && sizes.len() < 16 && !sizes.contains(&n),
                "use at most 16 different positive batch sizes"
            );
            sizes.push(n);
        }
    }
    Ok(sizes)
}

pub fn run(
    opts: &BenchOptions,
    function: &str,
    list: Option<&str>,
    input: Input,
) -> Result<Report> {
    validate_function(function, input)?;
    let function = function.trim();
    let sizes = sizes(list)?;
    ensure!(
        (1..=10000).contains(&opts.min_ms),
        "use 1 to 10000 ms per size and side"
    );
    let dir = std::path::absolute(opts.crate_dir)?;
    let _lock = crate::fuzz::RecordingLock::take_recovered(&dir)?;
    let manifest = Manifest::load(&dir)?;
    ensure!(
        manifest.kind == Kind::Napi && manifest.language == crate::lang::Lang::Ts,
        "batch sweeps require a JS/TS N-API bridge"
    );
    let batch = manifest.batches.iter().find(|b| b.function == function)
        .with_context(|| format!("no generated batch for `{function}`. Add one with `rust-anything refresh {} --batch {function}:<parameter>` and rebuild", crate::app::cli_path(&dir)))?;
    let mut exports = manifest.exports.iter().filter(|f| f.name == function);
    let original = exports
        .next()
        .context("missing batch function in the manifest")?;
    ensure!(
        exports.next().is_none(),
        "ambiguous batch function in the manifest"
    );
    let addon = format!("{}.node", manifest.lib_name());
    let snapshot = || {
        // Node resolves symlinks before selecting a loader. A .node symlink
        // can lead to a .cjs file that implements the whole batch in JS.
        for name in ["index.cjs", addon.as_str()] {
            ensure!(
                dir.join(name).symlink_metadata().is_ok_and(|m| m.is_file()),
                "batch sweeps need a regular file for {name}. Run refresh and rebuild"
            );
        }
        let mut files = contract::FILES.to_vec();
        files.extend(["index.cjs", "src/port.rs", &addon]);
        contract::fingerprint(&dir, &files)
    };
    let before = snapshot()?;
    // A JS stand-in can reproduce every answer without loading the built addon.
    // Check the generated loader before timing and keep it in the input snapshot.
    let mut api = codegen::parse_port(&std::fs::read_to_string(dir.join("src/port.rs"))?);
    crate::bridge::match_export_names(&manifest, &mut api);
    let spec = codegen_batch::spec_with(batch, &api, false).map_err(anyhow::Error::msg)?;
    let (loader, expected) = crate::bridge::loader_file(&manifest, &api);
    let loader = dir.join(loader);
    ensure!(
        std::fs::read_to_string(&loader)
            .context("reading index.cjs")?
            .replace("\r\n", "\n")
            == expected,
        "batch sweeps require the generated index.cjs. Save any changes, then run `rust-anything refresh` and rebuild"
    );
    let (_, invalid) = super::check_recorded(&dir.join(CASES))?;
    if let Some(reason) = invalid {
        anyhow::bail!("{reason}");
    }
    let verified = recording::verify(
        &dir,
        &manifest,
        recording::VerifyOptions {
            runtime: true,
            ..Default::default()
        },
    );
    ensure!(verified.ok(), "{}", verified.refusal());
    ensure!(
        !verified.legacy && verified.cases > 0,
        "record the original with fingerprints before a batch sweep"
    );
    super::ensure_built(&dir, &manifest)?;
    ensure!(
        super::stale_build(&dir, &manifest)?.is_none(),
        "stale build. Run `rust-anything build` before timing"
    );
    let resolve = opts
        .resolve_from
        .map(|path| path.canonicalize())
        .transpose()?;
    let options = BenchOptions {
        crate_dir: &dir,
        resolve_from: resolve.as_deref(),
        ..*opts
    };
    let config = json!({
        "name": function, "item": spec.item, "class": spec.class,
        "arity": spec.f.params.len(), "sizes": sizes,
        "booleanBytes": spec.f.ret.trim() == "bool",
    });
    ensure!(
        verified.original_digests.is_some(),
        "could not verify the original source files"
    );
    let machine = bench::machine(Some(&manifest));
    let output = super::run_bench_js(
        &options,
        &manifest,
        Some(&dir.join("index.cjs")),
        false,
        Some(&config),
    )?;
    ensure!(
        snapshot()? == before
            && recording::original_digests(&dir, &manifest) == verified.original_digests
            && super::stale_build(&dir, &manifest)?.is_none(),
        "inputs changed or could not be verified during the sweep. Record and build again"
    );
    let timings: Timings = serde_json::from_str(&output)?;
    ensure!(
        !timings.rows.is_empty() && timings.cases > 0 && timings.trials == 5,
        "incomplete batch timings"
    );
    Ok(Report {
        schema: crate::state::schema("batch-sweep"),
        function: function.into(),
        parameter: batch.param.clone(),
        original_file: original.file.clone(),
        machine,
        notes: verified.notes,
        timings,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn custom_sizes_are_bounded_and_unique() {
        assert_eq!(super::sizes(Some("1, 5,10")).unwrap(), [1, 5, 10]);
        for bad in [
            "",
            "0",
            "1,2,1",
            "4.5",
            "-2",
            "1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17",
        ] {
            assert!(super::sizes(Some(bad)).is_err(), "{bad}");
        }
    }
}
