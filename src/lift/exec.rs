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
    { path = "std::env::current_exe", reason = "lift-self" },
    { path = "std::env::args", reason = "lift-args" },
    { path = "std::env::args_os", reason = "lift-args" },
    { path = "std::os::unix::process::CommandExt::exec", reason = "lift-exec" },
    { path = "std::os::unix::process::CommandExt::process_group", reason = "lift-builder" },
    { path = "std::os::unix::process::CommandExt::uid", reason = "lift-builder" },
    { path = "std::os::unix::process::CommandExt::gid", reason = "lift-builder" },
    { path = "std::os::unix::process::CommandExt::arg0", reason = "lift-builder" },
    { path = "std::os::unix::process::CommandExt::pre_exec", reason = "lift-builder" },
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

/// How a process start names its program.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Program {
    /// A string literal: the scan can compare it with the original's interpreters and entry.
    Literal(String),
    /// What `current_exe` returned: the binary starts itself. Holds where that call ends, for
    /// Clippy's answer whether it is the one of `std::env`.
    SelfExe(usize),
    /// A word of the process's own command line: its user chose the program. Holds where the call
    /// of `args` or `args_os` ends, for Clippy's answer whether it is the one of `std::env`.
    UserWord(usize),
    /// A path that ends in the name of one of the binaries the lift ships.
    Product,
    /// Anything else: the lift cannot tell whether it is the original.
    Unknown,
}

pub(super) type Spawns = BTreeSet<(PathBuf, usize, Program)>;

type Features = BTreeSet<String>;

/// Cargo can build a path dependency more than once (e.g. build vs normal
/// dependency). Keep the actual sets separate: a union can hide negative cfgs.
#[derive(Default)]
pub(super) struct HostGraph {
    dependencies: BTreeMap<PathBuf, BTreeSet<Features>>,
    tools: Option<ProbeTools>,
}

impl HostGraph {
    pub(super) fn unscanned(&self) -> impl Iterator<Item = &PathBuf> {
        self.dependencies.keys()
    }

    pub(super) fn scan(
        &mut self,
        dir: &Path,
        target: &Path,
        app: bool,
        products: &BTreeSet<String>,
    ) -> Result<Spawns> {
        let manifest = dir.join("Cargo.toml").canonicalize()?;
        let tools = match &self.tools {
            Some(tools) => tools,
            None => self.tools.insert(ProbeTools::new()?),
        };
        let probe = Probe {
            manifest: &manifest,
            target,
            tools,
            products,
        };
        let mut spawns = Spawns::new();
        let defaults = probe.run(None, app.then_some(&mut self.dependencies), &mut spawns)?;
        if let Some(variants) = self.dependencies.remove(&manifest) {
            for features in variants.difference(&defaults) {
                let observed = probe.run(Some(features), None, &mut spawns)?;
                ensure!(
                    observed.contains(features),
                    "could not reproduce app dependency features {features:?}"
                );
            }
        }
        Ok(spawns)
    }
}

// One temporary tool per lift, built with the host rustc already required
// by Cargo. No shell quoting, persistent installation or nightly APIs.
struct ProbeTools {
    dir: PathBuf,
    wrapper: PathBuf,
}

