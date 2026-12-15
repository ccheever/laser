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
}
use crate::{ComponentTypes, Types};
use contract_syntax::{Attr, Component, Expr, File, Node, Stmt};
impl Tape {
    pub fn name(&mut self, key: &str) {
        let pair = self.word(key);
        self.p.extend(pair)
    }
}
pub fn attr(a: &Attr) -> Tape {
    let mut x = Tape::default();
    let form = match a.value {
        Expr::Str(..) => 0,
        Expr::Number(..) => 1,
        Expr::Bool(..) => 2,
        Expr::None(..) => 3,
        _ => 4,
    };
    x.p.extend([form, crate::is_handler(&a.name, &a.value) as u32, 0]);
    for e in a.value.walk() {
        if let Expr::Ident(key, _) = e {
            x.name(key);
            x.p[2] += 1
        }
    }
    x
}
pub fn kind(n: &Node) -> u32 {
    match n {
        Node::Element { .. } => 0,
        Node::Use { .. } => 1,
        Node::Children { .. } => 2,
        Node::WithStyle { .. } => 3,
        Node::MatchArms { .. } => 4,
        Node::Empty(_) => 5,
        Node::Section { .. } => 6,
        Node::Slot { .. } => 7,
        Node::Hole(_) => 8,
        Node::When { .. } => 9,
        Node::Each { .. } => 10,
        Node::Match { .. } => 11,
        Node::Let { .. } => 12,
    }
}
fn view<'a>(nodes: &'a [Node], parent: u32, out: &mut Vec<(&'a Node, u32, u32)>) {
    for node in nodes {
        let j = out.len();
        out.push((node, parent, 0));
        for list in node.child_lists() {
            view(list, j as u32 + 1, out)
        }
        out[j].2 = out.len() as u32;
    }
}
fn statements<'a>(stmts: &'a [Stmt], tags: &mut Vec<u32>, exprs: &mut Vec<&'a Expr>) {
    for s in stmts {
        let tag = match s {
            Stmt::Assign { expr, .. } => {
                exprs.push(expr);
                0
            }
            Stmt::Let { expr, .. } => {
                exprs.push(expr);
                1
            }
            Stmt::If {
                cond,
                then,
                otherwise,
                ..
            } => {
                exprs.push(cond);
                statements(then, tags, exprs);
                statements(otherwise, tags, exprs);
                2
            }
            Stmt::Match {
                subject,
                some,
                none,
                ..
            } => {
                exprs.push(subject);
                statements(&some.1, tags, exprs);
                statements(none, tags, exprs);
                3
            }
            Stmt::MatchArms { subject, arms, .. } => {
                exprs.push(subject);
                for a in arms {
                    statements(&a.body, tags, exprs)
                }
                4
            }
            _ => 5,
        };
        tags.push(tag)
    }
}
pub fn candidate(
    file: &File,
    c: &Component,
    t: &ComponentTypes,
    mut eligible: impl FnMut(&Attr) -> bool,
) -> Tape {
    let mut x = Tape::default();
    x.p.extend(
        [
            c.resources.len(),
            c.mutations.len(),
            c.tasks.len(),
            c.sequences.len(),
            c.tools.len(),
            c.provides.len(),
            c.injects.len(),
            c.params.list.len(),
            usize::from(!c.anatomy.is_empty()),
            c.requires.len(),
            c.properties.len(),
            c.props.len(),
            c.actions.len(),
            0,
            c.states.len(),
            c.persist.len(),
            0,
            0,
            0,
            0,
            c.view.len(),
            0,
            0,
        ]
        .map(|n| n as u32),
    );
    for (i, r) in c.props.iter().enumerate() {
        x.name(&r.name);
        x.p.extend([
            file.prop_default(&c.name, &r.name).is_some() as u32,
            t.props.get(i).map_or(13, tag),
        ])
    }
    for (i, v) in t
        .props
        .iter()
        .chain(&t.slots)
        .chain(&t.derives)
        .chain(t.actions.iter().flatten())
        .enumerate()
    {
        x.p.extend([
            v.is_complete() as u32,
            (i < t.props.len() && matches!(v, Ty::Action(None))) as u32,
        ]);
        x.p[13] += 1
    }
    for state in &c.states {
        x.name(&state.name)
    }
    for r in &c.persist {
        x.name(&r.name)
    }
    for action in &c.actions {
        for p in &action.params {
            x.p.push(p.ty.is_some() as u32);
            x.p[16] += 1
        }
    }
    for action in &c.actions {
        for e in action.effects() {
            x.name(e.target);
            x.p[17] += 1
        }
    }
    let mut tags = vec![];
    let mut exprs = c
        .states
        .iter()
        .chain(&c.derives)
        .map(|b| &b.expr)
        .collect::<Vec<_>>();
    for a in &c.actions {
        statements(&a.body, &mut tags, &mut exprs)
    }
    x.p[18] = tags.len() as u32;
    x.p.extend(tags);
    let mut nodes = vec![];
    view(&c.view, 0, &mut nodes);
    for (node, _, _) in &nodes {
        exprs.extend(node.exprs())
    }
    for expr in exprs {
        for e in expr.walk() {
            if let Expr::Ident(key, _) | Expr::Call(key, ..) = e {
                x.name(key);
                x.p[19] += 1
            }
        }
    }
    let start = x.p.len();
    x.p[21] = nodes.len() as u32;
    x.p[22] = start as u32;
    x.p.resize(start + 8 * nodes.len(), 0);
    for (i, (node, _, end)) in nodes.into_iter().enumerate() {
        let at = start + 8 * i;
        x.p[at] = kind(node);
        x.p[at + 3] = end;
        if let Node::Element {
            tag,
            positional,
            attrs,
            ..
        } = node
        {
            let key = x.word(tag);
            x.p[at + 1..at + 3].copy_from_slice(&key);
            x.p[at + 4] = positional.len() as u32;
            x.p[at + 5] = positional.first().map_or(0, |e| {
                e.walk().filter(|e| matches!(e, Expr::Ident(..))).count() as u32
            });
            x.p[at + 6] = attrs.len() as u32;
            x.p[at + 7] = x.p.len() as u32;
            for a in attrs {
                x.name(&a.name);
                x.name(match &a.value {
                    Expr::Str(s, _) => s,
                    _ => "",
                });
                x.p.push(eligible(a) as u32)
            }
        }
    }
    x
}
pub fn graph(f: &File, t: &Types) -> Tape {
    let mut x = Tape::default();
    x.p.resize(10 + 11 * f.components.len(), 0);
    x.p[0] = f.components.len() as u32;
    x.p[1] = f.collections().len() as u32;
    if let Some(v) = f.names.vnext() {
        x.p[2..8].copy_from_slice(
            &[
                v.chrome.len(),
                v.refinements.len(),
                v.asserts.len(),
                v.assert_scenarios.len(),
                v.previews.len(),
                v.holes.len(),
            ]
            .map(|n| n as u32),
        );
    }
    for (i, c) in f.components.iter().enumerate() {
        let row = 10 + 11 * i;
        let [off, len] = x.word(&c.name);
        let pp = x.p.len() as u32;
        for p in &c.props {
            x.name(&p.name)
        }
        let mut nodes = vec![];
        view(&c.view, 0, &mut nodes);
        let start = x.p.len();
        x.p[9] += nodes.len() as u32;
        x.p[row..row + 11].copy_from_slice(&[
            off,
            len,
            t.shapes.route_components.contains(&c.name) as u32,
            t.components.get(i).is_some() as u32,
            0,
            c.slot as u32,
            c.states.len() as u32,
            c.props.len() as u32,
            pp,
            nodes.len() as u32,
            start as u32,
        ]);
        x.p.resize(start + nodes.len() * 8, 0);
        for (j, (node, parent, end)) in nodes.into_iter().enumerate() {
            let (name, attrs, kids) = match node {
                Node::Use {
                    name,
                    args,
                    children,
                    ..
                } => (name.as_str(), args.as_slice(), children.len()),
                Node::Element {
                    tag,
                    attrs,
                    children,
                    ..
                } => (tag.as_str(), attrs.as_slice(), children.len()),
                _ => ("", &[][..], 0),
            };
            let [a, b] = x.word(name);
            let at = start + 8 * j;
            let ptr = x.p.len() as u32;
            x.p[at..at + 8].copy_from_slice(&[
                kind(node),
                a,
                b,
                parent,
                end,
                attrs.len() as u32,
                ptr,
                kids as u32,
            ]);
            for a in attrs {
                x.name(&a.name)
            }
        }
    }
    x
}

