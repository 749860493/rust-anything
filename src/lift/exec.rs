//! Ask Clippy which calls resolve to process APIs, after rustc has selected
//! targets, expanded macros and resolved methods. Source syntax is used only to
//! recover literal arguments at the reported spans, never to infer a binding.
use anyhow::{Context, Result, bail, ensure};
use proc_macro2::{TokenStream, TokenTree};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Command;
use syn::Expr;
use syn::parse::Parser;
use syn::spanned::Spanned;
use syn::visit::Visit;

const CONFIG: &str = r#"disallowed-methods = [
    { path = "std::process::Command::new", reason = "lift-command" },
    { path = "std::os::unix::process::CommandExt::exec", reason = "lift-exec" },
    { path = "std::process::Command::arg", reason = "lift-builder" },
    { path = "std::process::Command::args", reason = "lift-builder" },
    { path = "std::process::Command::env", reason = "lift-builder" },
    { path = "std::process::Command::envs", reason = "lift-builder" },
    { path = "std::process::Command::env_remove", reason = "lift-builder" },
    { path = "std::process::Command::env_clear", reason = "lift-builder" },
    { path = "std::process::Command::current_dir", reason = "lift-builder" },
    { path = "std::process::Command::stdin", reason = "lift-builder" },
    { path = "std::process::Command::stdout", reason = "lift-builder" },
    { path = "std::process::Command::stderr", reason = "lift-builder" },
]
"#;

pub(super) type Spawns = BTreeSet<(PathBuf, usize, Option<String>)>;

type Features = BTreeSet<String>;

/// Cargo can build a path dependency more than once (e.g. build vs normal
/// dependency). Keep the actual sets separate: a union can hide negative cfgs.
#[derive(Default)]
pub(super) struct HostGraph {
    dependencies: BTreeMap<PathBuf, BTreeSet<Features>>,
    conditions: Conditions,
}

impl HostGraph {
    pub(super) fn check_conditions(&self) -> Result<()> {
        self.conditions.finish()
    }

    pub(super) fn unscanned(self) -> impl Iterator<Item = PathBuf> {
        self.dependencies.into_keys()
    }

    pub(super) fn scan(&mut self, dir: &Path, target: &Path, app: bool) -> Result<Spawns> {
        let manifest = dir.join("Cargo.toml").canonicalize()?;
        let scratch = crate::app::temp_dir("lift-clippy")?;
        let result = (|| {
            std::fs::write(scratch.join("clippy.toml"), CONFIG)?;
            let mut probe = Probe {
                manifest: &manifest,
                target,
                scratch: &scratch,
            };
            let mut spawns = Spawns::new();
            let defaults = probe.run(None, app, self, &mut spawns)?;
            if let Some(variants) = self.dependencies.remove(&manifest) {
                for features in variants.difference(&defaults) {
                    let observed = probe.run(Some(features), false, self, &mut spawns)?;
                    ensure!(
                        observed.contains(features),
                        "could not reproduce app dependency features {features:?}"
                    );
                }
            }
            Ok(spawns)
        })();
        let _ = std::fs::remove_dir_all(scratch);
        result
    }
}

struct Probe<'a> {
    manifest: &'a Path,
    target: &'a Path,
    scratch: &'a Path,
}

