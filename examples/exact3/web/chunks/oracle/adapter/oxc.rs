use oxc_ast::AstKind;
use oxc_span::GetSpan;

// Wire format for Oxc query results, one byte span and three scalars
// per row. Only spans inside the source are relative to their module.
#[derive(Default)]
pub(super) struct Free {
    store: Vec<u8>,
    rows: Vec<[u32; 6]>,
}

impl Free {
    fn row(&mut self, tag: u32, text: &str, a: u32, b: u32, c: u32) {
        let start = self.store.len();
        self.store.extend_from_slice(text.as_bytes());
        self.rows.push([
            tag,
            start.try_into().unwrap(),
            text.len().try_into().unwrap(),
            a,
            b,
            c,
        ]);
    }

    fn module(&mut self, source: &str) {
        self.row(0, source, 0, 0, 0);
        let allocator = oxc_allocator::Allocator::default();
        let parsed =
            oxc_parser::Parser::new(&allocator, source, oxc_span::SourceType::mjs()).parse();
        for d in parsed.diagnostics.iter() {
            self.row(7, &d.message, d.severity as u32, 0, 0);
            for (tag, field) in [
                (8, &d.help),
                (9, &d.note),
                (10, &d.code.scope),
                (11, &d.code.number),
                (12, &d.url),
            ] {
                self.row(
                    tag,
                    field.as_deref().unwrap_or_default(),
                    field.is_some() as u32,
                    0,
                    0,
                );
            }
            for label in &d.labels {
                self.row(
                    13,
                    label.label().unwrap_or_default(),
                    label.offset(),
                    label.offset() + label.len(),
                    label.primary() as u32 + 2 * label.label().is_some() as u32,
                );
            }
        }
        if !parsed.diagnostics.is_empty() {
            return;
        }
        let built = oxc_semantic::SemanticBuilder::new()
            .with_build_nodes(true)
            .build(&parsed.program);
        let nodes = built.semantic.nodes();
        let scopes = built.semantic.scoping();
        for node in nodes.iter() {
            if let AstKind::Function(f) = node.kind() {
                if let Some(scope) = f.scope_id.get() {
                    self.row(1, "", scope.index() as u32, 0, 0);
                }
            }
        }
        for (scope, bindings) in scopes.iter_bindings() {
            for (name, &symbol) in bindings {
                self.row(2, name.as_str(), scope.index() as u32, 0, 0);
                for &id in scopes.get_resolved_reference_ids(symbol) {
                    self.row(3, "", scopes.get_reference(id).is_write() as u32, 0, 0);
                }
            }
        }
        for name in scopes.symbol_names() {
            self.row(4, name, 0, 0, 0);
        }
        for (name, ids) in scopes.root_unresolved_references() {
            for &id in ids {
                let r = scopes.get_reference(id);
                let node = r.node_id();
                let (kind, shorthand) = match nodes.parent_kind(node) {
                    AstKind::ObjectProperty(p) => (1, p.shorthand),
                    AstKind::AssignmentTargetPropertyIdentifier(_) => (2, false),
                    _ => (0, false),
                };
                self.row(
                    5,
                    name.as_str(),
                    nodes.kind(node).span().start,
                    kind,
                    shorthand as u32 + 2 * r.is_write() as u32,
                );
            }
        }
    }

    fn helpers(&mut self, required: &[&str]) {
        for name in required {
            self.row(6, name, 0, 0, 0);
        }
    }
}
