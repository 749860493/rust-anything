//! Explicit Unix trait calls need lexical scope and their own argument, not nearby text.
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::collections::BTreeSet;
use std::ops::Range;
use std::path::PathBuf;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Expr, Ident, Item};

mod index;
use index::{Binding, Index, Names};

pub(super) type Spawns = BTreeSet<(usize, Option<String>)>;

pub(super) struct Source {
    pub path: PathBuf,
    pub source: String,
    pub items: Vec<Item>,
    pub spawns: Spawns,
}

#[derive(Default)]
pub(super) struct Evidence {
    pub spawns: Spawns,
    pub unused: Vec<Range<usize>>,
}

struct Scanner<'a, 'i> {
    index: &'i Index<'a>,
    module: usize,
    file: usize,
    names: Names<'a>,
    evidence: &'i mut [Evidence],
    reached: &'i mut BTreeSet<(usize, usize)>,
    active: BTreeSet<(usize, usize)>,
}

impl Scanner<'_, '_> {
    fn exec_method<'p>(&self, path: &'p syn::Path) -> Option<&'p Ident> {
        let mut parts = path.segments.iter();
        let method = &parts.next_back()?.ident;
        if method != "exec" {
            return None;
        }
        let owner = self.index.path(self.module, &self.names, parts);
        matches!(owner, Some(Binding::Trait | Binding::Command)).then_some(method)
    }

    fn record(&mut self, method: &Ident, arg: Option<&Expr>) {
        let spawn = arg
            .and_then(constructor)
            .unwrap_or_else(|| (method.span().start().line, None));
        self.evidence[self.file].spawns.insert(spawn);
    }

    fn invoke(&mut self, path: &syn::Path) {
        let Some((owner, def)) = self.index.macro_def(self.module, &self.names, path) else {
            return;
        };
        let module = &self.index.0[owner];
        let key = (module.file, def.span().byte_range().start);
        self.reached.insert(key);
        // Reaching a definition is permanent. Recursion suppression lasts only
        // for this expansion: another caller may bind the same name differently.
        if !self.active.insert(key) {
            return;
        }
        let file = std::mem::replace(&mut self.file, module.file);
        self.macro_calls(def.mac.tokens.clone());
        self.file = file;
        self.active.remove(&key);
    }

    // Macro metavariables are not Rust expressions. Parse use items separately
    // and apply them only to this token group and its descendants.
    fn macro_calls(&mut self, stream: TokenStream) {
        let tokens: Vec<_> = stream.into_iter().collect();
        let mut imports = Vec::new();
        for (i, token) in tokens.iter().enumerate() {
            if matches!(token, TokenTree::Ident(id) if id == "use")
                && let Some(end) = tokens[i..]
                    .iter()
                    .position(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ';'))
                && let Ok(item) =
                    syn::parse2::<syn::ItemUse>(tokens[i..=i + end].iter().cloned().collect())
            {
                imports.push(item);
            }
        }
        let outer = (!imports.is_empty()).then(|| self.names.clone());
        if outer.is_some() {
            self.index.local_imports(
                self.module,
                &mut self.names,
                imports.iter().map(|u| &u.tree),
            );
        }
        for (i, token) in tokens.iter().enumerate() {
            let TokenTree::Group(group) = token else {
                continue;
            };
            if let [.., TokenTree::Ident(_), TokenTree::Punct(bang)] = &tokens[..i]
                && bang.as_char() == '!'
                && let Some(path) = token_path(&tokens[..i - 1], &[])
            {
                self.invoke(&path);
            }
            if group.delimiter() == Delimiter::Parenthesis
                && let [
                    prefix @ ..,
                    TokenTree::Punct(a),
                    TokenTree::Punct(b),
                    TokenTree::Ident(method),
                ] = &tokens[..i]
                && a.as_char() == ':'
                && b.as_char() == ':'
                && method == "exec"
            {
                let end = if matches!(prefix.last(), Some(TokenTree::Punct(p)) if p.as_char() == '>')
                {
                    prefix.len() - 1
                } else {
                    prefix.len()
                };
                if let Some(path) = token_path(&tokens[..end], &tokens[prefix.len()..i])
                    && self.exec_method(&path).is_some()
                {
                    use syn::parse::Parser;
                    let args =
                        syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated
                            .parse2(group.stream());
                    self.record(method, args.as_ref().ok().and_then(|args| args.first()));
                }
            }
            self.macro_calls(group.stream());
        }
        if let Some(names) = outer {
            self.names = names;
        }
    }
}

