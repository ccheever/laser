// Opaque handles in a one-level contract/syntax publication. All offsets
// into the original Rust values are supplied before K starts walking.
use super::pack::{size, Packet};
use contract_syntax::{ast::vnext::MatchPattern, Expr, TemplatePart};

#[derive(Default)]
pub struct Shallow<'a> {
    pub data: Packet,
    pub children: Vec<&'a Expr>,
    pub names: Vec<&'a str>,
}
impl<'a> Shallow<'a> {
    fn name(&mut self, s: &'a str) -> u32 {
        self.names.push(s);
        size(self.names.len() - 1)
    }
    fn names(&mut self, items: &'a [String]) -> u32 {
        let list = items.iter().map(|s| self.name(s)).collect();
        self.data.list(list)
    }
    fn child(&mut self, c: &'a Expr) -> u32 {
        self.children.push(c);
        size(self.children.len() - 1)
    }
    fn children(&mut self, items: &'a [Expr]) -> u32 {
        let list = items.iter().map(|e| self.child(e)).collect();
        self.data.list(list)
    }
    pub fn arm(&mut self, pattern: &'a MatchPattern, value: u32) -> u32 {
        let (tag, fields) = match pattern {
            MatchPattern::Variant { bindings, .. } => (0, vec![0, 0, self.names(bindings)]),
            MatchPattern::StrLits(lits) => (1, vec![self.names(lits)]),
            MatchPattern::Wildcard => (2, vec![]),
        };
        let id = self.data.row(80, tag, &fields);
        self.data.row(81, 0, &[id, value, 0])
    }
    pub fn expr(&mut self, e: &'a Expr) {
        use Expr::*;
        let (tag, fields) = match e {
            Number(..) => (0, vec![]),
            Str(..) => (1, vec![]),
            Template(parts, _) => {
                let list = parts
                    .iter()
                    .map(|p| match p {
                        TemplatePart::Text(_) => self.data.row(59, 0, &[0]),
                        TemplatePart::Expr(e) => {
                            let id = self.child(e);
                            self.data.row(59, 1, &[id])
                        }
                    })
                    .collect();
                (2, vec![self.data.list(list)])
            }
            Bool(..) => (3, vec![]),
            None(..) => (4, vec![]),
            List(xs, _) => (5, vec![self.children(xs)]),
            Some(a, _) => (6, vec![self.child(a)]),
            Ident(..) => (7, vec![]),
            Member(a, ..) => (8, vec![self.child(a)]),
            RecordUpdate { base, fields, .. } => (9, vec![self.child(base), self.children(fields)]),
            Call(_, xs, _) => (10, vec![0, self.children(xs)]),
            NamedArg(_, a, _) => (11, vec![0, self.child(a)]),
            Unary(_, a, _) => (12, vec![0, self.child(a)]),
            Binary(_, a, b, _) => (13, vec![0, self.child(a), self.child(b)]),
            Ternary(a, b, c, _) => (14, vec![self.child(a), self.child(b), self.child(c)]),
            Match {
                subject,
                var,
                some,
                none,
                ..
            } => (
                15,
                vec![
                    self.child(subject),
                    self.name(var),
                    self.child(some),
                    self.child(none),
                ],
            ),
            ParseId { expr, .. } => (16, vec![0, 0, self.child(expr)]),
            EnumVariant { args, .. } => (17, vec![0, 0, self.children(args)]),
            EnumMatch {
                subject,
                outcome,
                arms,
                ..
            } => {
                let subject = self.child(subject);
                let outcome = outcome
                    .as_ref()
                    .map(|o| {
                        let gate = o.gate.as_ref().map(|g| self.child(g)).unwrap_or(u32::MAX);
                        self.data.row(79, 0, &[0, 0, gate])
                    })
                    .unwrap_or(u32::MAX);
                let list = arms
                    .iter()
                    .map(|a| {
                        let value = self.child(&a.body);
                        self.arm(&a.pattern, value)
                    })
                    .collect();
                (18, vec![subject, outcome, self.data.list(list)])
            }
            Hole(..) => (19, vec![]),
            OutcomeIs { subject, .. } => (20, vec![self.child(subject)]),
            Arrow { params, body, .. } => (21, vec![self.names(params), self.child(body)]),
            Let {
                name, value, body, ..
            } => (
                22,
                vec![self.name(name), self.child(value), self.child(body)],
            ),
            Typed(a, ..) => (23, vec![self.child(a)]),
        };
        self.data.row(58, tag, &fields);
    }
}
