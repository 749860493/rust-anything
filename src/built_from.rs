//! Which sources the built library came from, by content.
//!
//! Cargo and the age check in `harness` compare modification times, so a source put in place with
//! an older date (`mv port.rs.bak port.rs`, `cp -p`, `tar x`, a restored backup) looks built
//! already. `build` therefore hashes what the crate is built from. When that is not what the last
//! build compiled, the crate's earlier builds are dropped from the target folder first, so Cargo
//! has to compile what is there now. Afterwards it writes `.rust-anything/built-from.json`: the
//! hashes of the sources and of the installed library. A replay runs only when both still hold.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::bridge::{Kind, Manifest};
use crate::{cache, contract, gate, harness, state};

pub(crate) const FILE: &str = ".rust-anything/built-from.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Seal {
    schema: String,
    sources_sha256: String,
    /// Apart from the sources: Cargo writes the file during a first build, and compares its
    /// content itself.
    lockfile_sha256: Option<String>,
    target: PathBuf,
    /// When the crate's earlier builds were dropped, in seconds. A library linked before that
    /// was not compiled from these sources.
    forgotten_at: u64,
    /// `None` until a build has finished.
    library_sha256: Option<String>,
}

/// What the crate is built from right now.
struct Inputs {
    sources_sha256: String,
    lockfile_sha256: Option<String>,
    packages: Vec<String>,
}

