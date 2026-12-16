//! Explicit Unix trait calls need lexical scope and their own argument, not nearby text.
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::collections::{BTreeMap, BTreeSet};
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Expr, Ident, Item, UseTree};

/// Report literal constructors at their own line so the ordinary process scan can
/// report the same constructor without producing a second dependency warning.
pub(super) type Spawns = BTreeSet<(usize, Option<String>)>;

// Resolve only paths relevant to Unix process replacement. A spelling such as
// `CommandExt` in isolation is not evidence of a standard library import.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Binding {
    Std,
    Os,
    Unix,
    UnixProcess,
    Process,
    Trait,
    Command,
    Parent,
}

type Names = BTreeMap<Ident, Binding>;

fn resolve(prefix: Option<Binding>, id: &Ident, names: &Names, parent: &Names) -> Option<Binding> {
    use Binding::*;
    match prefix {
        None if id == "std" => Some(Std),
        None if id == "super" => Some(Parent),
        None => names.get(id).copied(),
        Some(binding) if id == "self" => Some(binding),
        Some(Parent) => parent.get(id).copied(),
        Some(Std) if id == "os" => Some(Os),
        Some(Std) if id == "process" => Some(Process),
        Some(Os) if id == "unix" => Some(Unix),
        Some(Unix) if id == "process" || id == "prelude" => Some(UnixProcess),
        Some(UnixProcess) if id == "CommandExt" => Some(Trait),
        Some(Process) if id == "Command" => Some(Command),
        _ => None,
    }
}

fn import(names: &mut Names, parent: &Names, prefix: Option<Binding>, tree: &UseTree) {
    match tree {
        UseTree::Group(group) => {
            for child in &group.items {
                import(names, parent, prefix, child);
            }
        }
        UseTree::Path(part) => {
            if let Some(next) = resolve(prefix, &part.ident, names, parent) {
                import(names, parent, Some(next), &part.tree);
            }
        }
        UseTree::Glob(g) => match prefix {
            Some(Binding::Parent) => names.extend(parent.clone()),
            Some(Binding::UnixProcess) => {
                names.insert(Ident::new("CommandExt", g.span()), Binding::Trait);
            }
            Some(Binding::Process) => {
                names.insert(Ident::new("Command", g.span()), Binding::Command);
            }
            _ => {}
        },
        UseTree::Name(n) => {
            if let Some(kind) = resolve(prefix, &n.ident, names, parent) {
                names.insert(n.ident.clone(), kind);
            }
        }
        UseTree::Rename(r) => {
            if let Some(kind) = resolve(prefix, &r.ident, names, parent) {
                names.insert(r.rename.clone(), kind);
            }
        }
    }
}

#[derive(Default)]
struct Scanner<'a> {
    names: Names,
    parent: Names,
    macros: Vec<&'a syn::ItemMacro>,
    unused: BTreeMap<usize, usize>,
    spawns: Spawns,
}

impl<'a> Scanner<'a> {
    fn imports(&mut self, items: impl Iterator<Item = &'a Item> + Clone) {
        // Imports are order independent. Each productive pass binds another name.
        loop {
            let before = self.names.len();
            for item in items.clone() {
                if let Item::Use(item) = item {
                    import(&mut self.names, &self.parent, None, &item.tree);
                }
            }
            if self.names.len() == before {
                break;
            }
        }
    }

    fn exec_method<'p>(&self, path: &'p syn::Path) -> Option<&'p Ident> {
        let mut parts = path.segments.iter();
        let method = &parts.next_back()?.ident;
        if method != "exec" {
            return None;
        }
        let mut prefix = None;
        for part in parts {
            prefix = Some(resolve(prefix, &part.ident, &self.names, &self.parent)?);
        }
        matches!(prefix, Some(Binding::Trait | Binding::Command)).then_some(method)
    }

    fn record(&mut self, method: &Ident, arg: Option<&Expr>) {
        let spawn = arg
            .and_then(constructor)
            .unwrap_or_else(|| (method.span().start().line, None));
        self.spawns.insert(spawn);
    }

    // Macro bodies are opaque to syn's expression visitor. Inspect nested groups
    // without expanding them; a metavariable is not evidence of a literal program.
    fn invoke(&mut self, name: &Ident) {
        if let Some(&definition) = self.macros.iter().rev().find(|m| m.ident.as_ref() == Some(name))
            // Remove before descending so recursive macros terminate.
            && self.unused.remove(&definition.span().byte_range().start).is_some()
        {
            self.macro_calls(definition.mac.tokens.clone());
        }
    }

    fn macro_calls(&mut self, stream: TokenStream) {
        let tokens: Vec<_> = stream.into_iter().collect();
        for (i, token) in tokens.iter().enumerate() {
            let TokenTree::Group(group) = token else {
                continue;
            };
            if let [.., TokenTree::Ident(name), TokenTree::Punct(bang)] = &tokens[..i]
                && bang.as_char() == '!'
            {
                self.invoke(name);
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
                let mut start = end.saturating_sub(1);
                while let [
                    ..,
                    TokenTree::Ident(_),
                    TokenTree::Punct(a),
                    TokenTree::Punct(b),
                ] = &tokens[..start]
                    && a.as_char() == ':'
                    && b.as_char() == ':'
                {
                    start -= 3;
                }
                let path = tokens[start..end]
                    .iter()
                    .chain(&tokens[prefix.len()..i])
                    .cloned()
                    .collect();
                if syn::parse2::<syn::Path>(path).is_ok_and(|p| self.exec_method(&p).is_some()) {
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
            let outer = std::mem::replace(&mut self.parent, std::mem::take(&mut self.names));
            let macros = self.macros.len();
            self.imports(items.iter());
            for item in items {
                self.visit_item(item);
            }
            self.macros.truncate(macros);
            self.names = std::mem::replace(&mut self.parent, outer);
        }
    }

    fn visit_block(&mut self, block: &'a syn::Block) {
        let macros = self.macros.len();
        let items = block.stmts.iter().filter_map(|s| match s {
            syn::Stmt::Item(item @ Item::Use(_)) => Some(item),
            _ => None,
        });
        let outer = items.clone().next().map(|_| self.names.clone());
        if outer.is_some() {
            self.imports(items);
        }
        syn::visit::visit_block(self, block);
        if let Some(names) = outer {
            self.names = names;
        }
        self.macros.truncate(macros);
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
            let range = item.span().byte_range();
            self.unused.insert(range.start, range.end);
            self.macros.push(item);
        } else {
            self.visit_macro(&item.mac);
        }
    }

    fn visit_macro(&mut self, mac: &'a syn::Macro) {
        if let Some(name) = mac.path.segments.last() {
            self.invoke(&name.ident);
        }
        self.macro_calls(mac.tokens.clone());
    }
}

pub(super) fn scan(items: &[Item], excluded: &mut Vec<std::ops::Range<usize>>) -> Spawns {
    let mut scanner = Scanner::default();
    scanner.imports(items.iter());
    for item in items {
        scanner.visit_item(item);
    }
    // The text scanner must not rediscover constructors in uninvoked definitions.
    excluded.extend(scanner.unused.into_iter().map(|(start, end)| start..end));
    scanner.spawns
}
