//! Each build starts from its own copy of the bridge, fixtures and sources.
//! Only the private Cargo target and copies of path dependencies are shared.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use toml_edit::{DocumentMut, Item};

use crate::harness::Scratch;

/// Create a new private directory without removing or reusing a colliding path.
pub(super) fn scratch(original: &Path) -> Result<Scratch> {
    let temp = std::env::temp_dir().canonicalize()?;
    ensure!(
        !temp.starts_with(original),
        "temporary directory lies inside the bridge"
    );
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let path = temp.join(format!(
        "rust-anything-mutate-{}-{stamp}",
        std::process::id()
    ));
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(&path)
        .context("creating private mutation directory")?;
    Ok(Scratch(path))
}

pub(super) fn prepare(original: &Path, root: &Path) -> Result<PathBuf> {
    let source = root.join("source");
    let mut copier = Copier {
        root,
        seen: BTreeMap::new(),
        files: 0,
        bytes: 0,
    };
    copier.package(original, &source)?;
    Ok(source)
}

struct Copier<'a> {
    root: &'a Path,
    seen: BTreeMap<PathBuf, PathBuf>,
    files: usize,
    bytes: u64,
}

impl Copier<'_> {
    fn package(&mut self, from: &Path, to: &Path) -> Result<()> {
        ensure!(self.seen.len() < 64, "too many local crates to stage");
        ensure!(
            !self.root.starts_with(from),
            "a path dependency contains the mutation workspace"
        );
        self.seen.insert(from.to_owned(), to.to_owned());
        self.copy(from, to, 0)?;
        let path = to.join("Cargo.toml");
        let text = fs::read_to_string(&path).context("reading copied Cargo.toml")?;
        let mut doc: DocumentMut = text.parse().context("parsing copied Cargo.toml")?;
        self.rebase(doc.as_item_mut(), from)?;
        let rebased = doc.to_string();
        if text != rebased {
            fs::remove_file(&path)?;
            fs::write(path, rebased)?;
        }
        Ok(())
    }

    // Both inline and full dependency tables, including target-specific ones.
    // Package files such as [lib].path are files, never crate directories.
    fn rebase(&mut self, item: &mut Item, from: &Path) -> Result<()> {
        let Some(table) = item.as_table_like_mut() else {
            return Ok(());
        };
        for (name, field) in table.iter_mut() {
            if name == "path"
                && let Some(path) = field.as_str()
            {
                let dependency = from.join(path);
                if dependency.is_file() {
                    ensure!(
                        dependency.canonicalize()?.starts_with(from),
                        "Cargo source paths must stay in their crate"
                    );
                    continue;
                }
                let dependency = dependency
                    .canonicalize()
                    .context("resolving local Cargo dependency")?;
                if !self.seen.contains_key(&dependency) {
                    let dest = self.root.join(format!("dep-{}", self.seen.len()));
                    self.package(&dependency, &dest)?;
                }
                let dest = self.seen[&dependency]
                    .to_str()
                    .context("non-UTF-8 temporary path")?;
                *field = toml_edit::value(dest);
            } else {
                self.rebase(field, from)?;
            }
        }
        Ok(())
    }

    fn copy(&mut self, from: &Path, to: &Path, depth: usize) -> Result<()> {
        ensure!(depth <= 64, "mutation input folders are nested too deeply");
        fs::create_dir(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let name = entry.file_name();
            let path = entry.path();
            let kind = entry.file_type()?;
            if matches!(
                name.to_str(),
                Some(".git" | ".rust-anything" | "node_modules")
            ) || (depth == 0
                && (name == "target" || path.extension().is_some_and(|e| e == "node")))
            {
                continue;
            }
            let dest = to.join(name);
            if kind.is_dir() {
                self.copy(&path, &dest, depth + 1)?;
            } else {
                ensure!(
                    kind.is_file(),
                    "mutation inputs must be regular files. Check for symlinks or special files"
                );
                self.files += 1;
                self.bytes = self.bytes.saturating_add(entry.metadata()?.len());
                ensure!(
                    self.files <= 20_000 && self.bytes <= 256 * 1024 * 1024,
                    "mutation workspace exceeds 20,000 files or 256 MiB"
                );
                fs::copy(path, dest)?;
            }
        }
        Ok(())
    }
}
