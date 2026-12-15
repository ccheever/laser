use super::Collections;
use contract_syntax::{BinOp, Expanded, Expr, File, Node, Span};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Loan {
    pub p: Vec<u32>,
    pub pool: String,
    pub sites: Vec<Span>,
    ids: BTreeMap<Span, u32>,
}
enum Event<'a> {
    List(&'a [Node], u32, u32),
    Node(&'a Node, u32),
    EndNode,
    EndList(usize),
}
impl Loan {
    fn id(&mut self, s: Span) -> u32 {
        if let Some(i) = self.ids.get(&s) {
            return *i;
        }
        self.sites.push(s);
        let i = self.sites.len() as u32;
        self.ids.insert(s, i);
        i
    }
    fn name(&mut self, n: &str) {
        self.p.extend([self.pool.len() as u32, n.len() as u32]);
        self.pool.push_str(n)
    }
    fn term(&mut self, expr: &Expr) {
        match expr {
            Expr::Member(obj, field, _) => {
                if let Expr::Ident(name, _) = obj.as_ref() {
                    self.p.push(2);
                    self.name(name);
                    self.name(field);
                    return;
                }
            }
            Expr::Str(..) => {
                self.p.extend([1, 0, 0, 0, 0]);
                return;
            }
            _ => {}
        }
        self.p.extend([0; 5])
    }
    fn node(&mut self, n: &Node, x: &Expanded) {
        let at = self.p.len();
        self.p.extend([2, 0]);
        match n {
            Node::Each {
                var,
                list,
                key,
                tag,
                ..
            } => {
                self.p.push(1);
                self.name(var);
                let span = self.id(list.span());
                let instance = x.region_instances.get(tag).copied().unwrap_or(u32::MAX);
                let (kind, name, args) = match list {
                    Expr::Ident(n, _) => (1, n.as_str(), &[][..]),
                    Expr::Call(n, args, _) => (2, n.as_str(), args.as_slice()),
                    _ => (0, "", &[][..]),
                };
                self.p.extend([kind, span, instance]);
                self.name(name);
                self.p.push(args.len() as u32);
                if let Some(Expr::Ident(n, _)) = args.first() {
                    self.p.push(1);
                    self.name(n)
                } else {
                    self.p.extend([0; 3])
                }
                self.term(key)
            }
            Node::When { cond, .. } => {
                self.p.push(2);
                if let Expr::Binary(op, left, right, _) = cond {
                    self.p.push((*op == BinOp::Eq) as u32);
                    self.term(left);
                    self.term(right)
                } else {
                    self.p.extend([0; 11])
                }
            }
            Node::Match { some, .. } => {
                self.p.push(3);
                self.name(&some.0)
            }
            Node::MatchArms { .. } => self.p.push(4),
            _ => self.p.push(0),
        }
        self.p[at + 1] = (self.p.len() - at) as u32
    }
    // Preserve empty arms, their ordinal and the enclosing list boundary.
    fn walk(&mut self, nodes: &[Node], expanded: Option<&Expanded>) {
        let mut stack = vec![Event::List(nodes, 0, 0)];
        let mut boundary = vec![];
        while let Some(event) = stack.pop() {
            match event {
                Event::List(nodes, i, parent) => {
                    if expanded.is_some() {
                        self.p.extend([0, i]);
                    }
                    stack.push(Event::EndList(boundary.len()));
                    for node in nodes.iter().rev() {
                        stack.push(Event::Node(node, parent));
                    }
                }
                Event::Node(node, parent) => {
                    let row = self.p.len() as u32;
                    if let Some(x) = expanded {
                        self.node(node, x);
                        stack.push(Event::EndNode)
                    } else {
                        let at = self.id(node.span());
                        let each = if let Node::Each { list, .. } = node {
                            self.id(list.span())
                        } else {
                            0
                        };
                        boundary.push(self.p.len() + 1);
                        self.p.extend([parent, 0, at, each]);
                        if let Node::Use { name, .. } = node {
                            self.p.push(1);
                            self.name(name)
                        } else {
                            self.p.extend([0; 3])
                        }
                    }
                    let children = node.child_lists().collect::<Vec<_>>();
                    for (i, v) in children.into_iter().enumerate().rev() {
                        stack.push(Event::List(v, i as u32, row));
                    }
                }
                Event::EndNode => self.p.push(3),
                Event::EndList(start) => {
                    if expanded.is_some() {
                        self.p.push(1);
                    }
                    let end = self.p.len() as u32;
                    for at in boundary.drain(start..) {
                        self.p[at] = end;
                    }
                }
            }
        }
    }
    pub fn new(c: &Collections, x: &Expanded, f: &File) -> Self {
        let mut v = Self::default();
        v.p.extend([
            c.reads.len() as u32,
            x.instances.len() as u32,
            f.fns.len() as u32,
            0,
            0,
            f.routes.is_some() as u32,
        ]);
        v.name(f.routes.as_ref().map_or("", |r| r.slot.as_str()));
        for &at in &c.reads {
            let i = v.id(at);
            v.p.push(i)
        }
        for item in &x.instances {
            let s = item.span.map_or(0, |s| v.id(s));
            v.p.extend([item.parent.unwrap_or(u32::MAX), s]);
        }
        for fun in &f.fns {
            v.name(&fun.name)
        }
        let start = v.p.len();
        for component in &f.components {
            v.walk(&component.view, None)
        }
        v.p[3] = ((v.p.len() - start) / 7) as u32;
        v.walk(&x.root.view, Some(x));
        v.p[4] = v.sites.len() as u32;
        for i in 0..v.sites.len() {
            v.name(&v.sites[i].to_string());
        }
        v
    }
}
