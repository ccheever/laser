// Serialize each node and list, including empty match arms. Keep borrowed
// handles solely to translate the returned indices to their source types.
struct AnatomyView<'a> {
    nodes: Vec<Option<&'a Node>>,
    names: Vec<String>,
    spans: Vec<Span>,
    data: Vec<u32>,
    payload: Vec<u32>,
}

impl<'a> AnatomyView<'a> {
    fn name(&mut self, s: &str) -> u32 {
        let id = self.names.iter().position(|t| t == s).unwrap_or_else(|| {
            self.names.push(s.to_owned());
            self.names.len()-1
        });
        u32::try_from(id).unwrap()
    }

    fn span(&mut self, span: Span) -> u32 {
        let id = self.spans.iter().position(|t| *t == span).unwrap_or_else(|| {
            self.spans.push(span);
            self.spans.len()-1
        });
        u32::try_from(id).unwrap()
    }

    fn new(root: &'a [Node]) -> Self {
        fn count(n: usize) -> u32 { u32::try_from(n).unwrap() }
        let mut v = Self {
            nodes: vec![], names: vec!["text".into(),"id".into()], spans: vec![],
            data: vec![], payload: vec![],
        };
        enum Event<'a> {
            List(&'a [Node], Vec<String>),
            Item(&'a Node),
        }
        let mut stack = vec![Event::List(root, vec![])];
        while let Some(event) = stack.pop() {
            let start = count(v.payload.len());
            let n = match event {
                Event::List(items, binds) => {
                    for s in binds {
                        let id = v.name(&s);
                        v.payload.push(id);
                    }
                    v.data.extend([13,count(items.len()),0,0,start,count(v.payload.len()),0]);
                    v.nodes.push(None);
                    stack.extend(items.iter().rev().map(Event::Item));
                    continue;
                }
                Event::Item(n) => n,
            };
            v.nodes.push(Some(n));
            let mut name = u32::MAX;
            let mut pos = 0;
            let (kind, arity) = match n {
                Node::Element {tag,attrs,positional,..} => {
                    name = v.name(tag);
                    pos = count(positional.len());
                    for a in attrs {
                        let k = v.name(&a.name);
                        let lit = match &a.value {
                            Expr::Str(s,_) => v.name(s),
                            _ => u32::MAX,
                        };
                        v.payload.extend([k,lit]);
                    }
                    (0,1)
                }
                Node::Use {name: used,..} => { name = v.name(used); (1,1) }
                Node::Children {..} => (2,0),
                Node::When {..} => (3,2),
                Node::Each {..} => (4,1),
                Node::Match {..} => (5,2),
                Node::MatchArms {arms,..} => (6,arms.len()),
                Node::Empty(_) => (7,0),
                Node::Hole(_) => (8,0),
                Node::Let {..} => (9,1),
                Node::WithStyle {..} => (10,1),
                Node::Section {..} => (11,1),
                Node::Slot {..} => (12,0),
            };
            let span = v.span(n.span());
            v.data.extend([kind,count(arity),name,span,start,count(v.payload.len()),pos]);
            // The fixed-pair iterator pads absent arms with empty slices.
            let lists: Vec<_> = n.scoped_child_lists().take(arity).collect();
            for (items,binds) in lists.into_iter().rev() {
                stack.push(Event::List(items,binds.iter().map(String::from).collect()));
            }
        }
        v
    }
}