impl Probe<'_> {
    fn run(
        &mut self,
        features: Option<&Features>,
        app: bool,
        graph: &mut HostGraph,
        spawns: &mut Spawns,
    ) -> Result<BTreeSet<Features>> {
        let scratch = self.scratch;
        let dir = self
            .manifest
            .parent()
            .context("missing package directory")?;
        let report = scratch.join("messages.jsonl");
        let errors = scratch.join("stderr");
        // Cargo's default targets include both lib and bins, but not test harnesses.
        // Keep this probe separate from the normal, project-configured -D warnings
        // gate. Force diagnostics even under a source-level allow attribute.
        let mut cmd = Command::new("cargo");
        cmd.args([
            "clippy",
            "--quiet",
            "--no-deps",
            "--message-format=json",
            "--manifest-path",
        ])
        .arg(self.manifest);
        if let Some(features) = features {
            cmd.args(["--lib", "--no-default-features"]);
            for feature in features {
                cmd.arg("--features").arg(feature);
            }
        }
        cmd.args(["--", "--force-warn", "clippy::disallowed_methods"])
            .env("CLIPPY_CONF_DIR", scratch)
            .env("CARGO_TARGET_DIR", self.target)
            // The usual tail capture could drop the first finding in a large crate.
            .stdout(File::create(&report)?)
            .stderr(File::create(&errors)?);
        let status = crate::process::status(&mut cmd, crate::process::BUILD)?;
        let mut files = BTreeMap::<PathBuf, BTreeMap<_, Sites>>::new();
        let mut inputs = BTreeSet::new();
        let mut observed = BTreeSet::new();
        let mut workspace = None;
        let mut complete = false;
        for line in BufReader::new(File::open(report)?).lines() {
            let mut event: Value =
                serde_json::from_str(&line?).context("invalid Cargo diagnostic")?;
            if event["reason"] == "build-finished" {
                complete = event["success"] == true;
                continue;
            }
            if event["reason"] == "compiler-artifact"
                && event["package_id"]
                    .as_str()
                    .is_some_and(|id| id.starts_with("path+"))
            {
                let path = Path::new(
                    event["manifest_path"]
                        .as_str()
                        .context("missing artifact manifest")?,
                )
                .canonicalize()?;
                if path == self.manifest {
                    let root = workspace_root(self.manifest, &mut workspace)?;
                    compiled_inputs(&event, root, &mut inputs)?;
                }
                if matches!(
                    event["target"]["kind"][0].as_str(),
                    Some("custom-build" | "bin")
                ) {
                    continue;
                }
                let enabled: Features = serde_json::from_value(event["features"].take())?;
                if path == self.manifest {
                    observed.insert(enabled);
                } else if app {
                    graph.dependencies.entry(path).or_default().insert(enabled);
                }
                continue;
            }
            if event["reason"] != "compiler-message" {
                continue;
            }
            let msg = &event["message"];
            if msg["level"] == "error" {
                bail!("{}", msg["message"].as_str().unwrap_or("compiler error"));
            }
            if msg["code"]["code"] != "clippy::disallowed_methods" {
                continue;
            }
            let kind = msg["children"]
                .as_array()
                .and_then(|notes| {
                    notes
                        .iter()
                        .find_map(|note| match note["message"].as_str()? {
                            "lift-command" => Some(Kind::New),
                            "lift-exec" => Some(Kind::Exec),
                            "lift-builder" => Some(Kind::Builder),
                            _ => None,
                        })
                })
                .context("unrecognized process diagnostic")?;
            let span = msg["spans"]
                .as_array()
                .and_then(|spans| spans.iter().find(|s| s["is_primary"] == true))
                .context("process diagnostic missing its primary span")?;
            let path = Path::new(span["file_name"].as_str().context("missing source path")?);
            let path = workspace_root(self.manifest, &mut workspace)?
                .join(path)
                .canonicalize()?;
            let target = &event["target"];
            let identity = (
                target["kind"][0]
                    .as_str()
                    .context("missing target kind")?
                    .to_owned(),
                target["name"]
                    .as_str()
                    .context("missing target name")?
                    .to_owned(),
                span["expansion"].to_string(),
            );
            let end = span["byte_end"].as_u64().context("missing byte offset")? as usize;
            let line = span["line_start"].as_u64().context("missing source line")? as usize;
            files
                .entry(path)
                .or_default()
                .entry(identity)
                .or_default()
                .insert(end, (line, kind));
        }
        ensure!(
            status.success() && complete,
            "cargo clippy did not complete: {}",
            std::fs::read_to_string(errors)?.trim()
        );
        inputs.extend(files.keys().cloned());
        for path in inputs {
            let bytes =
                std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
            // include_bytes! can also add binary data to dep-info.
            let Ok(source) = std::str::from_utf8(&bytes) else {
                continue;
            };
            let groups = files.remove(&path);
            if groups.is_none()
                && !source.contains("clippy")
                && !source.contains("cfg")
                && !source.contains('$')
            {
                continue;
            }
            // Rustc reports offsets in the original bytes, including the BOM
            // and shebang. Blank them rather than shifting every later span.
            let body = source.strip_prefix('\u{feff}').unwrap_or(source);
            let skip = if let Some(rest) = body.strip_prefix("#!")
                && !rest.trim_start().starts_with('[')
            {
                source.find('\n').unwrap_or(source.len())
            } else {
                source.len() - body.len()
            };
            let mut bytes = bytes;
            bytes[..skip].fill(b' ');
            let source = std::str::from_utf8(&bytes)?;
            let path = path.strip_prefix(dir).unwrap_or(&path);
            // Dep-info also lists include_str! and include_bytes! data. A
            // non-Rust asset need not lex, but an include!d expression does.
            let tokens = match source.parse::<TokenStream>() {
                Ok(tokens) => tokens,
                Err(_) if groups.is_none() => continue,
                Err(_) => bail!("cannot inspect {}", path.display()),
            };
            if groups.is_none()
                && path.extension().is_none_or(|e| e != "rs")
                && syn::Block::parse_within.parse2(tokens.clone()).is_err()
                && syn::parse2::<syn::File>(tokens.clone()).is_err()
            {
                continue;
            }
            graph.conditions.inspect(tokens.clone(), path)?;
            if let Some(groups) = groups {
                let syntax = Syntax::parse(tokens);
                for sites in groups.values() {
                    syntax.classify(path, sites, spawns);
                }
            }
        }
        Ok(observed)
    }
}

