//! Offline CPU profiles exported by Pyroscope or another pprof producer.
//! Wire numbers follow https://github.com/google/pprof/blob/main/proto/profile.proto.
//! Decode only the tables needed for symbolized stacks. No remote symbol lookup.
use super::{Lang, Report, go_name, merge_samples, report};
use crate::walk::Canonical;
use anyhow::{Context, Result, bail, ensure};
use prost::Message;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Component, Path};

const LIMIT: u64 = 16 * 1024 * 1024;
const MAX_STACK: usize = 1024;

#[derive(Message)]
struct Profile {
    #[prost(message, repeated, tag = "1")]
    types: Vec<ValueType>,
    #[prost(message, repeated, tag = "2")]
    samples: Vec<Sample>,
    #[prost(message, repeated, tag = "4")]
    locations: Vec<Location>,
    #[prost(message, repeated, tag = "5")]
    functions: Vec<Function>,
    #[prost(string, repeated, tag = "6")]
    strings: Vec<String>,
    #[prost(int64, tag = "10")]
    duration_nanos: i64,
}

#[derive(Message)]
struct ValueType {
    #[prost(int64, tag = "1")]
    kind: i64,
    #[prost(int64, tag = "2")]
    unit: i64,
}

#[derive(Message)]
struct Sample {
    #[prost(uint64, repeated, tag = "1")]
    locations: Vec<u64>,
    #[prost(int64, repeated, tag = "2")]
    values: Vec<i64>,
}

#[derive(Message)]
struct Location {
    #[prost(uint64, tag = "1")]
    id: u64,
    #[prost(message, repeated, tag = "4")]
    lines: Vec<Line>,
}

#[derive(Message)]
struct Line {
    #[prost(uint64, tag = "1")]
    function: u64,
    #[prost(int64, tag = "2")]
    line: i64,
}

#[derive(Message)]
struct Function {
    #[prost(uint64, tag = "1")]
    id: u64,
    #[prost(int64, tag = "2")]
    name: i64,
    #[prost(int64, tag = "4")]
    filename: i64,
    #[prost(int64, tag = "5")]
    start: i64,
}

fn read(reader: impl Read) -> Result<Profile> {
    let mut bytes = Vec::new();
    reader.take(LIMIT + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= LIMIT, "pprof input exceeds 16 MiB");
    if bytes.starts_with(&[0x1f, 0x8b]) {
        let mut decoded = Vec::new();
        flate2::read::MultiGzDecoder::new(&bytes[..])
            .take(LIMIT + 1)
            .read_to_end(&mut decoded)?;
        ensure!(
            decoded.len() as u64 <= LIMIT,
            "pprof exceeds 16 MiB after decompression"
        );
        bytes = decoded;
    }
    // A repeated empty message takes just two bytes on the wire but allocates
    // an entire struct in the decoded table. Count rows before allocating.
    let mut buf = bytes.as_slice();
    let mut rows = 0;
    while !buf.is_empty() {
        let (tag, wire) = prost::encoding::decode_key(&mut buf)?;
        rows += 1;
        ensure!(rows <= 500_000, "too many pprof rows");
        prost::encoding::skip_field(wire, tag, &mut buf, Default::default())?;
    }
    Profile::decode(&bytes[..]).context("decoding pprof protobuf")
}

// Do not guess by basename. Mapping /app/src/a.go to a checkout requires an
// explicit /app prefix. Unmatched frames still contribute to total sample time.
fn local(root: &Path, file: &str, prefix: Option<&Path>, lang: Lang) -> Option<String> {
    let clean = file.replace('\\', "/");
    let path = Path::new(&clean);
    let normalized = prefix.map(|base| base.to_string_lossy().replace('\\', "/"));
    let relative = match normalized.as_deref() {
        Some(base) => path.strip_prefix(base).ok()?,
        None => path.strip_prefix(root).unwrap_or(path),
    };
    if relative
        .components()
        .any(|part| !matches!(part, Component::Normal(_) | Component::CurDir))
        || !lang.extensions().contains(&relative.extension()?.to_str()?)
    {
        return None;
    }
    let target = root.join(relative).canonical().ok()?;
    if !target.is_file()
        || !target.starts_with(root)
        || !lang.extensions().contains(&target.extension()?.to_str()?)
    {
        return None;
    }
    let key = target.strip_prefix(root).ok()?.to_str()?.replace('\\', "/");
    if key.split('/').any(|p| {
        matches!(
            p,
            "node_modules"
                | "site-packages"
                | "dist-packages"
                | ".venv"
                | "venv"
                | "vendor"
                | "gems"
        )
    }) {
        return None;
    }
    super::relative(root, &key)
}

