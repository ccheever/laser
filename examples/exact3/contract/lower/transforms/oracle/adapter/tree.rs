use crate::projection::add;
use contract_syntax::{Attr, Expr, Node, Span};
const NONE: u32 = u32::MAX;

#[derive(Default)]
pub(crate) struct Tree {
    pub data: Vec<u8>,
    pub rows: Vec<u32>,
    pub attrs: Vec<u32>,
    pub exprs: Vec<Expr>,
    pub spans: Vec<Span>,
    pub original: Vec<Attr>,
}

fn word(n: usize) -> u32 {
    n.try_into().unwrap()
}

pub(crate) fn kind(node: &Node) -> u32 {
    match node {
        Node::Element { .. } => 0,
        Node::Use { .. } => 1,
        Node::Children { .. } => 2,
        Node::When { .. } => 3,
        Node::Each { .. } => 4,
        Node::Match { .. } => 5,
        Node::MatchArms { .. } => 6,
        Node::Empty(_) => 7,
        Node::Hole(_) => 8,
        Node::Let { .. } => 9,
        Node::WithStyle { .. } => 10,
        Node::Section { .. } => 11,
        Node::Slot { .. } => 12,
    }
}
fn child_count(n: &Node) -> usize {
    match n {
        Node::When { .. } | Node::Match { .. } => 2,
        Node::MatchArms { arms, .. } => arms.len(),
        Node::Children { .. } | Node::Empty(_) | Node::Hole(_) | Node::Slot { .. } => 0,
        _ => 1,
    }
}
impl Tree {
    pub fn from(view: &[Node], span: Span) -> Self {
        let mut t = Self::default();
        t.list(view, NONE, 0, span);
        t
    }
    pub fn put(&mut self, a: &Attr) -> u32 {
        let id = word(self.exprs.len());
        let (kind, payload) = match &a.value {
            Expr::Str(s, _) => (1, add(&mut self.data, s.as_bytes())),
            Expr::Bool(b, _) => (3, u32::from(*b)),
            Expr::None(_) => (4, 0),
            Expr::Template(..) => (2, 0),
            Expr::Ident(s, _) => (7, add(&mut self.data, s.as_bytes())),
            Expr::Typed(..) => (23, 0),
            _ => (99, 0),
        };
        self.attrs
            .extend([add(&mut self.data, a.name.as_bytes()), kind, payload, id]);
        self.exprs.push(a.value.clone());
        self.original.push(a.clone());
        id
    }
    fn list(&mut self, list: &[Node], parent: u32, arm: u32, span: Span) {
        let start = self.rows.len();
        let lid = word(start / 12);
        self.rows.extend([
            13,
            0,
            parent,
            arm,
            add(&mut self.data, b""),
            0,
            0,
            0,
            0,
            0,
            NONE,
            NONE,
        ]);
        self.spans.push(span);
        for n in list {
            let at = self.rows.len();
            let id = word(at / 12);
            let mut name = "";
            let mut instance = 0;
            let mut a: &[Attr] = &[];
            let mut pos: &[Expr] = &[];
            match n {
                Node::Element {
                    tag,
                    attrs,
                    instance: i,
                    positional,
                    ..
                } => {
                    name = tag;
                    instance = *i;
                    a = attrs;
                    pos = positional;
                }
                Node::Use { name: s, args, .. } => {
                    name = s;
                    a = args;
                }
                Node::Each { var, .. } => name = var,
                _ => {}
            }
            let first = word(self.attrs.len());
            for attr in a {
                self.put(attr);
            }
            let next = word(self.attrs.len());
            for e in pos {
                self.put(&Attr {
                    name: String::new(),
                    value: e.clone(),
                    span: e.span(),
                    written: false,
                });
            }
            self.rows.extend([
                kind(n),
                0,
                lid,
                0,
                add(&mut self.data, name.as_bytes()),
                instance,
                first,
                word(a.len()),
                next,
                word(pos.len()),
                NONE,
                NONE,
            ]);
            self.spans.push(n.span());
            for (i, children) in n.child_lists().take(child_count(n)).enumerate() {
                let sp = match n {
                    Node::MatchArms { arms, .. } => arms[i].span,
                    _ => n.span(),
                };
                self.list(children, id, word(i), sp);
            }
            self.rows[at + 1] = word(self.rows.len() / 12);
        }
        self.rows[start + 1] = word(self.rows.len() / 12);
    }
}

pub fn visit_mut(list: &mut [Node], id: &mut usize, f: &mut impl FnMut(usize, &mut Node)) {
    *id += 1;
    for n in list {
        let i = *id;
        *id += 1;
        for (children, _) in n.scoped_child_lists_mut() {
            visit_mut(children, id, f);
        }
        f(i, n);
    }
}
pub fn index(list: &[Node]) -> Vec<Option<&Node>> {
    fn walk<'a>(list: &'a [Node], dst: &mut Vec<Option<&'a Node>>) {
        dst.push(None);
        for n in list {
            dst.push(Some(n));
            for body in n.child_lists().take(child_count(n)) {
                walk(body, dst);
            }
        }
    }
    let mut dst = vec![];
    walk(list, &mut dst);
    dst
}

pub fn render(op: u32, left: &str, right: &str) -> String {
    let mut dst = vec![0; left.len() + right.len() + 32];
    let n = cl_ffi::cl_tx_render(op, left.as_bytes(), right.as_bytes(), &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
pub fn atom(op: u32) -> String {
    render(op, "", "")
}

// These encoders take valid opcodes only. For those inputs CL_NONE
// means the caller must lend more room. An ABI trap is a test failure.
pub(crate) fn encoded(mut emit: impl FnMut(&mut [u8]) -> Result<u32, cl_ffi::LaserError>) -> Vec<u8> {
    let mut dst = vec![0; 8];
    loop {
        let n = emit(&mut dst).expect("K encoder trapped");
        if n != u32::MAX {
            assert!(n as usize <= dst.len());
            dst.truncate(n as usize);
            return dst;
        }
        dst.resize(dst.len() * 2, 0);
    }
}