fn workspace_root<'a>(manifest: &Path, workspace: &'a mut Option<PathBuf>) -> Result<&'a Path> {
    if workspace.is_none() {
        let output = crate::process::output(
            Command::new("cargo")
                .args([
                    "locate-project",
                    "--workspace",
                    "--message-format",
                    "plain",
                    "--manifest-path",
                ])
                .arg(manifest),
            crate::process::BUILD,
        )?;
        ensure!(output.status.success(), "cannot locate Cargo workspace");
        let root = PathBuf::from(std::str::from_utf8(&output.stdout)?.trim_end());
        *workspace = root.parent().map(Path::to_owned);
    }
    workspace.as_deref().context("missing workspace root")
}

// Rustc emits a phony rule for each input, including #[path] modules and
// include! files outside src/. Use the exact artifact, never stale siblings.
fn compiled_inputs(event: &Value, workspace: &Path, inputs: &mut BTreeSet<PathBuf>) -> Result<()> {
    let artifact = Path::new(
        event["filenames"][0]
            .as_str()
            .context("missing artifact path")?,
    );
    let parent = artifact.parent().context("missing artifact directory")?;
    let info = if event["target"]["kind"][0] == "custom-build" {
        // The executable is an un-hashed hardlink in its own hashed directory.
        let hash = parent
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| s.rsplit_once('-'))
            .context("missing build hash")?
            .1;
        let name = event["target"]["name"]
            .as_str()
            .context("missing build name")?
            .replace('-', "_");
        parent.join(format!("{name}-{hash}.d"))
    } else {
        let stem = artifact
            .file_stem()
            .and_then(|s| s.to_str())
            .context("missing artifact stem")?;
        // Cargo normally prefixes even bin metadata with `lib`. Match the
        // target name so that the name's own `lib` is never stripped.
        let name = event["target"]["name"]
            .as_str()
            .context("missing target name")?
            .replace('-', "_");
        let stem = stem
            .strip_prefix("lib")
            .filter(|s| s.starts_with(&name))
            .unwrap_or(stem);
        parent.join(format!("{stem}.d"))
    };
    let text = std::fs::read_to_string(&info)
        .with_context(|| format!("reading compiler inputs {}", info.display()))?;
    let root = Path::new(
        event["target"]["src_path"]
            .as_str()
            .context("missing target source")?,
    )
    .canonicalize()?;
    let mut found = false;
    for name in text.lines().filter_map(|s| s.strip_suffix(':')) {
        if name.starts_with("# ") {
            continue;
        }
        let path = workspace.join(name.replace("\\ ", " "));
        if matches!(
            path.file_name().and_then(|n| n.to_str()),
            Some("Cargo.toml" | "clippy.toml" | ".clippy.toml")
        ) {
            continue;
        }
        let path = path
            .canonicalize()
            .with_context(|| format!("resolving compiler input {}", path.display()))?;
        found |= path == root;
        inputs.insert(path);
    }
    ensure!(found, "missing compiler inputs for {}", root.display());
    Ok(())
}

