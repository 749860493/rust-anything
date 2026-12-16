//! Index declarations before resolving uses. Both ordinary calls and macro tokens
//! consult this same subset of Rust's module and import rules.
use super::Source;
use std::collections::BTreeMap;
use std::path::Path;
use syn::spanned::Spanned;
use syn::{Ident, Item, ItemMacro, UseTree};

#[derive(Clone, Copy)]
pub(super) enum Binding<'a> {
    Std,
    Os,
    Unix,
    UnixProcess,
    Process,
    Trait,
    Command,
    Module(usize),
    Macro(usize, &'a ItemMacro),
}

pub(super) type Names<'a> = BTreeMap<Ident, Binding<'a>>;

pub(super) struct Module<'a> {
    pub file: usize,
    pub items: &'a [Item],
    pub names: Names<'a>,
    parent: Option<usize>,
    root: usize,
    macro_use: Vec<usize>,
}

#[derive(Default)]
pub(super) struct Index<'a>(pub Vec<Module<'a>>);

impl<'a> Index<'a> {
    pub fn build(files: &'a [Source]) -> Self {
        let mut index = Self::default();
        let mut paths = BTreeMap::new();
        for (file, source) in files.iter().enumerate() {
            let path = &source.path;
            let dir = match path.file_name().and_then(|s| s.to_str()) {
                Some("main.rs" | "lib.rs" | "mod.rs" | "build.rs") => {
                    path.parent().unwrap().to_owned()
                }
                _ => path.with_extension(""),
            };
            paths.insert(path.as_path(), (file, dir));
        }
        // Start at crate roots, then cover loose source files scanned by lift too.
        let mut seen = vec![false; files.len()];
        let roots = paths
            .iter()
            .filter(|(path, _)| path.ends_with("main.rs") || path.ends_with("lib.rs"));
        for (_, (file, dir)) in roots.chain(paths.iter()) {
            if !seen[*file] {
                seen[*file] = true;
                index.module(*file, &files[*file].items, None, dir, &mut |path| {
                    let &(id, _) = paths.get(path)?;
                    (!std::mem::replace(&mut seen[id], true))
                        .then_some((id, files[id].items.as_slice()))
                });
            }
        }
        index.link();
        index
    }

    fn module(
        &mut self,
        file: usize,
        items: &'a [Item],
        parent: Option<usize>,
        dir: &Path,
        load: &mut impl FnMut(&Path) -> Option<(usize, &'a [Item])>,
    ) -> usize {
        let id = self.0.len();
        let root = parent.map_or(id, |p| self.0[p].root);
        self.0.push(Module {
            file,
            items,
            names: Names::new(),
            parent,
            root,
            macro_use: Vec::new(),
        });
        for item in items {
            match item {
                Item::Macro(def) if def.mac.path.is_ident("macro_rules") => {
                    if let Some(name) = &def.ident {
                        let binding = Binding::Macro(id, def);
                        self.0[id].names.insert(name.clone(), binding);
                        if def.attrs.iter().any(|a| a.path().is_ident("macro_export")) {
                            self.0[root].names.insert(name.clone(), binding);
                        }
                    }
                }
                Item::Mod(m) => {
                    let child = dir.join(m.ident.to_string());
                    let body = match &m.content {
                        Some((_, items)) => Some((file, items.as_slice())),
                        None => load(&child.with_extension("rs"))
                            .or_else(|| load(&child.join("mod.rs"))),
                    };
                    if let Some((file, items)) = body {
                        let target = self.module(file, items, Some(id), &child, load);
                        self.0[id]
                            .names
                            .insert(m.ident.clone(), Binding::Module(target));
                        if m.attrs.iter().any(|a| a.path().is_ident("macro_use")) {
                            self.0[id].macro_use.push(target);
                        }
                    }
                }
                _ => {}
            }
        }
        id
    }

    // A re-export can depend on an import in a later file. Only add known
    // bindings, so even cyclic glob imports terminate.
    fn link(&mut self) {
        loop {
            let mut changed = false;
            for id in 0..self.0.len() {
                let module = &self.0[id];
                let mut additions = Names::new();
                for &child in &module.macro_use {
                    for (name, &binding) in &self.0[child].names {
                        if matches!(binding, Binding::Macro(..)) {
                            additions.insert(name.clone(), binding);
                        }
                    }
                }
                for item in module.items {
                    if let Item::Use(u) = item {
                        self.import(id, &module.names, None, &u.tree, &mut additions);
                    }
                }
                let names = &mut self.0[id].names;
                let before = names.len();
                for (name, binding) in additions {
                    names.entry(name).or_insert(binding);
                }
                changed |= before != names.len();
            }
            if !changed {
                break;
            }
        }
    }

    fn resolve(
        &self,
        module: usize,
        names: &Names<'a>,
        prefix: Option<Binding<'a>>,
        id: &Ident,
    ) -> Option<Binding<'a>> {
        use Binding::*;
        match prefix {
            None if id == "std" => Some(Std),
            None if id == "crate" => Some(Module(self.0[module].root)),
            None if id == "self" => Some(Module(module)),
            None if id == "super" => self.0[module].parent.map(Module),
            None => names.get(id).copied(),
            Some(binding) if id == "self" => Some(binding),
            Some(Module(m)) if id == "super" => self.0[m].parent.map(Module),
            Some(Module(m)) => self.0[m].names.get(id).copied(),
            Some(Std) if id == "os" => Some(Os),
            Some(Std) if id == "process" => Some(Process),
            Some(Os) if id == "unix" => Some(Unix),
            Some(Unix) if id == "process" || id == "prelude" => Some(UnixProcess),
            Some(UnixProcess) if id == "CommandExt" => Some(Trait),
            Some(Process) if id == "Command" => Some(Command),
            _ => None,
        }
    }