fn imported(root: &Path, p: Profile, lang: Lang, prefix: Option<&Path>) -> Result<Report> {
    ensure!(
        p.strings.first().is_some_and(String::is_empty),
        "invalid pprof string table"
    );
    let string = |i: i64| -> Result<&str> {
        p.strings
            .get(usize::try_from(i)?)
            .map(String::as_str)
            .context("invalid pprof string index")
    };
    let mut cpu = None;
    for (index, ty) in p.types.iter().enumerate() {
        if string(ty.kind)? == "cpu" && string(ty.unit)? == "nanoseconds" {
            ensure!(cpu.replace(index).is_none(), "ambiguous CPU sample columns");
        }
    }
    let cpu = cpu.context("expected a pprof CPU profile with cpu/nanoseconds samples")?;
    // Byte limits alone do not bound the expansion of repeated references to
    // long symbols or inlined stacks in a compact profile.
    let mut remaining = 128 * 1024 * 1024usize;
    let mut symbols = HashMap::new();
    let mut files = HashMap::new();
    for func in &p.functions {
        ensure!(
            func.id != 0 && !symbols.contains_key(&func.id),
            "invalid or duplicate pprof function id"
        );
        let name = string(func.name)?;
        let filename = string(func.filename)?;
        remaining = remaining
            .checked_sub(name.len() + filename.len() + 64)
            .context("pprof symbol table too large")?;
        ensure!(
            name.len() <= 16384 && filename.len() <= 4096 && !name.contains(['\r', '\n', '\0']),
            "invalid pprof symbol or path"
        );
        let file = files
            .entry(func.filename)
            .or_insert_with(|| local(root, filename, prefix, lang));
        let frame = file.as_ref().filter(|_| !name.is_empty()).map(|file| {
            let name = if lang == Lang::Go {
                go_name(name)
            } else {
                name.to_owned()
            };
            (
                file.clone(),
                name,
                u32::try_from(func.start).unwrap_or_default(),
            )
        });
        symbols.insert(func.id, frame);
    }
    // One sampled PC is not a function definition. If the producer omits
    // start_line, group the function's PCs at its earliest known line.
    let mut first = HashMap::<u64, u32>::new();
    let mut locations = HashMap::new();
    for location in &p.locations {
        for line in &location.lines {
            if let Ok(at) = u32::try_from(line.line)
                && at != 0
            {
                first
                    .entry(line.function)
                    .and_modify(|n| *n = (*n).min(at))
                    .or_insert(at);
            }
        }
        ensure!(
            location.id != 0 && locations.insert(location.id, &location.lines).is_none(),
            "invalid or duplicate pprof location id"
        );
    }
    let mut functions = HashMap::new();
    let mut total = 0.0;
    let mut matched = false;
    for sample in p.samples {
        ensure!(
            sample.values.len() == p.types.len(),
            "wrong number of pprof sample values"
        );
        let ns = sample.values[cpu];
        ensure!(ns >= 0, "negative CPU samples cannot be ranked");
        if ns == 0 {
            continue;
        }
        let ms = ns as f64 / 1_000_000.0;
        total += ms;
        let mut stack = Vec::new();
        // pprof puts the leaf and the innermost inlined frame first. Keep
        // unresolved leaves so callers don't inherit time spent in libraries.
        for id in sample.locations {
            let lines = locations.get(&id).context("unknown pprof location")?;
            ensure!(
                stack.len() + lines.len().max(1) <= MAX_STACK,
                "pprof stack exceeds {MAX_STACK} frames"
            );
            if lines.is_empty() {
                stack.push(None);
            }
            for line in *lines {
                let symbol = symbols
                    .get(&line.function)
                    .context("unknown pprof function")?;
                let size = symbol
                    .as_ref()
                    .map_or(0, |(file, name, _)| file.len() + name.len());
                remaining = remaining
                    .checked_sub(64 + size)
                    .context("expanded pprof stacks too large")?;
                let mut frame = symbol.clone();
                if let Some((_, _, at)) = &mut frame {
                    matched = true;
                    if *at == 0 {
                        *at = first.get(&line.function).copied().unwrap_or_default();
                    }
                }
                stack.push(frame);
            }
        }
        stack.reverse();
        merge_samples(&[(stack, ms)], &mut functions);
    }
    ensure!(total > 0.0, "pprof contains no positive CPU samples");
    if !matched {
        bail!(
            "no sampled functions matched files in this repository. Check --lang and --strip-prefix and export a symbolized CPU profile"
        );
    }
    let mut result = report(root, lang, &[], functions, 0.0, total);
    result.pprof = Some(super::PprofInfo {
        duration_ms: (p.duration_nanos > 0).then_some(p.duration_nanos as f64 / 1_000_000.0),
        sample_type: "cpu/nanoseconds",
    });
    Ok(result)
}