fn token_path(prefix: &[TokenTree], suffix: &[TokenTree]) -> Option<syn::Path> {
    let mut start = prefix.len().checked_sub(1)?;
    while let [
        ..,
        TokenTree::Ident(_),
        TokenTree::Punct(a),
        TokenTree::Punct(b),
    ] = &prefix[..start]
        && a.as_char() == ':'
        && b.as_char() == ':'
    {
        start -= 3;
    }
    syn::parse2(prefix[start..].iter().chain(suffix).cloned().collect()).ok()
}

fn constructor(expr: &Expr) -> Option<(usize, Option<String>)> {
    match expr {
        Expr::Reference(r) => constructor(&r.expr),
        Expr::Paren(p) => constructor(&p.expr),
        Expr::Call(call) => {
            let Expr::Path(path) = &*call.func else {
                return None;
            };
            let mut parts = path.path.segments.iter().rev();
            if parts.next()?.ident != "new" || parts.next()?.ident != "Command" {
                return None;
            }
            let Expr::Lit(lit) = call.args.first()? else {
                return None;
            };
            let syn::Lit::Str(program) = &lit.lit else {
                return None;
            };
            Some((
                path.path.segments.first()?.ident.span().start().line,
                Some(program.value()),
            ))
        }
        _ => None,
    }
}

impl<'a> Visit<'a> for Scanner<'a, '_> {
    // Inline modules have their own indexed scope and are scanned separately.
    fn visit_item_mod(&mut self, _: &'a syn::ItemMod) {}

    fn visit_block(&mut self, block: &'a syn::Block) {
        let mut outer = None;
        for stmt in &block.stmts {
            match stmt {
                syn::Stmt::Item(Item::Use(_)) => {
                    outer.get_or_insert_with(|| self.names.clone());
                }
                syn::Stmt::Item(Item::Macro(def)) if def.mac.path.is_ident("macro_rules") => {
                    if let Some(name) = &def.ident {
                        outer.get_or_insert_with(|| self.names.clone());
                        self.names
                            .insert(name.clone(), Binding::Macro(self.module, def));
                    }
                }
                _ => {}
            }
        }
        if outer.is_some() {
            self.index.local_imports(
                self.module,
                &mut self.names,
                block.stmts.iter().filter_map(|stmt| match stmt {
                    syn::Stmt::Item(Item::Use(u)) => Some(&u.tree),
                    _ => None,
                }),
            );
        }
        syn::visit::visit_block(self, block);
        if let Some(names) = outer {
            self.names = names;
        }
    }

    fn visit_expr_call(&mut self, call: &'a syn::ExprCall) {
        if let Expr::Path(callee) = &*call.func
            && let Some(method) = self.exec_method(&callee.path)
        {
            self.record(method, call.args.first());
            for arg in &call.args {
                self.visit_expr(arg);
            }
            return;
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_expr_path(&mut self, expr: &'a syn::ExprPath) {
        if let Some(method) = self.exec_method(&expr.path) {
            self.record(method, None);
        }
        syn::visit::visit_expr_path(self, expr);
    }

    fn visit_expr_method_call(&mut self, call: &'a syn::ExprMethodCall) {
        if call.method == "exec" && call.args.is_empty() {
            self.record(&call.method, Some(&call.receiver));
        }
        syn::visit::visit_expr_method_call(self, call);
    }

    fn visit_item_macro(&mut self, item: &'a syn::ItemMacro) {
        if item.mac.path.is_ident("macro_rules") {
            self.evidence[self.file]
                .unused
                .push(item.span().byte_range());
        } else {
            self.visit_macro(&item.mac);
        }
    }

    fn visit_macro(&mut self, mac: &'a syn::Macro) {
        self.invoke(&mac.path);
        self.macro_calls(mac.tokens.clone());
    }
}

pub(super) fn scan(files: &[Source]) -> Vec<Evidence> {
    let index = Index::build(files);
    let mut evidence: Vec<_> = files.iter().map(|_| Evidence::default()).collect();
    let mut reached = BTreeSet::new();
    for (module, scope) in index.0.iter().enumerate() {
        let mut scanner = Scanner {
            index: &index,
            module,
            file: scope.file,
            names: scope.names.clone(),
            evidence: &mut evidence,
            reached: &mut reached,
            active: BTreeSet::new(),
        };
        for item in scope.items {
            scanner.visit_item(item);
        }
    }
    for (file, result) in evidence.iter_mut().enumerate() {
        result
            .unused
            .retain(|range| !reached.contains(&(file, range.start)));
    }
    evidence
}