// Clippy adds --cfg clippy. Inspect predicates, not comments, strings or
// namespaced lint names. A macro parameter can come from another source file.
#[derive(Default)]
struct Conditions {
    parameter: Option<PathBuf>,
    clippy: bool,
}

impl Conditions {
    fn inspect(&mut self, tokens: TokenStream, path: &Path) -> Result<()> {
        use syn::ext::IdentExt;
        let mut tokens = tokens.into_iter().peekable();
        while let Some(token) = tokens.next() {
            match token {
                TokenTree::Punct(p) if p.as_char() == '#' => {
                    if matches!(tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == '!') {
                        tokens.next();
                    }
                    if let Some(TokenTree::Group(g)) = tokens.peek()
                        && g.delimiter() == proc_macro2::Delimiter::Bracket
                    {
                        self.attribute(g.stream(), path)?;
                        tokens.next();
                    }
                }
                TokenTree::Ident(i) => {
                    let name = i.unraw();
                    self.clippy |= name == "clippy";
                    if name == "cfg"
                        && matches!(tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == '!')
                    {
                        tokens.next();
                        if let Some(TokenTree::Group(g)) = tokens.peek() {
                            self.predicate(g.stream().into_iter(), path)?;
                        }
                    }
                }
                TokenTree::Group(g) => self.inspect(g.stream(), path)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn attribute(&mut self, attr: TokenStream, path: &Path) -> Result<()> {
        use syn::ext::IdentExt;
        let mut tokens = attr.clone().into_iter();
        let first = tokens.next();
        let variable = matches!(&first, Some(TokenTree::Punct(p)) if p.as_char() == '$');
        let name = if variable { tokens.next() } else { first };
        if let Some(TokenTree::Ident(i)) = name
            && let Some(TokenTree::Group(g)) = tokens.next()
        {
            let name = i.unraw();
            // `clippy::...` is a lint path here, but can be arbitrary input
            // to a macro elsewhere, including across package boundaries.
            if !variable
                && ["allow", "warn", "deny", "forbid", "expect"]
                    .iter()
                    .any(|lint| name == *lint)
            {
                return Ok(());
            }
            if variable || name == "cfg" || name == "cfg_attr" {
                let mut args = g.stream().into_iter();
                self.predicate(
                    args.by_ref()
                        .take_while(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ',')),
                    path,
                )?;
                if variable || name == "cfg_attr" {
                    let mut nested = TokenStream::new();
                    for token in args {
                        if matches!(&token, TokenTree::Punct(p) if p.as_char() == ',') {
                            self.attribute(std::mem::take(&mut nested), path)?;
                        } else {
                            nested.extend([token]);
                        }
                    }
                    self.attribute(nested, path)?;
                }
                return Ok(());
            }
        }
        if variable {
            self.parameter.get_or_insert_with(|| path.to_owned());
        }
        self.inspect(attr, path)
    }

    fn predicate(&mut self, tokens: impl Iterator<Item = TokenTree>, path: &Path) -> Result<()> {
        use syn::ext::IdentExt;
        for token in tokens {
            match token {
                TokenTree::Ident(i) if i.unraw() == "clippy" => {
                    bail!("{}: cfg(clippy) can change the host build", path.display())
                }
                TokenTree::Punct(p) if p.as_char() == '$' => {
                    self.parameter.get_or_insert_with(|| path.to_owned());
                }
                TokenTree::Group(g) => self.predicate(g.stream().into_iter(), path)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn finish(&self) -> Result<()> {
        if let Some(path) = &self.parameter
            && self.clippy
        {
            bail!(
                "{}: cannot exclude cfg(clippy) through a macro parameter",
                path.display()
            );
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    New,
    Builder,
    Exec,
}

type Sites = BTreeMap<usize, (usize, Kind)>;

// Syntax belongs to the file. Resolution belongs to one target and expansion.
// Record only syntactic relationships; never infer a method's identity by name.
#[derive(Default)]
struct Syntax {
    literals: BTreeMap<usize, String>,
    receivers: BTreeMap<usize, usize>,
}

impl Syntax {
    fn parse(tokens: TokenStream) -> Self {
        let mut syntax = Self::default();
        if let Ok(file) = syn::parse2::<syn::File>(tokens.clone()) {
            syntax.visit_file(&file);
        } else if let Ok(stmts) = syn::Block::parse_within.parse2(tokens) {
            for stmt in &stmts {
                syntax.visit_stmt(stmt);
            }
        }
        syntax
    }

    fn classify(&self, path: &Path, sites: &Sites, spawns: &mut Spawns) {
        for (&end, &(line, kind)) in sites {
            match kind {
                Kind::Builder => continue,
                Kind::Exec if self.fresh(end, sites) => continue,
                Kind::Exec => {
                    spawns.insert((path.to_owned(), line, None));
                }
                Kind::New => {
                    spawns.insert((path.to_owned(), line, self.literals.get(&end).cloned()));
                }
            }
        }
    }

    fn fresh(&self, mut end: usize, sites: &Sites) -> bool {
        while let Some(&receiver) = self.receivers.get(&end) {
            match sites.get(&receiver) {
                Some((_, Kind::New)) => return true,
                Some((_, Kind::Builder)) => end = receiver,
                _ => break,
            }
        }
        false
    }

    fn receiver(&mut self, end: usize, expr: &Expr) {
        let receiver = match expr {
            Expr::Reference(r) => return self.receiver(end, &r.expr),
            Expr::Paren(p) => return self.receiver(end, &p.expr),
            Expr::MethodCall(call) => call.method.span().byte_range().end,
            Expr::Call(call) => call.func.span().byte_range().end,
            _ => return,
        };
        self.receivers.insert(end, receiver);
    }
}

impl<'ast> Visit<'ast> for Syntax {
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        self.receiver(call.method.span().byte_range().end, &call.receiver);
        syn::visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        let end = call.func.span().byte_range().end;
        if let Some(arg) = call.args.first() {
            self.receiver(end, arg);
            let mut arg = arg;
            while let Expr::Reference(r) = arg {
                arg = &r.expr;
            }
            if let Expr::Lit(lit) = arg
                && let syn::Lit::Str(s) = &lit.lit
            {
                self.literals.insert(end, s.value());
            }
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if !item.mac.path.is_ident("macro_rules") {
            return;
        }
        // Only parse transcribers. Invocation tokens can be reordered or
        // discarded and do not establish a receiver relationship.
        let mut tokens = item.mac.tokens.clone().into_iter();
        while let Some(token) = tokens.next() {
            if matches!(token, TokenTree::Punct(p) if p.as_char() == '>')
                && let Some(TokenTree::Group(body)) = tokens.next()
                && let Ok(stmts) = syn::Block::parse_within.parse2(transcriber(body.stream()))
            {
                for stmt in &stmts {
                    self.visit_stmt(stmt);
                }
            }
        }
    }
}

// Parse simple $arguments as opaque identifiers, preserving all original
// spans. They can never establish a literal, constructor or builder site.
fn transcriber(tokens: TokenStream) -> TokenStream {
    let mut tokens = tokens.into_iter().peekable();
    let mut out = TokenStream::new();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Punct(p)
                if p.as_char() == '$' && matches!(tokens.peek(), Some(TokenTree::Ident(_))) =>
            {
                continue;
            }
            TokenTree::Group(g) => {
                let mut group = proc_macro2::Group::new(g.delimiter(), transcriber(g.stream()));
                group.set_span(g.span());
                out.extend([TokenTree::Group(group)]);
            }
            other => out.extend([other]),
        }
    }
    out
}
