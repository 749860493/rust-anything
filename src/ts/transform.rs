//! TypeScript transformation for Node versions that no longer offer `--experimental-transform-types`.

use std::path::Path;

use anyhow::{Result, bail};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Class, ClassElement, Declaration, FormalParameter, ModuleDeclaration, Statement,
    TSTypeAssertion, TaggedTemplateExpression,
};
use oxc_ast_visit::{Visit, walk};
use oxc_codegen::Codegen;
use oxc_parser::Parser;
use oxc_semantic::{Scoping, SemanticBuilder};
use oxc_span::SourceType;
use oxc_transformer::{TransformOptions, Transformer};

struct RuntimeTypescript<'s> {
    scoping: &'s Scoping,
    needed: bool,
    unfaithful: Option<&'static str>,
}

impl<'a, 's> Visit<'a> for RuntimeTypescript<'s> {
    fn visit_declaration(&mut self, it: &Declaration<'a>) {
        if it.declare() {
            return;
        }
        self.needed |= match it {
            Declaration::TSEnumDeclaration(_) => true,
            Declaration::TSImportEqualsDeclaration(import) => !import.import_kind.is_type(),
            Declaration::TSNamespaceDeclaration(namespace) => self
                .scoping
                .symbol_flags(namespace.id.symbol_id())
                .is_value_module(),
            _ => false,
        };
        walk::walk_declaration(self, it);
    }

    fn visit_module_declaration(&mut self, it: &ModuleDeclaration<'a>) {
        self.needed |= matches!(it, ModuleDeclaration::TSExportAssignment(_));
        walk::walk_module_declaration(self, it);
    }

    fn visit_formal_parameter(&mut self, it: &FormalParameter<'a>) {
        self.needed |= it.accessibility.is_some() || it.readonly || it.r#override;
        walk::walk_formal_parameter(self, it);
    }

    // `<T>x`: Node strips `x as T`, but not this.
    fn visit_ts_type_assertion(&mut self, it: &TSTypeAssertion<'a>) {
        self.needed = true;
        walk::walk_ts_type_assertion(self, it);
    }

    fn visit_class(&mut self, it: &Class<'a>) {
        if it.heritage.is_some() && sets_properties_before_super(it) {
            self.unfaithful = Some(
                "a constructor with parameter properties calls `super` inside another statement",
            );
        }
        walk::walk_class(self, it);
    }

    fn visit_tagged_template_expression(&mut self, it: &TaggedTemplateExpression<'a>) {
        if it
            .quasi
            .quasis
            .iter()
            .any(|part| part.value.raw.to_ascii_lowercase().contains("</script"))
        {
            self.unfaithful =
                Some("a tagged template holds `</script`, whose raw text would change");
        }
        walk::walk_tagged_template_expression(self, it);
    }
}

fn sets_properties_before_super(class: &Class<'_>) -> bool {
    class.body.body.iter().any(|element| {
        let ClassElement::MethodDefinition(method) = element else {
            return false;
        };
        let Some(body) = &method.value.body else {
            return false;
        };
        method.kind.is_constructor()
            && method
                .value
                .params
                .items
                .iter()
                .any(FormalParameter::has_modifier)
            && !body.statements.iter().any(|statement| {
                matches!(statement, Statement::ExpressionStatement(call)
                    if call.expression.is_super_call_expression())
            })
    })
}