    pub fn path<'p>(
        &self,
        module: usize,
        names: &Names<'a>,
        parts: impl Iterator<Item = &'p syn::PathSegment>,
    ) -> Option<Binding<'a>> {
        let mut binding = None;
        for part in parts {
            binding = Some(self.resolve(module, names, binding, &part.ident)?);
        }
        binding
    }

    pub fn macro_def(
        &self,
        module: usize,
        names: &Names<'a>,
        path: &syn::Path,
    ) -> Option<(usize, &'a ItemMacro)> {
        if let Some(Binding::Macro(m, def)) = self.path(module, names, path.segments.iter()) {
            return Some((m, def));
        }
        // Textual macro scope extends from a parent into its child modules.
        let name = path.get_ident()?;
        let mut parent = self.0[module].parent;
        while let Some(p) = parent {
            if let Some(Binding::Macro(m, def)) = self.0[p].names.get(name) {
                return Some((*m, def));
            }
            parent = self.0[p].parent;
        }
        None
    }

    pub fn local_imports<'u>(
        &self,
        module: usize,
        names: &mut Names<'a>,
        trees: impl Iterator<Item = &'u UseTree> + Clone,
    ) {
        loop {
            let mut additions = Names::new();
            for tree in trees.clone() {
                self.import(module, names, None, tree, &mut additions);
            }
            let before = names.len();
            names.extend(additions);
            if before == names.len() {
                break;
            }
        }
    }

    fn import(
        &self,
        module: usize,
        names: &Names<'a>,
        prefix: Option<Binding<'a>>,
        tree: &UseTree,
        out: &mut Names<'a>,
    ) {
        match tree {
            UseTree::Group(group) => {
                for child in &group.items {
                    self.import(module, names, prefix, child, out);
                }
            }
            UseTree::Path(part) => {
                if let Some(next) = self.resolve(module, names, prefix, &part.ident) {
                    self.import(module, names, Some(next), &part.tree, out);
                }
            }
            UseTree::Glob(g) => match prefix {
                Some(Binding::Module(m)) => {
                    out.extend(self.0[m].names.iter().map(|(k, v)| (k.clone(), *v)))
                }
                Some(Binding::UnixProcess) => {
                    out.insert(Ident::new("CommandExt", g.span()), Binding::Trait);
                }
                Some(Binding::Process) => {
                    out.insert(Ident::new("Command", g.span()), Binding::Command);
                }
                _ => {}
            },
            UseTree::Name(n) => {
                if let Some(kind) = self.resolve(module, names, prefix, &n.ident) {
                    out.insert(n.ident.clone(), kind);
                }
            }
            UseTree::Rename(r) => {
                if let Some(kind) = self.resolve(module, names, prefix, &r.ident) {
                    out.insert(r.rename.clone(), kind);
                }
            }
        }
    }
}