impl ProbeTools {
    fn new() -> Result<Self> {
        let dir = crate::app::temp_dir("lift-clippy")?;
        let wrapper = dir.join(format!("probe-wrapper{}", std::env::consts::EXE_SUFFIX));
        let tools = Self { dir, wrapper };
        let source = tools.dir.join("probe_wrapper.rs");
        std::fs::write(&source, include_str!("probe_wrapper.rs.in"))?;
        std::fs::write(tools.dir.join("clippy.toml"), CONFIG)?;
        let output = crate::process::output(
            Command::new("rustc")
                .arg("--edition=2024")
                .arg(source)
                .arg("-o")
                .arg(&tools.wrapper),
            crate::process::BUILD,
        )?;
        ensure!(
            output.status.success(),
            "cannot build process probe: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(tools)
    }
}

impl Drop for ProbeTools {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

struct Probe<'a> {
    manifest: &'a Path,
    target: &'a Path,
    tools: &'a ProbeTools,
    /// Binary names the lifted app and its staged crates ship (`bridge`, `bb-cli`, ...).
    products: &'a BTreeSet<String>,
}

impl Probe<'_> {
    fn run(
        &self,
        features: Option<&Features>,
        mut dependencies: Option<&mut BTreeMap<PathBuf, BTreeSet<Features>>>,
        spawns: &mut Spawns,
    ) -> Result<BTreeSet<Features>> {
        let scratch = &self.tools.dir;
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
        // The driver sets bare `--cfg clippy`. Declare only a named value
        // as expected so rustc reports actual uses of the bare predicate,
        // including those expanded from macros, not strings or data inputs.
        cmd.args([
            "--",
            "--force-warn",
            "clippy::disallowed_methods",
            "--force-warn",
            "unexpected_cfgs",
            "--check-cfg",
            "cfg(any())",
            "--check-cfg",
            "cfg(feature,values(any()))",
            "--check-cfg",
            r#"cfg(clippy,values("lift-host-probe"))"#,
        ])
        .env("RUSTC_WRAPPER", &self.tools.wrapper)
        .env("CLIPPY_CONF_DIR", scratch)
        .env("CARGO_TARGET_DIR", self.target)
        // The usual tail capture could drop the first finding in a large crate.
        .stdout(File::create(&report)?)
        .stderr(File::create(&errors)?);
        let status = crate::process::status(&mut cmd, crate::process::BUILD)?;
        let mut files = BTreeMap::<PathBuf, BTreeMap<_, Sites>>::new();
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
                if matches!(
                    event["target"]["kind"][0].as_str(),
                    Some("custom-build" | "bin")
                ) {
                    continue;
                }
                let enabled: Features = serde_json::from_value(event["features"].take())?;
                if path == self.manifest {
                    observed.insert(enabled);
                } else if let Some(deps) = dependencies.as_deref_mut() {
                    deps.entry(path).or_default().insert(enabled);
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
            if msg["code"]["code"] == "unexpected_cfgs"
                && msg["children"].as_array().is_some_and(|notes| {
                    notes.iter().any(|note| {
                        note["message"]
                            .as_str()
                            .is_some_and(|s| s.contains("lift-host-probe"))
                    })
                })
            {
                let span = primary_span(msg)?;
                bail!(
                    "{}:{}: cfg(clippy) can change the host build",
                    span["file_name"].as_str().context("missing cfg source")?,
                    span["line_start"]
                );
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
                            "lift-self" => Some(Kind::CurrentExe),
                            "lift-args" => Some(Kind::Args),
                            "lift-exec" => Some(Kind::Exec),
                            "lift-builder" => Some(Kind::Builder),
                            _ => None,
                        })
                })
                .context("unrecognized process diagnostic")?;
            let span = primary_span(msg)?;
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
        for (path, groups) in files {
            let bytes =
                std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
            let source = std::str::from_utf8(&bytes)?;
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
            let tokens = source
                .parse::<TokenStream>()
                .map_err(|_| anyhow::anyhow!("cannot inspect {}", path.display()))?;
            let syntax = Syntax::parse(tokens, self.products);
            for sites in groups.values() {
                syntax.classify(path, sites, spawns);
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

fn primary_span(msg: &Value) -> Result<&Value> {
    msg["spans"]
        .as_array()
        .and_then(|spans| spans.iter().find(|s| s["is_primary"] == true))
        .context("compiler diagnostic missing its primary span")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    New,
    Builder,
    Exec,
    CurrentExe,
    Args,
}

/// Methods that hand on the path they are called on, or the result it is in.
const KEEPS_PATH: [&str; 20] = [
    "unwrap",
    "expect",
    "ok",
    "map_err",
    "context",
    "with_context",
    "clone",
    "into",
    "as_ref",
    "as_path",
    "as_os_str",
    "to_path_buf",
    "to_owned",
    "into_os_string",
    "canonicalize",
    "display",
    "to_str",
    "to_string",
    "to_string_lossy",
    "into_owned",
];

/// Iterator methods that hand on some of the items unchanged. `peekable` is not one: `peek_mut`
/// can replace an item.
const KEEPS_ITEMS: [&str; 8] = [
    "skip",
    "take",
    "skip_while",
    "take_while",
    "step_by",
    "rev",
    "fuse",
    "filter",
];

/// Methods that pick one item of an iterator.
const PICKS_ITEM: [&str; 6] = ["next", "next_back", "nth", "nth_back", "last", "find"];

/// Methods of a list that hand on its items.
const READS_LIST: [&str; 4] = ["collect", "iter", "first", "get"];

type Sites = BTreeMap<usize, (usize, Kind)>;

// Syntax belongs to the file. Resolution belongs to one target and expansion.
// Record only syntactic relationships; never infer a method's identity by name.
#[derive(Default)]
struct Syntax {
    programs: BTreeMap<usize, Program>,
    receivers: BTreeMap<usize, usize>,
    /// What the names bound in each open block hold, the innermost block last. An item inside a
    /// function sees none of them.
    locals: Vec<BTreeMap<String, Program>>,
    /// Binary names the lift ships (`bridge`, `bb-cli`, ...).
    products: BTreeSet<String>,
}

impl Syntax {
    fn parse(tokens: TokenStream, products: &BTreeSet<String>) -> Self {
        let mut syntax = Self {
            products: products.clone(),
            ..Self::default()
        };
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
                Kind::Builder | Kind::CurrentExe | Kind::Args => continue,
                Kind::Exec if self.fresh(end, sites) => continue,
                Kind::Exec => {
                    spawns.insert((path.to_owned(), line, Program::Unknown));
                }
                Kind::New => {
                    let program = match self.programs.get(&end) {
                        Some(Program::SelfExe(call))
                            if !matches!(sites.get(call), Some((_, Kind::CurrentExe))) =>
                        {
                            Program::Unknown
                        }
                        Some(Program::UserWord(call))
                            if !matches!(sites.get(call), Some((_, Kind::Args))) =>
                        {
                            Program::Unknown
                        }
                        Some(program) => program.clone(),
                        None => Program::Unknown,
                    };
                    spawns.insert((path.to_owned(), line, program));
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
            self.argument(end, arg);
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_item(&mut self, item: &'ast syn::Item) {
        let outside = std::mem::take(&mut self.locals);
        syn::visit::visit_item(self, item);
        self.locals = outside;
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        self.locals.push(BTreeMap::new());
        syn::visit::visit_block(self, block);
        self.locals.pop();
    }

    fn visit_pat_ident(&mut self, pat: &'ast syn::PatIdent) {
        self.bind(&pat.ident, Program::Unknown);
        syn::visit::visit_pat_ident(self, pat);
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        let mut held = Program::Unknown;
        if let Some(init) = &local.init {
            held = self.path(&init.expr);
            self.visit_local_init(init);
        }
        self.visit_pat(&local.pat);
        if let Some(name) = sole_name(&local.pat) {
            self.bind(name, held);
        } else if let syn::Pat::Ident(name) = &local.pat
            && local.init.as_ref().is_some_and(|i| iterates_words(&i.expr))
        {
            self.bind(&name.ident, held);
        }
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
            {
                if let Ok(stmts) = syn::Block::parse_within.parse2(transcriber(body.stream())) {
                    for stmt in &stmts {
                        self.visit_stmt(stmt);
                    }
                } else {
                    self.literal_arguments(body.stream());
                }
            }
        }
    }
}

impl Syntax {
    fn argument(&mut self, end: usize, arg: &Expr) {
        let program = self.program(arg);
        self.programs.insert(end, program);
    }

    /// What an expression says about the program it names: a string literal keeps its text, a path
    /// is known by its last part, and a local is known when it holds one of these, the running
    /// binary or a word of the command line. Anything else stays unknown, so the lift still
    /// refuses it.
    fn program(&self, expr: &Expr) -> Program {
        match expr {
            Expr::Reference(shared) if shared.mutability.is_none() => self.program(&shared.expr),
            Expr::Paren(paren) => self.program(&paren.expr),
            Expr::Try(result) => self.program(&result.expr),
            Expr::Lit(lit) => match &lit.lit {
                syn::Lit::Str(text) => Program::Literal(text.value()),
                _ => Program::Unknown,
            },
            Expr::Path(path) => path
                .path
                .get_ident()
                .map(ToString::to_string)
                .and_then(|name| self.locals.iter().rev().find_map(|held| held.get(&name)))
                .cloned()
                .unwrap_or(Program::Unknown),
            Expr::Call(call) => match (&*call.func, call.args.first()) {
                (func, None) => Program::SelfExe(func.span().byte_range().end),
                (Expr::Path(func), Some(arg)) if makes_path(&func.path) => self.path(arg),
                _ => Program::Unknown,
            },
            Expr::MethodCall(call) => match (call.method.to_string().as_str(), call.args.first()) {
                ("join" | "with_file_name", Some(name)) => self.path(name),
                ("map", Some(Expr::Closure(closure))) => self.mapped(closure),
                (method, _) if KEEPS_PATH.contains(&method) => self.path(&call.receiver),
                (method, _) if KEEPS_ITEMS.contains(&method) || PICKS_ITEM.contains(&method) => {
                    match self.path(&call.receiver) {
                        Program::Literal(name) => Program::Literal(name),
                        held => user_word(held),
                    }
                }
                (method, _) if READS_LIST.contains(&method) => user_word(self.path(&call.receiver)),
                _ => Program::Unknown,
            },
            Expr::Index(list) => user_word(self.path(&list.expr)),
            _ => Program::Unknown,
        }
    }

    /// What a closure makes of each item, as long as its parameters hide no known local.
    fn mapped(&self, closure: &syn::ExprClosure) -> Program {
        let mut parameters = Names::default();
        for input in &closure.inputs {
            parameters.visit_pat(input);
        }
        let hides = |name| self.locals.iter().any(|held| held.contains_key(name));
        if parameters.0.iter().any(hides) {
            return Program::Unknown;
        }
        self.path(&closure.body)
    }

    /// `program` for a path, where a literal may be the name of a binary the lift ships (`bridge`,
    /// `bridge.exe`).
    fn path(&self, expr: &Expr) -> Program {
        match self.program(expr) {
            Program::Literal(name)
                if self
                    .products
                    .contains(name.strip_suffix(".exe").unwrap_or(&name)) =>
            {
                Program::Product
            }
            known => known,
        }
    }

    fn bind(&mut self, name: &syn::Ident, held: Program) {
        if let Some(block) = self.locals.last_mut() {
            block.insert(name.to_string(), held);
        }
    }

    // A repetition can make the enclosing arm invalid as unexpanded Rust.
    // Recover only self-contained literal arguments keyed by callee span;
    // only a compiler-confirmed constructor can consume them. Neither macro
    // invocation arguments nor this fallback establish receiver identity.
    fn literal_arguments(&mut self, tokens: TokenStream) {
        let mut previous = None;
        let mut statement_start = true;
        for token in tokens {
            if let TokenTree::Group(group) = &token {
                if let Some(end) = previous
                    && group.delimiter() == proc_macro2::Delimiter::Parenthesis
                    && let Ok(arg) = syn::parse2::<Expr>(group.stream())
                {
                    self.argument(end, &arg);
                } else if statement_start && group.delimiter() == proc_macro2::Delimiter::Brace {
                    // Descend only into standalone blocks. A metavariable or
                    // repetition can supply the `!` before an invocation group.
                    self.literal_arguments(group.stream());
                }
            }
            statement_start = matches!(&token, TokenTree::Punct(p) if p.as_char() == ';');
            previous = match token {
                TokenTree::Ident(i) => Some(i.span().byte_range().end),
                _ => None,
            };
        }
    }
}

/// The names a pattern binds.
#[derive(Default)]
struct Names(Vec<String>);

impl<'ast> Visit<'ast> for Names {
    fn visit_pat_ident(&mut self, pat: &'ast syn::PatIdent) {
        self.0.push(pat.ident.to_string());
        syn::visit::visit_pat_ident(self, pat);
    }
}

/// An item of what a call without arguments returned. Only `args` and `args_os` pass Clippy's
/// answer for it.
fn user_word(held: Program) -> Program {
    match held {
        Program::SelfExe(call) | Program::UserWord(call) => Program::UserWord(call),
        _ => Program::Unknown,
    }
}

/// Whether an expression is the process's own words, still as an iterator. A local of that type
/// can be `mut`: nothing but another iterator over them fits into it.
fn iterates_words(expr: &Expr) -> bool {
    match expr {
        Expr::Paren(paren) => iterates_words(&paren.expr),
        Expr::Call(call) => {
            call.args.is_empty()
                && matches!(&*call.func, Expr::Path(func) if func.path.segments.last()
                    .is_some_and(|name| name.ident == "args" || name.ident == "args_os"))
        }
        Expr::MethodCall(call) => {
            KEEPS_ITEMS.contains(&call.method.to_string().as_str())
                && iterates_words(&call.receiver)
        }
        _ => false,
    }
}

/// `Path::new` and `PathBuf::from`.
fn makes_path(function: &syn::Path) -> bool {
    let mut names = function.segments.iter().rev().map(|s| s.ident.to_string());
    let (function, of) = (names.next(), names.next());
    matches!(
        (of.as_deref(), function.as_deref()),
        (Some("Path"), Some("new")) | (Some("PathBuf"), Some("from"))
    )
}

/// The name a `let` gives the value itself to: `x`, `x: T`, `Ok(x)` or `Some(x)`. One that is
/// `mut` may hold something else later.
fn sole_name(pat: &syn::Pat) -> Option<&syn::Ident> {
    match pat {
        syn::Pat::Ident(name) if name.mutability.is_none() => Some(&name.ident),
        syn::Pat::Type(typed) => sole_name(&typed.pat),
        syn::Pat::TupleStruct(result)
            if result.path.is_ident("Ok") || result.path.is_ident("Some") =>
        {
            result.elems.first().and_then(sole_name)
        }
        _ => None,
    }
}

// A sole argument like `.arg($a)` is opaque but does not obscure the
// receiver. Never remove `$` between tokens: it can supply the `!` in a
// nested invocation, where apparent calls are really arbitrary macro input.
fn transcriber(tokens: TokenStream) -> TokenStream {
    tokens
        .into_iter()
        .map(|token| {
            let TokenTree::Group(g) = token else {
                return token;
            };
            let mut inner = g.stream().into_iter();
            let body = if g.delimiter() == proc_macro2::Delimiter::Parenthesis
                && matches!(inner.next(), Some(TokenTree::Punct(p)) if p.as_char() == '$')
                && let Some(TokenTree::Ident(arg)) = inner.next()
                && inner.next().is_none()
            {
                TokenStream::from(TokenTree::Ident(proc_macro2::Ident::new("_", arg.span())))
            } else {
                transcriber(g.stream())
            };
            let mut group = proc_macro2::Group::new(g.delimiter(), body);
            group.set_span(g.span());
            TokenTree::Group(group)
        })
        .collect()
}