impl Inputs {
    fn of(crate_dir: &Path) -> Result<Inputs> {
        let dir = crate_dir.canonicalize()?;
        let mut files = harness::build_inputs(&dir)?;
        let lockfile = gate::cargo_lockfile(&dir)?;
        files.retain(|file| file != &lockfile);
        files.sort();
        files.dedup();
        let names = files
            .iter()
            .map(|file| {
                file.strip_prefix(&dir)
                    .unwrap_or(file)
                    .to_str()
                    .context("a source path is not UTF-8")
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Inputs {
            sources_sha256: contract::fingerprint(&dir, &names)?,
            lockfile_sha256: lockfile
                .try_exists()?
                .then(|| digest(&lockfile))
                .transpose()?,
            packages: files.iter().filter_map(|file| package(file)).collect(),
        })
    }
}

fn package(file: &Path) -> Option<String> {
    if file.file_name()? != "Cargo.toml" {
        return None;
    }
    let doc: toml_edit::DocumentMut = std::fs::read_to_string(file).ok()?.parse().ok()?;
    Some(doc.get("package")?.get("name")?.as_str()?.to_string())
}

fn digest(file: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    contract::hash_file(file, &mut hash, None)?;
    Ok(crate::verifier::hex(&hash.finalize()))
}

fn seconds(at: SystemTime) -> u64 {
    at.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn load(crate_dir: &Path) -> Option<Seal> {
    state::load::<Seal>(crate_dir, FILE).filter(|seal| seal.schema == state::schema("built-from"))
}

fn save(crate_dir: &Path, seal: &Seal) -> Result<()> {
    ensure!(
        state::save_result(crate_dir, FILE, seal),
        "could not record what the library is built from"
    );
    Ok(())
}

fn discard(crate_dir: &Path) -> Result<()> {
    match std::fs::remove_file(crate_dir.join(FILE)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e).context("removing the seal"),
        _ => Ok(()),
    }
}

fn forget(crate_dir: &Path, inputs: &Inputs) -> Result<Seal> {
    let target = cache::target_for(crate_dir)?;
    let forgotten_at = seconds(SystemTime::now());
    cache::forget(&target, &inputs.packages)?;
    let seal = Seal {
        schema: state::schema("built-from"),
        sources_sha256: inputs.sources_sha256.clone(),
        lockfile_sha256: inputs.lockfile_sha256.clone(),
        target: target.dir,
        forgotten_at,
        library_sha256: None,
    };
    save(crate_dir, &seal)?;
    Ok(seal)
}

/// Makes Cargo compile the sources as they are now, in every profile, when they are not the ones
/// it compiled last.
pub(crate) fn before_build(crate_dir: &Path) -> Result<()> {
    prepare(crate_dir).map(drop)
}

/// `None` when the inputs cannot be listed: the build may go on, and leaves a library no replay
/// accepts.
fn prepare(crate_dir: &Path) -> Result<Option<Seal>> {
    let Ok(inputs) = Inputs::of(crate_dir) else {
        discard(crate_dir)?;
        return Ok(None);
    };
    let target = cache::target_for(crate_dir)?.dir;
    if let Some(seal) = load(crate_dir)
        && seal.sources_sha256 == inputs.sources_sha256
        && seal.target == target
    {
        return Ok(Some(seal));
    }
    forget(crate_dir, &inputs).map(Some)
}

/// Runs `build` on the crate's current sources and records what the library came from.
pub(crate) fn build(
    crate_dir: &Path,
    manifest: &Manifest,
    build: impl Fn() -> Result<PathBuf>,
) -> Result<PathBuf> {
    let Some(mut seal) = prepare(crate_dir)? else {
        return build();
    };
    let mut path = build()?;
    let built = |seal: &Seal| -> Result<Option<String>> {
        let library = harness::replay_artifact(crate_dir, manifest)
            .context("the build left no library to load")?;
        let digest = digest(&library)?;
        Ok(seal
            .library_sha256
            .as_ref()
            .is_none_or(|last| *last == digest)
            .then_some(digest))
    };
    let library = match built(&seal)? {
        Some(library) => library,
        None => {
            seal = forget(crate_dir, &Inputs::of(crate_dir)?)?;
            path = build()?;
            built(&seal)?.context("the build left no library to load")?
        }
    };
    let now = Inputs::of(crate_dir)?;
    if now.sources_sha256 != seal.sources_sha256 {
        discard(crate_dir)?;
        bail!(
            "the crate's sources changed while cargo was building; run `rust-anything build {}` again",
            crate::app::cli_path(crate_dir)
        );
    }
    let linked = linked_library(&seal.target, manifest)?;
    if seconds(linked.metadata()?.modified()?) < seal.forgotten_at {
        discard(crate_dir)?;
        bail!(
            "cargo kept {} from before the crate's sources changed; remove it and run \
             `rust-anything build {}` again",
            linked.display(),
            crate::app::cli_path(crate_dir)
        );
    }
    save(
        crate_dir,
        &Seal {
            lockfile_sha256: now.lockfile_sha256,
            library_sha256: Some(library),
            ..seal
        },
    )?;
    Ok(path)
}

fn linked_library(target: &Path, manifest: &Manifest) -> Result<PathBuf> {
    let lib = manifest.lib_name();
    let (folder, names) = if manifest.kind == Kind::Wasm {
        (
            target.join("wasm32-unknown-unknown/release"),
            vec![format!("{lib}.wasm")],
        )
    } else {
        (
            target.join("release"),
            vec![
                format!("lib{lib}.so"),
                format!("lib{lib}.dylib"),
                format!("{lib}.dll"),
            ],
        )
    };
    names
        .iter()
        .map(|name| folder.join(name))
        .find(|path| path.is_file())
        .with_context(|| format!("no library for `{lib}` in {}", folder.display()))
}

/// Refuses a library that is not recorded as built from the sources as they are now.
pub(crate) fn require_current(crate_dir: &Path, manifest: &Manifest) -> Result<()> {
    let Some(library) =
        harness::replay_artifact(crate_dir, manifest).filter(|library| library.is_file())
    else {
        return Ok(());
    };
    let why = match load(crate_dir) {
        Some(Seal {
            sources_sha256,
            lockfile_sha256,
            library_sha256: Some(sealed),
            ..
        }) => {
            if sealed != digest(&library)? {
                "is not the library the last build installed"
            } else {
                let now =
                    Inputs::of(crate_dir).context("cannot read what the library is built from")?;
                if now.sources_sha256 == sources_sha256 && now.lockfile_sha256 == lockfile_sha256 {
                    return Ok(());
                }
                "was built from other contents than the crate's sources have now"
            }
        }
        _ => "has no record of the sources it was built from",
    };
    bail!(
        "{} {why}, so this would not test the current port; run `rust-anything build {}` first",
        library.display(),
        crate::app::cli_path(crate_dir)
    )
}

/// Records the library in place as built from the sources as they are now, for a caller that
/// compiled it itself: a mutation trial, or a test that uses a stand-in for the library.
pub fn record(crate_dir: &Path) -> Result<()> {
    let manifest = Manifest::load(crate_dir)?;
    let library = harness::replay_artifact(crate_dir, &manifest).context("no library to record")?;
    let inputs = Inputs::of(crate_dir)?;
    save(
        crate_dir,
        &Seal {
            schema: state::schema("built-from"),
            sources_sha256: inputs.sources_sha256,
            lockfile_sha256: inputs.lockfile_sha256,
            target: PathBuf::new(),
            forgotten_at: seconds(SystemTime::now()),
            library_sha256: Some(digest(&library)?),
        },
    )
}
