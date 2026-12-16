fn hide_packet(h: &Shadow, span: Span, target: &Definition) -> super::Pack {
    let mut p = super::Pack::default();
    p.string(&h.name);
    p.opt(h.component.as_deref());
    p.word(h.site.unwrap_or(u32::MAX));
    p.word(span.source_id);
    p.string(target.kind);
    p.string(&target.name);
    p.opt(target.component.as_deref());
    p
}
fn shadow_packet(file: &File, source: u32, h: &Hidden) -> super::Pack {
    let mut p = super::Pack::default();
    p.word(source);
    p.opt(h.component.as_deref());
    p.count(file.components.len());
    for c in &file.components {
        p.string(&c.name);
        p.opt(c.params.identity.as_deref());
        p.word(c.span.source_id);
        p.count(
            c.states.len()
                + c.derives.len()
                + c.actions.len()
                + c.resources.len()
                + c.mutations.len()
                + c.tasks.len(),
        );
        for span in c
            .states
            .iter()
            .chain(&c.derives)
            .map(|x| x.span)
            .chain(c.actions.iter().map(|x| x.span))
            .chain(c.resources.iter().map(|x| x.span))
            .chain(c.mutations.iter().map(|x| x.span))
            .chain(c.tasks.iter().map(|x| x.span))
        {
            p.word(span.source_id);
        }
    }
    p
}

fn declaration_packet(file: &File, span: Span) -> super::Pack {
    let mut p = super::Pack::default();
    p.span(span);
    p.count(file.shapes.len() + file.fns.len() + file.data_decls().len());
    for at in file
        .shapes
        .iter()
        .map(|x| x.span)
        .chain(file.fns.iter().map(|x| x.span))
        .chain(file.data_decls().iter().map(|x| x.span))
    {
        p.span(at)
    }
    p
}

fn source_packet(sources: &Sources) -> super::Pack {
    let mut p = super::Pack::default();
    p.count(sources.paths().len());
    for path in sources.paths() {
        let mut key = Vec::new();
        for part in path.components() {
            let bytes = part.as_os_str().as_encoded_bytes();
            key.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
            key.extend(bytes);
        }
        p.bytes(&key);
        if let Some(ext) = path.extension() {
            p.bytes(ext.as_encoded_bytes());
        } else {
            p.word(u32::MAX);
        }
    }
    p
}
