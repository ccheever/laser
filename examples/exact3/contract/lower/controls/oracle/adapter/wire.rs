use crate::{LowerError, Lowerer};
use contract_syntax::{Attr, Expr, Node, Span, TemplatePart, UnOp};

#[derive(Default)]
pub(crate) struct Packet {
    pub blame_from: usize,
    op: u32,
    pub data: Vec<u8>,
    pub spans: Vec<(usize, Span)>,
}
pub(crate) fn u(data: &[u8]) -> usize {
    u32::from_le_bytes(data[..4].try_into().unwrap()) as usize
}
pub(crate) fn text(data: &[u8]) -> String {
    String::from_utf8(data.to_vec()).unwrap()
}
impl Packet {
    pub fn new(tag: &str, flag: u8, arg: &str, attrs: &[Attr], span: Span) -> Self {
        Self::project(0, tag, flag, arg, attrs, span)
    }
    pub fn project(op: u32, tag: &str, flag: u8, arg: &str, attrs: &[Attr], span: Span) -> Self {
        let mut p = Self {
            op,
            ..Self::default()
        };
        p.open(flag, tag, span);
        p.atom(0, arg, span);
        p.attrs(attrs, &[]);
        p
    }
    pub fn open(&mut self, k: u8, s: &str, span: Span) -> usize {
        let loan = private_loan(self.op, s);
        let bytes = loan.as_deref().unwrap_or(s.as_bytes());
        let i = self.data.len();
        self.spans.push((i, span));
        self.data.extend([0, 0, 0, 0, k]);
        self.data.extend(
            u32::try_from(bytes.len())
                .expect("unprojected syntax atom exceeds u32")
                .to_le_bytes(),
        );
        self.data.extend_from_slice(bytes);
        i
    }
    pub fn close(&mut self, i: usize) {
        let n = u32::try_from(self.data.len())
            .expect("projected occurrence tree exceeds u32")
            .to_le_bytes();
        self.data[i..i + 4].copy_from_slice(&n)
    }
    pub fn atom(&mut self, k: u8, s: &str, span: Span) {
        let i = self.open(k, s, span);
        self.close(i)
    }
    pub fn expr(&mut self, e: &Expr) {
        use Expr::*;
        let sp = e.span();
        let k = match e {
            Str(s, _) => return self.atom(1, s, sp),
            Ident(s, _) => return self.atom(2, s, sp),
            Call(s, ..) => return self.atom(3, s, sp),
            Ternary(..) => 4,
            Let { .. } => 5,
            None(..) => 6,
            Match { .. } => 7,
            Typed(..) => 8,
            EnumMatch { .. } => 9,
            Number(n, _) => return self.atom(10, &n.to_string(), sp),
            Unary(UnOp::Neg, _, _) => 11,
            Template(parts, _) => {
                return self.atom(
                    12,
                    match parts.first() {
                        Option::Some(TemplatePart::Text(s)) => s,
                        _ => "",
                    },
                    sp,
                );
            }
            _ => 0,
        };
        let i = self.open(k, "", sp);
        match e {
            Ternary(_, a, b, _)
            | Match {
                some: a, none: b, ..
            } => {
                self.expr(a);
                self.expr(b);
            }
            Let { body, .. } | Typed(body, ..) | Unary(UnOp::Neg, body, _) => self.expr(body),
            EnumMatch { arms, .. } => {
                for arm in arms {
                    self.expr(&arm.body)
                }
            }
            _ => {}
        }
        self.close(i)
    }
    pub fn attrs(&mut self, attrs: &[Attr], class: &[Attr]) {
        self.attr_list(attrs, class, None);
    }
    fn attr_list(&mut self, attrs: &[Attr], class: &[Attr], error: Option<LowerError>) {
        let i = self.open(0, "", Span::default());
        if let Some(e) = error {
            let j = self.open(4, e.id, e.span);
            self.atom(1, &e.message, e.span);
            self.close(j);
        }
        for (c, a) in class
            .iter()
            .map(|a| (2, a))
            .chain(attrs.iter().map(|a| (0, a)))
        {
            let j = self.open(c + u8::from(a.written), &a.name, a.span);
            self.expr(&a.value);
            self.close(j);
        }
        self.close(i)
    }
    pub fn nodes(&mut self, nodes: &[Node], lower: Option<&Lowerer<'_>>, omit: bool) {
        let i = self.open(0, "", Span::default());
        for node in nodes {
            if let Node::Element {
                tag,
                attrs,
                children,
                positional,
                span,
                ..
            } = node
            {
                let p = self.open(1, tag, *span);
                let stripped = lower
                    .filter(|_| omit)
                    .and_then(|l| l.without_inherited(attrs));
                let attrs = stripped.as_deref().unwrap_or(attrs);
                match lower.map(|l| l.class_rows(attrs)) {
                    Some(Err(e)) if omit => self.attr_list(attrs, &[], Some(e)),
                    Some(Ok(Some((_, class)))) => self.attrs(attrs, &class),
                    _ => self.attrs(attrs, &[]),
                }
                let pos = self.open(0, "", *span);
                for e in positional {
                    self.expr(e)
                }
                self.close(pos);
                self.nodes(children, lower, omit);
                self.close(p);
            } else {
                let kind = match node {
                    Node::When { .. } => 2,
                    Node::Match { .. } => 3,
                    Node::MatchArms { .. } => 4,
                    Node::Let { .. } => 5,
                    Node::WithStyle { .. } => 6,
                    Node::Section { .. } => 7,
                    Node::Each { .. } => 8,
                    Node::Use { .. } => 9,
                    Node::Children { .. } => 10,
                    Node::Slot { .. } => 11,
                    _ => 12,
                };
                let p = self.open(kind, "", node.span());
                for list in node.child_lists() {
                    self.nodes(list, lower, omit)
                }
                self.close(p)
            }
        }
        self.close(i)
    }
}
impl Packet {
    pub fn attr_index(&self, pos: usize) -> usize {
        let arg = 9 + u(&self.data[5..]);
        let mut i = u(&self.data[arg..]) + 9;
        let mut n = 0;
        while i < pos {
            n += 1;
            i = u(&self.data[i..]);
        }
        assert_eq!(i, pos);
        n
    }
}
pub const KINDS: [Option<&str>; 10] = [
    None,
    Some("button"),
    Some("select"),
    Some("checkbox"),
    Some("radio"),
    Some("file"),
    Some("range"),
    Some("date"),
    Some("time"),
    Some("datetime-local"),
];
pub const CONTEXT: [Option<&str>; 5] = [
    None,
    Some("a `canvas`"),
    Some("a native button"),
    Some("a custom `button`"),
    Some("a menu row (put the button directly in the popover or its section)"),
];
pub fn context(s: Option<&str>) -> u8 {
    u8::try_from(CONTEXT.iter().position(|v| *v == s).unwrap()).unwrap()
}
impl Packet {
    pub fn span(&self, i: usize) -> Span {
        self.spans.iter().find(|(p, _)| *p == i).unwrap().1
    }
}
impl Packet {
    pub fn native(&mut self, lower: &Lowerer<'_>, _attrs: &[Attr], children: &[Node]) {
        self.nodes(children, Some(lower), true);
        let at = self.open(0, "", Span::default());
        for ic in &lower.cx.icons {
            self.atom(0, &ic.name, Span::default())
        }
        self.close(at);
        let at = self.open(0, "", Span::default());
        for (name, props) in &lower.keyframes {
            let i = self.open(0, name, Span::default());
            for prop in props {
                self.atom(*prop as u8, "", Span::default());
            }
            self.close(i);
        }
        self.close(at);
    }
}
