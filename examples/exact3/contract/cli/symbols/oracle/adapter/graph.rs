mod pack;
use pack::Pack;

struct RawElement(String, Span, Option<String>, Vec<Attr>);

impl Resolver<'_> {
    fn raw_element(&mut self, tag: &str, span: Span, attrs: &[Attr]) {
        self.graph.raw.push(RawElement(
            tag.into(),
            span,
            self.component.map(|c| c.name.clone()),
            attrs.to_vec(),
        ));
    }
}

impl Graph {
    fn element_packet(&self, sources: &Sources) -> Pack {
        let mut p = Pack::default();
        p.word(self.editor as u32);
        p.count(self.raw.len());
        for RawElement(tag, span, component, attrs) in &self.raw {
            p.element(
                tag,
                *span,
                component.as_deref(),
                &sources.path(*span).to_string_lossy(),
                attrs,
            );
        }
        p
    }

    fn packet(
        &self,
        sources: &Sources,
        name: Option<&str>,
        errors: &[CompileError],
        elements: &[u8],
    ) -> Pack {
        let mut p = Pack::default();
        p.opt(name);
        p.count(self.definitions.len());
        p.count(self.references.len());
        p.count(self.shapes.len());
        p.count(errors.len());
        p.bytes(elements);
        for d in &self.definitions {
            p.string(d.kind);
            p.string(&d.name);
            p.opt(d.component.as_deref());
            p.opt(d.owner.as_deref());
            p.opt(d.ty.as_deref());
            p.string(&sources.path(d.span).to_string_lossy());
            p.span(d.span);
            match &d.writes {
                None => p.word(u32::MAX),
                Some(writes) => {
                    p.count(writes.len());
                    for s in writes {
                        p.string(s)
                    }
                }
            }
        }
        for r in &self.references {
            p.count(r.to);
            p.string(&sources.path(r.span).to_string_lossy());
            p.span(r.span);
        }
        for ((alone, name), (alias, body)) in &self.shapes {
            p.opt(alias.as_deref());
            p.opt(
                alone
                    .and_then(|i| sources.paths().get(i as usize))
                    .map(|p| p.to_string_lossy())
                    .as_deref(),
            );
            p.string(name);
            p.string(body);
        }
        for error in errors {
            p.string(&error.to_json());
        }
        p
    }
}
