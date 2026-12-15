pub(crate) fn tag(t: &Ty) -> u32 {
    match t {
        Ty::Enum(_) => 0,
        Ty::Id(..) => 1,
        Ty::TaggedEnum(_) => 2,
        Ty::Number => 3,
        Ty::String => 4,
        Ty::Bool => 5,
        Ty::Unit => 6,
        Ty::Option(_) => 7,
        Ty::List(_) => 8,
        Ty::BoundedList(..) => 9,
        Ty::Record(_) => 10,
        Ty::Action(_) => 11,
        Ty::Unknown => 12,
    }
}
use crate::Ty;

use crate::Shapes;
use contract_syntax::{Expr, Sequence, UnOp};
#[derive(Default)]
pub struct Tape {
    pub p: Vec<u32>,
    pub a: String,
}
impl Tape {
    pub fn word(&mut self, s: &str) -> [u32; 2] {
        let at = self.a.len() as u32;
        self.a.push_str(s);
        [at, s.len() as u32]
    }
    fn field(&mut self, t: &Ty) -> [u32; 6] {
        let [x, y] = self.word(&t.to_string());
        let (item, lo, n) = match t {
            Ty::List(i) | Ty::BoundedList(i, _) => {
                let [lo, n] = self.word(&i.to_string());
                (tag(i), lo, n)
            }
            _ => (12, 0, 0),
        };
        [tag(t), x, y, item, lo, n]
    }
    pub fn seq(q: &Sequence, sh: &Shapes) -> Self {
        let mut x = Self::default();
        let n = 1 + q.options.len();
        x.p.resize(3 + 9 * n, 0);
        x.p[0] = n as u32;
        for (i, (s, mut e)) in std::iter::once(("", &q.tracks))
            .chain(q.options.iter().map(|(s, e, _)| (s.as_str(), e)))
            .enumerate()
        {
            let at = 3 + 9 * i;
            let pair = x.word(s);
            x.p[at..at + 2].copy_from_slice(&pair);
            x.p[at + 2] = u32::MAX;
            x.p[at + 8] = x.p.len() as u32;
            loop {
                match e {
                    Expr::Number(v, _) => {
                        let bits = v.to_bits();
                        x.p.extend([1, bits as u32, (bits >> 32) as u32]);
                        break;
                    }
                    Expr::Unary(UnOp::Neg, inner, _) => {
                        x.p.push(2);
                        e = inner
                    }
                    _ => {
                        x.p.push(0);
                        break;
                    }
                }
            }
        }
        x.p[1] = x.p.len() as u32;
        x.p[2] = sh.map.len() as u32;
        for (name, fields) in &sh.map {
            let pair = x.word(name);
            x.p.extend(pair);
            x.p.push(fields.len() as u32);
            for (key, t) in fields {
                let pair = x.word(key);
                let f = x.field(t);
                x.p.extend(pair);
                x.p.extend(f)
            }
        }
        x
    }
    pub fn reply(&mut self, i: usize, t: &Ty) {
        let at = 5 + 9 * i;
        assert_eq!(self.p[at], u32::MAX);
        let f = self.field(t);
        self.p[at..at + 6].copy_from_slice(&f);
    }
}
use contract_syntax::{Expanded, Owner};
fn owner(o: Owner) -> [u32; 3] {
    match o {
        Owner::Root => [0, 0, 0],
        Owner::Instance => [1, 0, 0],
        Owner::Arm { tag, arm } => [2, tag, arm as u32],
    }
}
impl Tape {
    pub fn requests(ex: &Expanded) -> Self {
        let r = &ex.root;
        let mut x = Self::default();
        let n = r.derives.len() + ex.thunks.len();
        x.p.extend([
            0,
            r.states.len() as u32,
            n as u32,
            ex.requests.len() as u32,
            r.mutations.len() as u32,
            ex.owners.len() as u32,
            ex.state_instances.len() as u32,
            13 + 4 * n as u32,
            0,
            0,
            0,
            0,
            0,
        ]);
        x.p.resize(13 + 4 * (n + r.states.len()), 0);
        let aliases = r
            .derives
            .iter()
            .map(|d| (&d.name, &d.expr))
            .chain(ex.thunks.iter().map(|t| (&t.name, &t.expr)));
        for (i, (name, e)) in aliases
            .chain(r.states.iter().map(|s| (&s.name, &s.expr)))
            .enumerate()
        {
            let [lo, len] = x.word(name);
            let start = x.p.len() as u32;
            for part in e.walk() {
                if let Expr::Ident(id, _) = part {
                    let [a, b] = x.word(id);
                    x.p.extend([1, a, b])
                } else {
                    x.p.extend([0, 0, 0])
                }
            }
            let end = x.p.len() as u32;
            x.p[13 + i * 4..17 + i * 4].copy_from_slice(&[lo, len, start, end])
        }
        x.p[8] = x.p.len() as u32;
        for &o in &ex.owners {
            x.p.extend(owner(o))
        }
        x.p[9] = x.p.len() as u32;
        x.p.extend(&ex.state_instances);
        x.p[10] = x.p.len() as u32;
        for i in &ex.instances {
            let [a, b] = x.word(&i.component);
            x.p.extend([a, b, i.span.is_some() as u32])
        }
        x.p[11] = x.p.len() as u32;
        for (name, (o, i)) in &ex.requests {
            let pair = x.word(name);
            x.p.extend(pair);
            x.p.extend(owner(*o));
            x.p.push(*i)
        }
        x.p[12] = x.p.len() as u32;
        for m in &r.mutations {
            let pair = x.word(&m.name);
            x.p.extend(pair)
        }
        x
    }
}
use crate::{Ref, Scope, Stdlib};
use contract_syntax::{Action, Span};
pub fn binding(r: Ref) -> u32 {
    match r {
        Ref::Action(_) => 1,
        Ref::Prop(_) => 2,
        _ => 0,
    }
}
pub fn spine(mut t: &Ty, p: &mut Vec<u32>) {
    loop {
        p.push(tag(t));
        t = match t {
            Ty::Option(t) | Ty::List(t) | Ty::BoundedList(t, _) => t,
            _ => break,
        }
    }
}
pub fn conflict(a: &Ty, b: &Ty) -> Vec<u32> {
    let mut p = vec![0];
    spine(a, &mut p);
    p[0] = p.len() as u32;
    spine(b, &mut p);
    p
}
pub fn capture_target(r: Ref, sc: &Scope) -> Vec<u32> {
    let mut p = vec![
        2,
        binding(r),
        match r {
            Ref::Action(i) => i,
            _ => 0,
        },
    ];
    if let Some(v) = sc.action_captures.as_deref() {
        p.extend(v.iter().map(|&x| x as u32))
    }
    p
}
impl Tape {
    pub fn captures(actions: &[Action], mode: u32) -> Self {
        let mut x = Self::default();
        x.p.extend([mode, actions.len() as u32]);
        for a in actions {
            x.p.push(a.params.len() as u32);
            for p in &a.params {
                let pair = x.word(&p.name);
                x.p.extend(pair)
            }
        }
        x
    }
    pub fn token(neg: bool, e: &Expr, minus: Span, sc: &Scope) -> Self {
        let mut x = Self::default();
        x.p.extend([
            neg as u32,
            matches!(e, Expr::Ident(..)) as u32,
            e.span().line,
            minus.line,
        ]);
        for frame in &sc.frames {
            for (s, _, _) in &frame.names {
                let pair = x.word(s);
                x.p.extend(pair)
            }
        }
        x
    }
    pub fn unknown(sc: &Scope, sh: &Shapes) -> Self {
        let mut x = Self::default();
        x.p.extend([sh.routes.is_some() as u32, sh.fns.len() as u32, 0]);
        for key in sh.fns.keys() {
            let pair = x.word(key);
            x.p.extend(pair)
        }
        for frame in &sc.frames {
            for (key, _, _) in &frame.names {
                let (r, t) = sc.lookup(key).unwrap();
                let pair = x.word(key);
                x.p.extend(pair);
                x.p.extend([binding(r), tag(t)]);
                x.p[2] += 1
            }
        }
        x.p.extend(
            Stdlib::ALL
                .iter()
                .map(|&f| crate::routes::needs_routes(f) as u32),
        );
        x
    }
}