/// Read a local CPU profile without executing a workload or contacting the producer.
pub fn import(
    root: &Path,
    path: &Path,
    lang: Option<Lang>,
    prefix: Option<&Path>,
) -> Result<Report> {
    let root = crate::walk::resolve_workload_root(root, "profile")?;
    let lang = lang.unwrap_or_else(|| Lang::detect(&root));
    let profile = if path == Path::new("-") {
        read(std::io::stdin().lock())?
    } else {
        read(std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?)?
    };
    imported(&root, profile, lang, prefix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn fixture() -> Profile {
        Profile {
            types: vec![
                ValueType { kind: 1, unit: 2 },
                ValueType { kind: 3, unit: 4 },
            ],
            strings: [
                "",
                "samples",
                "count",
                "cpu",
                "nanoseconds",
                "run",
                "step",
                "/app/calc.py",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            functions: vec![
                Function {
                    id: 1,
                    name: 5,
                    filename: 7,
                    start: 1,
                },
                Function {
                    id: 2,
                    name: 6,
                    filename: 7,
                    start: 3,
                },
            ],
            locations: vec![
                Location {
                    id: 1,
                    lines: vec![
                        Line {
                            function: 2,
                            line: 4,
                        },
                        Line {
                            function: 1,
                            line: 2,
                        },
                    ],
                },
                Location {
                    id: 2,
                    lines: vec![],
                },
            ],
            samples: vec![
                Sample {
                    locations: vec![1],
                    values: vec![200, 3_000_000],
                },
                Sample {
                    locations: vec![2, 1],
                    values: vec![400, 1_000_000],
                },
                Sample {
                    locations: vec![2],
                    values: vec![10, 1_000_000],
                },
            ],
            duration_nanos: 9_000_000,
        }
    }

    fn analyze(p: Profile, prefix: &str) -> Result<Report> {
        let temp = super::super::work_dir()?;
        let root = temp.path().canonical()?;
        std::fs::write(
            root.join("calc.py"),
            "def run(x):\n    return step(x)\ndef step(x):\n    return x + 1\n",
        )?;
        imported(&root, p, Lang::Python, Some(Path::new(prefix)))
    }

    #[test]
    fn gzip_and_raw_cpu_profiles_agree_on_times_and_inlined_callers() {
        let raw = fixture().encode_to_vec();
        let mut gzip = flate2::write::GzEncoder::new(vec![], flate2::Compression::fast());
        gzip.write_all(&raw).unwrap();
        let compressed = gzip.finish().unwrap();
        let input = read(&raw[..]).unwrap();
        let temp = super::super::work_dir().unwrap();
        let root = temp.path().canonical().unwrap();
        std::fs::write(
            root.join("calc.py"),
            "def run(x):\n    return step(x)\ndef step(x):\n    return x + 1\n",
        )
        .unwrap();
        let import =
            |profile| imported(&root, profile, Lang::Python, Some(Path::new("/app"))).unwrap();
        let a = import(input);
        let b = import(read(&compressed[..]).unwrap());
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
        assert_eq!((a.total_ms, a.repo_pct), (5., 60.));
        assert_eq!(a.pprof.as_ref().unwrap().duration_ms, Some(9.));
        let step = &a.hot[0];
        assert_eq!(
            (step.name.as_str(), step.line, step.total_ms, step.self_ms),
            ("step", 3, 4., 3.)
        );
        assert_eq!(step.callers[0].name, "run");
        assert!(!super::super::markdown(&a).contains("cProfile"));
        assert!(read(&compressed[..compressed.len() - 1]).is_err());
    }

    #[test]
    fn map_windows_paths_and_merge_pcs_without_start_line() {
        let mut p = fixture();
        p.strings[7] = r"C:\app\calc.py".into();
        p.functions[1].start = 0;
        p.locations.push(Location {
            id: 3,
            lines: vec![Line {
                function: 2,
                line: 9,
            }],
        });
        p.samples.push(Sample {
            locations: vec![3],
            values: vec![1, 2_000_000],
        });
        let result = analyze(p, r"C:\app").unwrap();
        let rows: Vec<_> = result.hot.iter().filter(|row| row.name == "step").collect();
        assert_eq!(rows.len(), 1);
        assert_eq!((rows[0].line, rows[0].total_ms), (4, 6.));
    }

    #[test]
    fn omit_installed_libraries_and_reject_excess_rows_and_bytes() {
        let temp = super::super::work_dir().unwrap();
        let root = temp.path().canonical().unwrap();
        std::fs::create_dir(root.join("vendor")).unwrap();
        std::fs::write(root.join("vendor/local.py"), "").unwrap();
        assert!(local(&root, "vendor/local.py", None, Lang::Python).is_none());
        assert!(
            read(std::io::repeat(0))
                .unwrap_err()
                .to_string()
                .contains("16 MiB")
        );
        let rows = [0x12u8, 0].repeat(500_001);
        assert!(
            read(&rows[..])
                .unwrap_err()
                .to_string()
                .contains("too many")
        );
    }

    #[test]
    fn reject_unmatched_ambiguous_and_inconsistent_profiles() {
        assert!(analyze(fixture(), "/apps").is_err());
        let mut p = fixture();
        p.strings[7] = "/app/../calc.py".into();
        assert!(analyze(p, "/app").is_err());
        let mut p = fixture();
        p.strings[3] = "alloc_space".into();
        assert!(analyze(p, "/app").is_err());
        let mut p = fixture();
        p.types[0] = ValueType { kind: 3, unit: 4 };
        assert!(analyze(p, "/app").is_err());
        let mut p = fixture();
        p.samples[0].values.pop();
        assert!(analyze(p, "/app").is_err());
        let mut p = fixture();
        p.samples[0].locations.push(13);
        assert!(analyze(p, "/app").is_err());
        let mut p = fixture();
        p.samples[0].values[1] = -1;
        assert!(analyze(p, "/app").is_err());
    }
}
