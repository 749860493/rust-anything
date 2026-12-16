//! Explicit Unix trait calls need lexical scope and their own argument, not nearby text.
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::collections::BTreeSet;
use syn::visit::Visit;
use syn::{Expr, Ident, Item, UseTree};

/// Report literal constructors at their own line so the ordinary process scan can
/// report the same constructor without producing a second dependency warning.
pub(super) type Spawns = BTreeSet<(usize, Option<String>)>;

#[derive(Default)]
struct Scanner<'a> {
    aliases: Vec<&'a Ident>,
    spawns: Spawns,
}

impl<'a> Scanner<'a> {
    fn imports(&mut self, items: impl Iterator<Item = &'a Item>) {
        for item in items {
            if let Item::Use(import) = item {
                self.import(&import.tree, &["std", "os", "unix", "process"]);
            }
        }
    }

    fn import(&mut self, tree: &'a UseTree, path: &[&str]) {
        match tree {
            UseTree::Group(group) => {
                for child in &group.items {
                    self.import(child, path);
                }
            }
            UseTree::Path(part) if path.first().is_some_and(|name| part.ident == *name) => {
                self.import(&part.tree, &path[1..]);
            }
            UseTree::Rename(rename) if path.is_empty() && rename.ident == "CommandExt" => {
                self.aliases.push(&rename.rename);
            }
            _ => {}
        }
    }

    fn is_trait(&self, owner: &Ident) -> bool {
        owner == "Command" || owner == "CommandExt" || self.aliases.contains(&owner)
    }

    fn record(&mut self, method: &Ident, arg: Option<&Expr>) {
        let spawn = arg
            .and_then(constructor)
            .unwrap_or_else(|| (method.span().start().line, None));
        self.spawns.insert(spawn);
    }

    // Macro bodies are opaque to syn's expression visitor. Inspect nested groups
    // without expanding them; a metavariable is not evidence of a literal program.
    fn macro_calls(&mut self, stream: TokenStream) {
        let tokens: Vec<_> = stream.into_iter().collect();
        for (i, token) in tokens.iter().enumerate() {
            let TokenTree::Group(group) = token else {
                continue;
            };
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
                let owner = match prefix {
                    [.., TokenTree::Ident(id), TokenTree::Punct(end)] if end.as_char() == '>' => {
                        Some(id)
                    }
                    [.., TokenTree::Ident(id)] => Some(id),
                    _ => None,
                };
                if owner.is_some_and(|id| self.is_trait(id)) {
                    use syn::parse::Parser;
                    let args =
                        syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated
                            .parse2(group.stream());
                    self.record(method, args.as_ref().ok().and_then(|args| args.first()));
                }
            }
            self.macro_calls(group.stream());
        }
    }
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

impl<'a> Visit<'a> for Scanner<'a> {
    fn visit_item_mod(&mut self, module: &'a syn::ItemMod) {
        if let Some((_, items)) = &module.content {
            let outer = std::mem::take(&mut self.aliases);
            for item in items {
                if let Item::Use(import) = item
                    && let UseTree::Path(parent) = &import.tree
                    && parent.ident == "super"
                {
                    match &*parent.tree {
                        UseTree::Name(n) if outer.contains(&&n.ident) => {
                            self.aliases.push(&n.ident)
                        }
                        UseTree::Rename(r) if outer.contains(&&r.ident) => {
                            self.aliases.push(&r.rename)
                        }
                        UseTree::Glob(_) => self.aliases.extend_from_slice(&outer),
                        _ => {}
                    }
                }
            }
            self.imports(items.iter());
            for item in items {
                self.visit_item(item);
            }
            self.aliases = outer;
        }
    }

    fn visit_block(&mut self, block: &'a syn::Block) {
        let outer = self.aliases.len();
        self.imports(block.stmts.iter().filter_map(|s| match s {
            syn::Stmt::Item(item) => Some(item),
            _ => None,
        }));
        syn::visit::visit_block(self, block);
        self.aliases.truncate(outer);
    }

    fn visit_expr_call(&mut self, call: &'a syn::ExprCall) {
        if let Expr::Path(callee) = &*call.func {
            let mut path = callee.path.segments.iter().rev();
            if let (Some(method), Some(owner)) = (path.next(), path.next())
                && method.ident == "exec"
                && self.is_trait(&owner.ident)
            {
                self.record(&method.ident, call.args.first());
                // The callee is classified. Still visit nested calls in its arguments.
                for arg in &call.args {
                    self.visit_expr(arg);
                }
                return;
            }
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_expr_path(&mut self, expr: &'a syn::ExprPath) {
        let mut path = expr.path.segments.iter().rev();
        if let (Some(method), Some(owner)) = (path.next(), path.next())
            && method.ident == "exec"
            && self.is_trait(&owner.ident)
        {
            self.record(&method.ident, None);
        }
        syn::visit::visit_expr_path(self, expr);
    }

    fn visit_expr_method_call(&mut self, call: &'a syn::ExprMethodCall) {
        if call.method == "exec" && call.args.is_empty() {
            self.record(&call.method, Some(&call.receiver));
        }
        syn::visit::visit_expr_method_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'a syn::Macro) {
        self.macro_calls(mac.tokens.clone());
    }
}

pub(super) fn scan(items: &[Item]) -> Spawns {
    let mut scanner = Scanner::default();
    scanner.imports(items.iter());
    for item in items {
        scanner.visit_item(item);
    }
    scanner.spawns
}