use crate::{infer, Ref, Scope, Shapes, TypeError};
use contract_syntax::Span;
pub type Finder =
    fn(&Expr, &dyn Fn(&str) -> bool, &mut dyn FnMut(&str) -> bool) -> Option<(String, Span)>;
pub fn dependencies(c: &Component, find: Finder) -> Tape {
    let mut x = Tape::default();
    x.p.resize(2 + c.derives.len() * 4, 0);
    x.p[0] = c.derives.len() as u32;
    for (i, d) in c.derives.iter().enumerate() {
        let [a, b] = x.word(&d.name);
        let start = x.p[1];
        find(&d.expr, &|_| false, &mut |key| {
            x.name(key);
            x.p[1] += 1;
            false
        });
        let end = x.p[1];
        x.p[2 + 4 * i..6 + 4 * i].copy_from_slice(&[a, b, start, end]);
    }
    x
}
pub fn strict(
    c: &Component,
    scope: &Scope,
    find: Finder,
    order: &[usize],
    reads: &[Vec<usize>],
    cycles: &[bool],
    results: &[Result<Ty, TypeError>],
) -> Vec<u32> {
    let n = order.len();
    let mut p = vec![0; 1 + 6 * n];
    p[0] = n as u32;
    for (i, d) in c.derives.iter().enumerate() {
        let tag = results[i]
            .as_ref()
            .map_or(0, |t| 1 + u32::from(t.is_complete()));
        let start = p.len() as u32;
        find(&d.expr, &|_| false, &mut |key| {
            if let Some((r, t)) = scope.lookup(key) {
                p.extend([matches!(r, Ref::Slot(_)) as u32, t.is_complete() as u32]);
            }
            false
        });
        let edges = p.len() as u32;
        p.extend(reads[i].iter().map(|&j| j as u32));
        let end = p.len() as u32;
        p[1 + 6 * i..7 + 6 * i].copy_from_slice(&[
            order[i] as u32,
            tag,
            cycles[i] as u32,
            start,
            edges,
            end,
        ]);
    }
    p
}
#[derive(Default)]
pub struct Literals {
    pub p: Vec<u32>,
    pub spans: Vec<Span>,
}
impl Literals {
    pub fn new(e: &Expr, scope: &Scope, sh: &Shapes) -> Self {
        let mut x = Self::default();
        x.project(e, scope, sh);
        x
    }
    fn project(&mut self, e: &Expr, scope: &Scope, sh: &Shapes) {
        let row = self.p.len();
        let typ = infer(e, scope, sh);
        let complete = typ.as_ref().is_ok_and(|t| t.is_complete());
        let form = match e {
            Expr::None(_) => 1,
            Expr::List(v, _) if v.is_empty() => 2,
            Expr::Ternary(..) => 3,
            Expr::Match { .. } => 4,
            Expr::Let { .. } => 5,
            Expr::Arrow { .. } => 8,
            _ => 0,
        };
        self.p.extend([form, complete as u32, 0, 1]);
        self.spans.push(e.span());
        if !complete {
            match e {
                Expr::Match {
                    subject,
                    var,
                    some,
                    none,
                    ..
                } => {
                    if let Ok(Ty::Option(t)) = infer(subject, scope, sh) {
                        let mut inner = scope.clone();
                        inner.push(vec![(var.clone(), Ref::Local(0), *t)]);
                        self.project(subject, scope, sh);
                        self.project(some, &inner, sh);
                        self.project(none, scope, sh)
                    } else {
                        self.p[row + 3] = 0
                    }
                }
                Expr::Let {
                    value, body, name, ..
                } => {
                    if let Ok(t) = infer(value, scope, sh) {
                        let mut inner = scope.clone();
                        inner.push(vec![(name.clone(), Ref::Local(0), t)]);
                        self.project(value, scope, sh);
                        self.project(body, &inner, sh)
                    } else {
                        self.p[row + 3] = 0
                    }
                }
                Expr::EnumMatch {
                    subject,
                    outcome,
                    arms,
                    ..
                } => {
                    self.project(subject, scope, sh);
                    if let Ok(kind) =
                        crate::match_arms::classify(subject, outcome.as_deref(), scope, sh)
                    {
                        for arm in arms {
                            let mut inner = scope.clone();
                            let locals =
                                crate::match_arms::arm_bindings_lenient(&kind, &arm.pattern, sh)
                                    .into_iter()
                                    .map(|(b, t)| (b, Ref::Local(0), t))
                                    .collect::<Vec<_>>();
                            if !locals.is_empty() {
                                inner.push(locals)
                            }
                            self.project(&arm.body, &inner, sh)
                        }
                    }
                }
                Expr::Call(name, args, _) => {
                    for arg in args {
                        if matches!(arg, Expr::Arrow { .. }) {
                            let Some(Ok(Ty::List(t) | Ty::BoundedList(t, _))) =
                                args.first().map(|a| infer(a, scope, sh))
                            else {
                                break;
                            };
                            let Ok((body, inner)) = crate::lists::callback(name, arg, *t, scope)
                            else {
                                break;
                            };
                            self.project(body, &inner, sh)
                        } else {
                            self.project(arg, scope, sh)
                        }
                    }
                }
                _ => {
                    for child in e.operands() {
                        self.project(child, scope, sh)
                    }
                }
            }
        }
        self.p[row + 2] = self.p.len() as u32
    }
}
pub fn reference(r: Ref) -> (u32, u32) {
    match r {
        Ref::Slot(i) => (0, i),
        Ref::Derive(i) => (1, i),
        Ref::Resource(i) => (2, i),
        Ref::Mutation(i) => (3, i),
        Ref::Action(i) => (4, i),
        Ref::Prop(i) => (5, i),
        Ref::Param(i) => (6, i),
        Ref::Item(i) => (7, i),
        Ref::Index(i) => (8, i),
        Ref::Bound(i) => (9, i),
        Ref::Local(i) => (10, i),
    }
}
pub fn action_form<'a>(p: &mut Vec<u32>, mut value: &'a Expr) -> Option<&'a str> {
    loop {
        match value {
            Expr::Typed(inner, ..) => {
                p.push(0);
                value = inner
            }
            Expr::Ident(key, ..) => {
                p.push(1);
                return Some(key);
            }
            Expr::Call(key, ..) => {
                p.push(2);
                return Some(key);
            }
            Expr::Ternary(..) => {
                p.push(3);
                return None;
            }
            _ => {
                p.push(4);
                return None;
            }
        }
    }
}
pub fn binding(value: &Expr, computed: bool, provided: bool) -> Vec<u32> {
    let mut p = vec![computed as u32, provided as u32];
    action_form(&mut p, value);
    p
}
pub fn computed<'a>(value: &'a Expr, scope: &Scope, file: &File) -> (Tape, &'a str) {
    let mut x = Tape::default();
    x.p.extend([0, file.components.len() as u32, 11, 13]);
    for c in &file.components {
        x.name(&c.name)
    }
    let key = action_form(&mut x.p, value);
    if let Some((r, t)) = key.and_then(|key| scope.lookup(key)) {
        x.p[2] = reference(r).0;
        x.p[3] = tag(t)
    }
    (x, key.unwrap_or(""))
}
pub fn resolved(rows: &[(&contract_syntax::Binding, Expr)]) -> Tape {
    let mut x = Tape::default();
    x.p.extend([1, rows.len() as u32]);
    for (d, _) in rows {
        x.name(&d.name)
    }
    x
}
pub fn provisional(c: &Component, routes: bool, scope: &Scope) -> Vec<u32> {
    let mut p = vec![
        0,
        c.props.len() as u32,
        c.injects.len() as u32,
        c.states.len() as u32,
        c.derives.len() as u32,
        routes as u32,
    ];
    p.resize(6 + c.derives.len(), 0);
    for (i, d) in c.derives.iter().enumerate() {
        crate::component::first_free(&d.expr, &|_| false, &mut |name| {
            if let Some((r, _)) = scope.lookup(name) {
                let (kind, j) = reference(r);
                p.extend([kind, j, i as u32])
            }
            false
        });
    }
    p
}
pub fn uses(file: &File, types: Option<&Types>, args: &[Attr], actions: bool) -> Tape {
    let mut x = Tape::default();
    x.p.extend([
        types.is_some() as u32,
        actions as u32,
        file.components.len() as u32,
        args.len() as u32,
    ]);
    for arg in args {
        x.name(&arg.name)
    }
    let first = x.p.len();
    x.p.resize(first + 4 * file.components.len(), 0);
    for (i, c) in file.components.iter().enumerate() {
        let [a, b] = x.word(&c.name);
        let off = x.p.len() as u32;
        x.p[first + 4 * i..first + 4 * i + 4].copy_from_slice(&[a, b, c.props.len() as u32, off]);
        for (j, prop) in c.props.iter().enumerate() {
            x.name(&prop.name);
            x.p.push(
                types
                    .and_then(|t| t.components.get(i))
                    .and_then(|t| t.props.get(j))
                    .map_or(13, tag),
            );
            x.p.push(file.prop_default(&c.name, &prop.name).is_some() as u32)
        }
    }
    x
}
pub fn precedence(
    file: &File,
    mode: u32,
    errors: &[TypeError],
    fault: bool,
    independent: usize,
    explained: &[Span],
) -> Tape {
    let mut x = Tape::default();
    x.p.extend([
        mode,
        fault as u32,
        independent as u32,
        file.components.len() as u32,
    ]);
    for c in &file.components {
        x.p.extend([c.span.source_id, c.span.line])
    }
    for e in errors {
        x.name(if mode == 0 { &e.message } else { e.id });
        x.p.extend([
            e.span.source_id,
            e.span.line,
            explained.contains(&e.span) as u32,
        ])
    }
    x
}
use crate::match_arms::{self, MatchKind};
pub struct View {
    pub p: [u32; 5],
    pub ty: Ty,
    pub class: MatchKind,
    pub fault: Option<TypeError>,
    pub span: Span,
}
pub fn view_input(n: &Node, scope: &Scope, sh: &Shapes, refine: bool) -> View {
    let mut class = MatchKind::Unknown;
    let mut span = n.span();
    let result = match n {
        Node::Each { list: e, .. }
        | Node::Match { subject: e, .. }
        | Node::Let { value: e, .. } => {
            span = e.span();
            infer(e, scope, sh)
        }
        Node::MatchArms {
            subject, outcome, ..
        } => match_arms::classify(subject, outcome.as_deref(), scope, sh).map(|k| {
            class = k;
            Ty::Unknown
        }),
        _ => Ok(Ty::Unknown),
    };
    let (ty, fault) = match result {
        Ok(t) => (t, None),
        Err(e) => (Ty::Unknown, Some(e)),
    };
    View {
        p: [
            kind(n),
            refine as u32,
            tag(&ty),
            fault.is_some() as u32,
            n.child_lists().count() as u32,
        ],
        ty,
        class,
        fault,
        span,
    }
}
pub struct Free<'a> {
    pub data: Tape,
    pub keys: Vec<(&'a str, Span)>,
}
impl<'a> Free<'a> {
    pub fn new(e: &'a Expr) -> Self {
        let mut x = Self {
            data: Tape::default(),
            keys: vec![],
        };
        x.walk(e);
        x
    }
    fn walk(&mut self, e: &'a Expr) {
        if let Expr::Ident(key, span) | Expr::Call(key, _, span) = e {
            self.data
                .p
                .push(if matches!(e, Expr::Ident(..)) { 1 } else { 2 });
            self.data.name(key);
            self.keys.push((key, *span))
        }
        for (child, binds) in e.scoped_operands() {
            let mut count = 0;
            for key in binds.iter() {
                self.data.p.push(3);
                self.data.name(key);
                count += 1
            }
            self.walk(child);
            if count != 0 {
                self.data.p.extend([4, count, 0])
            }
        }
    }
}
pub fn member(e: &Expr) -> Tape {
    let mut x = Tape::default();
    for node in e.walk() {
        match node {
            Expr::Ident(key, ..) => {
                x.p.push(1);
                x.name(key)
            }
            Expr::Member(_, key, _) => {
                x.p.push(2);
                x.name(key)
            }
            _ => x.p.extend([0, 0, 0]),
        }
    }
    x
}
pub fn initial(c: &Component, i: usize, key: &str, call: bool, scope: &Scope, sh: &Shapes) -> Tape {
    let mut x = Tape::default();
    x.p.extend([
        call as u32,
        scope.lookup(key).is_some() as u32,
        crate::records::is_record_call(key, sh) as u32,
        sh.fns.contains_key(key) as u32,
    ]);
    let mut item = |kind, name: &str| {
        x.p.push(kind);
        x.name(name)
    };
    for r in &c.resources {
        item(1, &r.name)
    }
    for d in &c.derives {
        item(2, &d.name)
    }
    for m in &c.mutations {
        item(3, &m.name)
    }
    for a in &c.actions {
        item(4, &a.name)
    }
    for (j, s) in c.states.iter().enumerate().skip(i) {
        item(if i == j { 5 } else { 6 }, &s.name)
    }
    x
}
pub fn wrappers(mut t: &Ty) -> Vec<u32> {
    let mut p = vec![1];
    loop {
        p.push(tag(t));
        match t {
            Ty::List(x) | Ty::BoundedList(x, _) | Ty::Option(x) => t = x,
            _ => return p,
        }
    }
}
pub fn curry(params: Option<&[Ty]>, args: &[Expr], captures: usize) -> [u32; 4] {
    [
        params.is_some() as u32,
        params.map_or(0, |v| v.len()) as u32,
        args.len() as u32,
        captures as u32,
    ]
}
use contract_syntax::Owner;
pub fn pipeline(c: &Component, owners: Option<&[Owner]>, sh: &Shapes) -> Vec<u32> {
    let mut p = [
        c.props.len(),
        c.injects.len(),
        c.resources.len(),
        c.mutations.len(),
        c.states.len(),
        c.actions.len(),
        c.provides.len(),
        owners.is_some() as usize,
        sh.routes.is_some() as usize,
    ]
    .map(|n| n as u32)
    .to_vec();
    for i in 0..c.states.len() {
        p.push(owners.and_then(|v| v.get(i)).map_or(0, |o| owner(*o)))
    }
    for r in &c.resources {
        p.push(r.placeholder.is_some() as u32)
    }
    p
}
pub fn owner(o: Owner) -> u32 {
    match o {
        Owner::Root => 0,
        Owner::Instance => 1,
        Owner::Arm { .. } => 2,
    }
}
pub fn declarations(c: &Component) -> (Tape, Vec<(&str, Span)>) {
    let mut x = Tape::default();
    let mut rows = vec![];
    x.p.resize(2, 0);
    macro_rules! list {
        ($members:ident) => {
            for d in &c.$members {
                rows.push((d.name.as_str(), d.span));
                x.name(&d.name);
                x.p.extend([d.span.source_id, d.span.line])
            }
        };
    }
    list!(props);
    list!(injects);
    list!(states);
    list!(derives);
    list!(resources);
    list!(mutations);
    list!(actions);
    x.p[0] = rows.len() as u32;
    (x, rows)
}
pub fn captures(
    c: &Component,
    ct: &ComponentTypes,
    late: Option<(bool, &[(usize, TypeError)])>,
) -> (Tape, Vec<(usize, usize)>) {
    let mut x = Tape::default();
    let mut params = vec![];
    x.p.extend([late.is_some() as u32, 0, late.is_some_and(|v| v.0) as u32]);
    for (i, (a, ts)) in c.actions.iter().zip(&ct.actions).enumerate() {
        for (j, (p, t)) in a.params.iter().zip(ts).enumerate() {
            x.name(&p.name);
            x.p.extend([
                t.is_complete() as u32,
                (*t == Ty::Unknown) as u32,
                late.is_some_and(|v| v.1.iter().any(|(ai, _)| *ai == i)) as u32,
            ]);
            params.push((i, j))
        }
    }
    x.p[1] = params.len() as u32;
    (x, params)
}
pub fn handoff(c: &Component) -> (Tape, Vec<(&str, &str, Option<Span>)>) {
    fn project<'a>(
        caller: &'a str,
        stmts: &'a [Stmt],
        x: &mut Tape,
        rows: &mut Vec<(&'a str, &'a str, Option<Span>)>,
    ) {
        for s in stmts {
            match s {
                Stmt::Call {
                    action,
                    args,
                    binding,
                    body,
                    ..
                } => {
                    rows.push((caller, action, *binding));
                    let at = x.p.len();
                    x.p.extend([binding.is_some() as u32, 0]);
                    for arg in args {
                        if let Expr::Ident(name, ..) = arg {
                            x.name(name);
                            x.p[at + 1] += 1
                        }
                    }
                    project(caller, body, x, rows)
                }
                Stmt::If {
                    then, otherwise, ..
                } => {
                    project(caller, then, x, rows);
                    project(caller, otherwise, x, rows)
                }
                Stmt::Match { some, none, .. } => {
                    project(caller, &some.1, x, rows);
                    project(caller, none, x, rows)
                }
                Stmt::MatchArms { arms, .. } => {
                    for arm in arms {
                        project(caller, &arm.body, x, rows)
                    }
                }
                _ => (),
            }
        }
    }
    let mut x = Tape::default();
    let mut rows = vec![];
    x.p.push(2);
    for a in &c.actions {
        project(&a.name, &a.body, &mut x, &mut rows)
    }
    (x, rows)
}
pub fn expansion<'a>(f: &File, t: &'a Types) -> (Tape, Vec<&'a [Ty]>) {
    let mut x = Tape::default();
    let mut rows = vec![];
    x.p.push(1);
    for (c, ct) in f.components.iter().zip(&t.components).skip(1) {
        for (a, params) in c.actions.iter().zip(&ct.actions) {
            x.name(&c.name);
            x.name(&a.name);
            rows.push(params.as_slice())
        }
    }
    (x, rows)
}
pub fn written(c: &Component, ct: &ComponentTypes, written: &[usize], scope: &Scope) -> Vec<u32> {
    let mut p = vec![2, c.props.len() as u32, c.injects.len() as u32];
    for &i in written {
        p.extend([
            i as u32,
            (scope.frames[0].names[ct.props.len() + i].2 == ct.slots[i]) as u32,
        ])
    }
    p
}
pub fn controls(attrs: &[Attr]) -> Tape {
    let mut x = Tape::default();
    x.p.extend([0, attrs.len() as u32]);
    for attr in attrs {
        x.name(&attr.name);
        x.p.extend([
            matches!(attr.value, Expr::Str(..)) as u32,
            contract_syntax::text_input_type(&attr.value) as u32,
        ])
    }
    x
}
pub fn payload(
    ts: &[Ty],
    args: usize,
    payload: Option<&str>,
    bound: bool,
    record: Option<&str>,
    prior: bool,
) -> [u32; 9] {
    let last = ts.last();
    [
        ts.len() as u32,
        args as u32,
        last.is_some_and(Ty::is_complete) as u32,
        (payload == Some("field")) as u32,
        bound as u32,
        record.is_some() as u32,
        last.map_or(13, tag),
        matches!(last,Some(Ty::Record(r))if Some(r.as_str())==record) as u32,
        prior as u32,
    ]
}
pub fn payload_ty(t: &Ty) -> u8 {
    match t {
        Ty::List(_) => 13,
        Ty::Record(s) if s == "InputEvent" => 14,
        Ty::Record(s) if s == "MarkdownSelection" => 15,
        Ty::Option(_) => 16,
        Ty::Record(_) => 17,
        _ => tag(t) as u8,
    }
}
pub fn constraint(t: &Ty, ann: bool, accepts: bool, unified: bool) -> [u32; 6] {
    [
        2,
        t.contains_enum() as u32,
        ann as u32,
        t.contains_list_maximum() as u32,
        accepts as u32,
        unified as u32,
    ]
}
pub fn unify(
    t: &Ty,
    ann: bool,
    v: &Ty,
    counted: bool,
    control: Option<&str>,
    name: &str,
) -> [u32; 10] {
    [
        t.contains_enum() as u32,
        ann as u32,
        t.contains_list_maximum() as u32,
        t.unify(v).is_some() as u32,
        crate::checks::can_unify(t, v) as u32,
        counted as u32,
        tag(v),
        tag(t),
        (control == Some("radio")) as u32,
        name.len() as u32,
    ]
}