/// JavaScript equivalent of one TypeScript source, or `None` when stripping types is enough.
/// Only type-only imports are removed: dropping an import because every visible use is in a type
/// would change the module graph the original ran with.
pub(crate) fn transform(path: &Path, source: &str) -> Result<Option<String>> {
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::ts());
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, source_type).parse();
    if let Some(error) = ret.diagnostics.errors().next() {
        bail!("parsing {}: {error}", path.display());
    }
    let mut program = ret.program;
    let semantic = SemanticBuilder::new_compiler()
        .with_enum_eval(true)
        .build(&program);
    if let Some(error) = semantic.diagnostics.errors().next() {
        bail!("checking {}: {error}", path.display());
    }
    let mut scan = RuntimeTypescript {
        scoping: semantic.semantic.scoping(),
        needed: false,
        unfaithful: None,
    };
    scan.visit_program(&program);
    if !scan.needed {
        return Ok(None);
    }
    if let Some(why) = scan.unfaithful {
        bail!("transforming {}: {why}", path.display());
    }
    let scoping = semantic.semantic.into_scoping();
    let mut options = TransformOptions::default();
    options.typescript.only_remove_type_imports = true;
    let transformed =
        Transformer::new(&allocator, path, &options).build_with_scoping(scoping, &mut program);
    if let Some(problem) = transformed.diagnostics.first() {
        bail!("transforming {}: {problem}", path.display());
    }
    Ok(Some(Codegen::new().build(&program).code))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use oxc_allocator::Allocator;
    use oxc_parser::Parser;
    use oxc_span::SourceType;

    use super::transform;

    fn javascript(source: &str) -> String {
        transform(Path::new("input.ts"), source).unwrap().unwrap()
    }

    fn parses_as_module(out: &str) {
        let allocator = Allocator::default();
        let ret = Parser::new(&allocator, out, SourceType::mjs()).parse();
        assert!(ret.diagnostics.is_empty(), "{out}");
    }

    #[test]
    fn lowers_runtime_typescript_constructs() {
        let out = javascript(
            "enum Direction { Up = 1, Down }\nnamespace Extra { export const x = 1 }\nexport { Direction, Extra }\n",
        );
        assert!(!out.contains("enum Direction"), "{out}");
        assert!(!out.contains("namespace Extra"), "{out}");
        assert!(out.contains("Direction"), "{out}");
        assert!(out.contains("Extra"), "{out}");
        parses_as_module(&out);
    }

    #[test]
    fn lowers_constructor_parameter_properties() {
        let out = javascript(
            "export class C {\nconstructor(private readonly separator: string = '\\n') {}\n}\n",
        );
        assert!(!out.contains("private readonly"), "{out}");
        assert!(out.contains("this.separator = separator"), "{out}");
        parses_as_module(&out);
    }

    fn refused(source: &str) -> String {
        format!(
            "{:#}",
            transform(Path::new("input.ts"), source).unwrap_err()
        )
    }

    #[test]
    fn refuses_a_namespace_whose_exported_variable_can_change() {
        for source in [
            "namespace Ids { export let last = 0; export const next = () => ++last }\n",
            "export namespace Ids { export var last = 0 }\n",
            "namespace A { export namespace B { export let last = 0 } }\n",
        ] {
            let error = refused(source);
            assert!(error.contains("exporting non-const"), "{error}");
        }
        javascript("namespace Ids { export const first = 1; let last = first; last++ }\n");
    }

    #[test]
    fn refuses_a_tagged_template_whose_raw_text_would_change() {
        let error = refused("enum Kind { A }\nexport const end = String.raw`</script>`\n");
        assert!(error.contains("tagged template"), "{error}");
        javascript("enum Kind { A }\nexport const end = `</script>`\n");
    }

    #[test]
    fn refuses_parameter_properties_without_a_super_call_of_their_own() {
        let class = |body: &str| {
            format!("class D extends Base {{ constructor(public m: number) {{ {body} }} }}\n")
        };
        for body in [
            "if (m > 0) { super(m) } else { super(0) }",
            "const self = super(m)",
            "try { super(m) } catch { super(0) }",
        ] {
            let error = refused(&class(body));
            assert!(error.contains("super"), "{error}");
        }
        javascript(&class("const next = m + 1; super(next)"));
        javascript("class D { constructor(public m: number) {} }\n");
    }

    #[test]
    fn lowers_import_equals() {
        let out = javascript("import dep = require('./dep')\nexport const value = dep.value\n");
        assert!(!out.contains("import dep ="), "{out}");
        assert!(
            out.contains("require('./dep')") || out.contains("require(\"./dep\")"),
            "{out}"
        );
        parses_as_module(&out);
    }

    #[test]
    fn removes_angle_bracket_assertions() {
        let out = javascript("export const f = (x: any) => <number>x\n");
        assert!(!out.contains("number"), "{out}");
        parses_as_module(&out);
    }

    #[test]
    fn ambient_enums_are_not_transformed() {
        assert!(
            transform(
                Path::new("input.ts"),
                "declare enum Direction { Up }\nexport type D = Direction\n",
            )
            .unwrap()
            .is_none()
        );
    }

    #[test]
    fn ambient_declarations_with_nested_enums_are_not_transformed() {
        for source in [
            "declare namespace Api { enum Kind { A } const x: number }\nexport const f = 1\n",
            "declare global { enum Kind { A } namespace Z { const y: number } }\nexport {}\n",
            "declare module 'thing' { export enum Kind { A } }\nexport {}\n",
            "export declare namespace A { namespace B { const c: number } import d = B.c }\n",
        ] {
            let transformed = transform(Path::new("input.ts"), source).unwrap();
            assert!(transformed.is_none(), "{source}: {transformed:?}");
        }
    }

    // oxc's default keeps define semantics, as Node's native class fields do:
    // https://www.typescriptlang.org/tsconfig/useDefineForClassFields.html
    #[test]
    fn field_initialisers_run_before_parameter_properties_with_define_semantics() {
        let out =
            javascript("export class C {\nx = this.y\nconstructor(private y: number) {}\n}\n");
        let field = out.find("x = this.y").unwrap_or_else(|| panic!("{out}"));
        let parameter = out.find("this.y = y").unwrap_or_else(|| panic!("{out}"));
        assert!(field < parameter, "{out}");
        parses_as_module(&out);
    }

    #[test]
    fn plain_typescript_is_not_transformed() {
        assert!(
            transform(
                Path::new("input.ts"),
                "import type { T } from './types'\nexport const f = (x: T) => x\n",
            )
            .unwrap()
            .is_none()
        );
    }

    #[test]
    fn type_only_namespaces_are_not_transformed() {
        assert!(
            transform(
                Path::new("input.ts"),
                "namespace Types { export type T = number }\n",
            )
            .unwrap()
            .is_none()
        );
        assert!(
            transform(
                Path::new("input.ts"),
                "namespace Values { export const x = 1 }\n",
            )
            .unwrap()
            .is_some()
        );
    }

    #[test]
    fn keeps_imports_that_types_use() {
        let out = javascript(
            "import { T } from './types'\nenum Needed { Yes }\nexport const f = (x: T) => x\nexport { Needed }\n",
        );
        assert!(
            out.contains("from './types'") || out.contains("from \"./types\""),
            "{out}"
        );
        parses_as_module(&out);
    }
}
