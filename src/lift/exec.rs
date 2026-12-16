//! Ask Clippy which calls resolve to process APIs, after rustc has selected
//! targets, expanded macros and resolved methods. Source syntax is used only to
//! recover literal arguments at the reported spans, never to infer a binding.
use anyhow::{Context, Result, bail, ensure};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Command;
use syn::Expr;
use syn::spanned::Spanned;
use syn::visit::Visit;

const CONFIG: &str = r#"disallowed-methods = [
    { path = "std::process::Command::new", reason = "lift-command" },
    { path = "std::os::unix::process::CommandExt::exec", reason = "lift-exec" },
]
"#;

pub(super) type Spawns = BTreeSet<(PathBuf, usize, Option<String>)>;

pub(super) fn scan(dir: &Path, target: &Path) -> Result<Spawns> {
    let scratch = crate::app::temp_dir("lift-clippy")?;
    let result = run(dir, target, &scratch);
    let _ = std::fs::remove_dir_all(scratch);
    result
}

fn run(dir: &Path, target: &Path, scratch: &Path) -> Result<Spawns> {
    std::fs::write(scratch.join("clippy.toml"), CONFIG)?;
    let report = scratch.join("messages.jsonl");
    let errors = scratch.join("stderr");
    // Cargo's default targets include both lib and bins, but not test harnesses.
    // Keep this probe separate from the normal, project-configured -D warnings
    // gate. Force the two diagnostics even under a source-level allow attribute.
    let mut cmd = Command::new("cargo");
    cmd.args([
        "clippy",
        "--quiet",
        "--no-deps",
        "--message-format=json",
        "--manifest-path",
    ])
    .arg(dir.join("Cargo.toml"))
    .args(["--", "--force-warn", "clippy::disallowed_methods"])
    .env("CLIPPY_CONF_DIR", scratch)
    .env("CARGO_TARGET_DIR", target)
    // The usual tail capture could drop the first finding in a large crate.
    .stdout(File::create(&report)?)
    .stderr(File::create(&errors)?);
    let status = crate::process::status(&mut cmd, crate::process::BUILD)?;
    let mut files = BTreeMap::<PathBuf, Calls>::new();
    let mut complete = false;
    for line in BufReader::new(File::open(report)?).lines() {
        let event: Value = serde_json::from_str(&line?).context("invalid Cargo diagnostic")?;
        if event["reason"] == "build-finished" {
            complete = event["success"] == true;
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
                        _ => None,
                    })
            })
            .context("unrecognized process diagnostic")?;
        let span = msg["spans"]
            .as_array()
            .and_then(|spans| spans.iter().find(|s| s["is_primary"] == true))
            .context("process diagnostic missing its primary span")?;
        let path = PathBuf::from(span["file_name"].as_str().context("missing source path")?);
        let end = span["byte_end"].as_u64().context("missing byte offset")? as usize;
        let line = span["line_start"].as_u64().context("missing source line")? as usize;
        files
            .entry(path)
            .or_default()
            .sites
            .insert(end, (line, kind));
    }
    ensure!(
        status.success() && complete,
        "cargo clippy did not complete: {}",
        std::fs::read_to_string(errors)?.trim()
    );
    let mut spawns = Spawns::new();
    for (path, mut calls) in files {
        let source = std::fs::read_to_string(dir.join(&path))?;
        calls.classify(&source);
        for (end, (line, kind)) in calls.sites {
            // A fresh constructor is reported separately. Never use a literal
            // elsewhere on the line to justify a caller-supplied command.
            if matches!(kind, Kind::Exec) && calls.inline.contains(&end) {
                continue;
            }
            spawns.insert((path.clone(), line, calls.literals.remove(&end)));
        }
    }
    Ok(spawns)
}

#[derive(Clone, Copy)]
enum Kind {
    New,
    Exec,
}

#[derive(Default)]
struct Calls {
    // The compiler highlights the callee, ending just before its argument list.
    sites: BTreeMap<usize, (usize, Kind)>,
    literals: BTreeMap<usize, String>,
    inline: BTreeSet<usize>,
}

impl Calls {
    fn classify(&mut self, source: &str) {
        let Ok(tokens) = source.parse::<TokenStream>() else {
            return;
        };
        // Token groups also cover constructors in invoked macro definitions.
        self.arguments(tokens.clone());
        if self
            .sites
            .values()
            .any(|(_, kind)| matches!(kind, Kind::Exec))
            && let Ok(file) = syn::parse2::<syn::File>(tokens)
        {
            self.visit_file(&file);
        }
    }

    fn arguments(&mut self, tokens: TokenStream) {
        let mut end = 0;
        for token in tokens {
            if let TokenTree::Group(group) = &token {
                if group.delimiter() == Delimiter::Parenthesis
                    && let Some(&(_, kind)) = self.sites.get(&end)
                {
                    use syn::parse::Parser;
                    if let Ok(args) =
                        syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated
                            .parse2(group.stream())
                        && args.len() == 1
                    {
                        let mut arg = &args[0];
                        while let Expr::Reference(r) = arg {
                            arg = &r.expr;
                        }
                        match kind {
                            Kind::New => {
                                if let Expr::Lit(lit) = arg
                                    && let syn::Lit::Str(s) = &lit.lit
                                {
                                    self.literals.insert(end, s.value());
                                }
                            }
                            Kind::Exec => self.receiver(end, arg),
                        }
                    }
                }
                self.arguments(group.stream());
            }
            end = token.span().byte_range().end;
        }
    }

    fn receiver(&mut self, end: usize, receiver: &Expr) {
        match receiver {
            Expr::Paren(p) => self.receiver(end, &p.expr),
            Expr::MethodCall(call) => self.receiver(end, &call.receiver),
            Expr::Call(call)
                if matches!(
                    self.sites.get(&call.func.span().byte_range().end),
                    Some((_, Kind::New))
                ) =>
            {
                self.inline.insert(end);
            }
            _ => {}
        }
    }
}

impl<'ast> Visit<'ast> for Calls {
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let end = call.method.span().byte_range().end;
        if matches!(self.sites.get(&end), Some((_, Kind::Exec))) {
            self.receiver(end, &call.receiver);
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}
