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
pub fn invocation(name: &str, args: &[Expr], sc: &Scope, sh: &Shapes) -> [u32; 13] {
    let user = sh.fns.get(name);
    let (r, t) = sc.lookup(name).map_or((0, 12), |(r, t)| {
        (
            match binding(r) {
                0 => 3,
                id => id,
            },
            tag(t),
        )
    });
    let f = Stdlib::from_name(name);
    [
        user.is_some() as u32,
        crate::strings::is_text_call(name, sc) as u32,
        crate::records::is_record_call(name, sh) as u32,
        u32::MAX,
        u32::MAX,
        r,
        t,
        f.is_some() as u32,
        f.is_some_and(crate::lists::is_list_op) as u32,
        args.len() as u32,
        user.map_or(0, |v| v.0.len()) as u32,
        f.map_or(0, |v| v.min_arity()) as u32,
        f.map_or(0, |v| v.params().len()) as u32,
    ]
}
pub fn spec_arg(i: usize, arg: &Expr) -> [u32; 2] {
    [
        i as u32,
        match arg {
            Expr::Str(..) => 1,
            Expr::Number(..) => 2,
            _ => 0,
        },
    ]
}
pub fn style(args: &[Expr]) -> &str {
    match args.get(1) {
        Some(Expr::Str(s, _)) => s,
        _ => "",
    }
}
use contract_syntax::Stmt;
impl Tape {
    pub fn values(mode: u32, cmd: &str, items: &[&Expr], sc: &Scope, sh: &Shapes) -> Self {
        let mut x = Self::default();
        let lookup = |name: &str| {
            sc.lookup(name)
                .map_or((0, 12), |(r, t)| (binding(r), tag(t)))
        };
        let (r, t) = lookup(cmd);
        x.p.extend([mode, r, t, items.len() as u32]);
        for e in items {
            let (kind, n, route) = match e {
                Expr::Ident(n, _) => (1, n.as_str(), false),
                Expr::Call(n, args, _) => {
                    (2, n.as_str(), crate::routes::value_call(n, args, sc, sh))
                }
                _ => (0, "", false),
            };
            let (r, t) = lookup(n);
            let [a, b] = x.word(n);
            x.p.extend([
                kind,
                r,
                t,
                sh.fns.contains_key(n) as u32,
                route as u32,
                a,
                b,
                u32::MAX,
            ])
        }
        x
    }
    pub fn statement<'a>(s: &'a Stmt, sc: &Scope, sh: &Shapes) -> (Self, Vec<&'a Expr>) {
        let (mode, key, exprs): (u32, &str, &[Expr]) = match s {
            Stmt::Let { expr, .. }
            | Stmt::Assign { expr, .. }
            | Stmt::If { cond: expr, .. }
            | Stmt::Match { subject: expr, .. }
            | Stmt::MatchArms { subject: expr, .. } => (2, "", std::slice::from_ref(expr)),
            Stmt::Command { name, args, .. } => (1, name, args),
            Stmt::Send { args, .. } => (2, "", args),
            Stmt::Call { args, .. } => (3, "", args),
            _ => (3, "", &[]),
        };
        let v = exprs.iter().flat_map(Expr::walk).collect::<Vec<_>>();
        (Self::values(mode, key, &v, sc, sh), v)
    }
    pub fn inferred(&mut self, i: usize, t: &Ty) {
        let index = 11 + 8 * i;
        assert_eq!(self.p[index], u32::MAX);
        self.p[index] = self.p.len() as u32;
        spine(t, &mut self.p)
    }
}
pub fn binding_rows(
    stmt: &Stmt,
    lifted: bool,
    ci: Option<usize>,
    captures: usize,
    types: usize,
    inner: usize,
) -> [u32; 13] {
    let Stmt::Call {
        binding,
        authored,
        curried,
        args,
        ..
    } = stmt
    else {
        return [2; 13];
    };
    [
        1,
        lifted as u32,
        binding.is_some() as u32,
        binding.map_or(0, |s| s.line),
        ci.is_some() as u32,
        captures as u32,
        types as u32,
        *authored as u32,
        *curried as u32,
        args.len() as u32,
        1,
        inner as u32,
        0,
    ]
}
pub fn prop_rows(params: Option<&[Ty]>, n: usize) -> [u32; 13] {
    [
        0,
        0,
        0,
        0,
        1,
        0,
        params.map_or(0, |v| v.len()) as u32,
        n as u32,
        0,
        n as u32,
        params.is_some() as u32,
        0,
        0,
    ]
}
pub fn kind(s: &Stmt) -> u32 {
    match s {
        Stmt::Let { .. } => 1,
        Stmt::Assign { .. } => 2,
        Stmt::Command { .. } => 3,
        Stmt::Call { .. } => 4,
        Stmt::Send { .. } => 5,
        Stmt::More { .. } => 6,
        Stmt::Retry { .. } => 7,
        Stmt::Refresh { .. } => 8,
        Stmt::If { .. } => 9,
        Stmt::Match { .. } => 10,
        Stmt::MatchArms { .. } => 11,
    }
}
pub fn flow<'a>(body: &'a [Stmt], sh: &Shapes) -> (Vec<u32>, Vec<&'a Stmt>) {
    let mut items = body.iter().collect::<Vec<_>>();
    let mut data = Vec::new();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < items.len() {
        let s = items[i];
        let first = spans.len();
        let mut add = |b: &'a [Stmt]| {
            let a = items.len() as u32;
            items.extend(b);
            spans.extend([a, items.len() as u32])
        };
        match s {
            Stmt::If {
                then, otherwise, ..
            } => {
                add(then);
                add(otherwise)
            }
            Stmt::Match { some, none, .. } => {
                add(&some.1);
                add(none)
            }
            Stmt::MatchArms { arms, .. } => {
                for arm in arms {
                    add(&arm.body)
                }
            }
            Stmt::Call { body, .. } => add(body),
            _ => {}
        }
        data.push((
            kind(s),
            first,
            (spans.len() - first) / 2,
            sh.named_origin_add(s.span()),
        ));
        i += 1
    }
    let mut p = vec![body.len() as u32, items.len() as u32];
    let base = 2 + 4 * items.len();
    for (k, j, n, w) in data {
        p.extend([k, (base + j) as u32, n as u32, w as u32])
    }
    p.extend(spans);
    (p, items)
}
pub fn eligibility(t: &Ty, pt: &Ty, action: bool, written: bool) -> [u32; 6] {
    let _ = t;
    [
        1,
        action as u32,
        pt.contains_enum() as u32,
        written as u32,
        pt.contains_list_maximum() as u32,
        u32::MAX,
    ]
}
