#[derive(Default)]
struct EditRemoval {
    nodes: Vec<u32>,
    attrs: Vec<u32>,
    names: Vec<u8>,
}

impl EditRemoval {
    fn new(file: &File) -> Self {
        let mut rows = Self::default();
        for component in file.components.iter().chain(&file.members) {
            rows.project(&component.view);
        }
        rows
    }

    fn project(&mut self, list: &[Node]) {
        let mut links = Vec::with_capacity(list.len());
        for node in list {
            let (kind, attrs): (u32, &[Attr]) = match node {
                Node::Element { attrs, .. } => (1, attrs),
                Node::Use { args, .. } => (2, args),
                _ => (0, &[]),
            };
            let span = node.span();
            links.push(self.nodes.len() + 5);
            self.nodes.extend([
                span.line,
                span.col,
                span.end_col,
                span.source_id,
                kind,
                0,
                (self.attrs.len() / 3).try_into().unwrap(),
                attrs.len().try_into().unwrap(),
            ]);
            for attr in attrs {
                self.attrs.extend([
                    u32::from(attr.written),
                    self.names.len().try_into().unwrap(),
                    attr.name.len().try_into().unwrap(),
                ]);
                self.names.extend(attr.name.as_bytes());
            }
            for children in node.child_lists() {
                self.project(children);
            }
        }
        for at in links {
            self.nodes[at] = (self.nodes.len() / 8).try_into().unwrap();
        }
    }
}
