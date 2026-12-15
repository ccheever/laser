use super::ca_input::{kind, Tape};
use crate::{Ref, Scope, Shapes};
use contract_syntax::{Expr, Span, Stmt};
pub fn index<'a>(keys: impl Iterator<Item = &'a str>) -> Tape {
    let mut x = Tape::default();
    x.p.extend([0, 0]);
    for key in keys {
        let [a, b] = x.word(key);
        x.p.extend([a, b, 0, 0]);
        x.p[0] += 1
    }
    x
}
pub fn block(stmts: &[Stmt], sh: &Shapes) -> Vec<u32> {
    let mut p = vec![stmts.len() as u32];
    for s in stmts {
        p.extend([kind(s), sh.named_origin_add(s.span()) as u32])
    }
    p
}
pub fn reference(r: Ref) -> (u32, u32) {
    match r {
        Ref::Slot(i) => (1, i),
        Ref::Derive(i) => (2, i),
        Ref::Resource(i) => (3, i),
        Ref::Mutation(i) => (4, i),
        Ref::Action(i) => (5, i),
        Ref::Prop(i) => (6, i),
        Ref::Param(i) => (7, i),
        Ref::Local(i) => (8, i),
        Ref::Bound(i) => (9, i),
        Ref::Item(i) => (10, i),
        Ref::Index(i) => (11, i),
    }
}
pub fn local(table: &[(&str, Span)], assign: bool, lifted: bool, r: u32) -> Tape {
    let mut x = Tape::default();
    x.p.extend([table.len() as u32, assign as u32, lifted as u32, r]);
    for &(name, s) in table {
        let [a, b] = x.word(name);
        x.p.extend([a, b, s.line])
    }
    x
}
pub fn reads(stmt: &Stmt, scope: &Scope, later: &[(&str, Span)]) -> (Tape, Vec<Span>) {
    fn visit<'a>(
        e: &'a Expr,
        scope: &Scope,
        binds: &mut Vec<&'a str>,
        x: &mut Tape,
        sites: &mut Vec<Span>,
    ) {
        if let Expr::Ident(name, s) = e {
            let [a, b] = x.word(name);
            x.p.extend([
                a,
                b,
                scope.lookup(name).is_some() as u32,
                binds.len() as u32,
            ]);
            sites.push(*s);
            for key in binds.iter() {
                let pair = x.word(key);
                x.p.extend(pair)
            }
        }
        for (child, scope_names) in e.scoped_operands() {
            let n = binds.len();
            binds.extend(scope_names.iter());
            visit(child, scope, binds, x, sites);
            binds.truncate(n)
        }
    }
    let mut x = Tape::default();
    let mut sites = vec![];
    x.p.extend([later.len() as u32, 0]);
    for &(name, s) in later {
        let [a, b] = x.word(name);
        x.p.extend([a, b, s.line])
    }
    let mut emit = |e: &Expr| visit(e, scope, &mut vec![], &mut x, &mut sites);
    match stmt {
        Stmt::Let { expr, .. }
        | Stmt::Assign { expr, .. }
        | Stmt::If { cond: expr, .. }
        | Stmt::Match { subject: expr, .. } => emit(expr),
        Stmt::Command { args, .. } | Stmt::Call { args, .. } | Stmt::Send { args, .. } => {
            args.iter().for_each(emit)
        }
        Stmt::MatchArms {
            subject, outcome, ..
        } => {
            emit(subject);
            if let Some(e) = outcome.as_ref().and_then(|o| o.gate.as_ref()) {
                emit(e)
            }
        }
        _ => {}
    }
    x.p[1] = sites.len() as u32;
    (x, sites)
}
pub fn shadow(
    c: &contract_syntax::Component,
    action: Span,
    r: Ref,
    locals: &[(&str, Span)],
    patterns: &[(&str, Span)],
) -> (Tape, Vec<Span>) {
    let mut x = Tape::default();
    let mut sites = vec![action];
    let (k, i) = reference(r);
    x.p.extend([k, i, 0]);
    let mut row = |tag: u32, n: usize, owner: bool, key: &str, s: Span| {
        let [a, b] = x.word(key);
        x.p.extend([
            tag,
            n as u32,
            owner as u32,
            a,
            b,
            s.line,
            s.col,
            s.end_col,
            s.source_id,
        ]);
        sites.push(s)
    };
    macro_rules! field {
        ($tag:expr,$items:expr) => {
            for (j, d) in $items.iter().enumerate() {
                row($tag, j, true, &d.name, d.span)
            }
        };
    }
    field!(1, c.states);
    field!(2, c.derives);
    field!(3, c.resources);
    field!(4, c.mutations);
    field!(5, c.actions);
    for (j, d) in c.props.iter().chain(&c.injects).enumerate() {
        row(6, j, true, &d.name, d.span)
    }
    for a in &c.actions {
        for (j, d) in a.params.iter().enumerate() {
            row(7, j, a.span == action, &d.name, d.span)
        }
    }
    for &(key, s) in locals.iter().chain(patterns) {
        row(8, 0, true, key, s)
    }
    x.p[2] = sites.len() as u32 - 1;
    (x, sites)
}
pub fn command(name: &str, site: Span, scope: &Scope, sh: &Shapes) -> [u32; 6] {
    let (r, t) = scope
        .lookup(name)
        .map_or((0, 0), |(r, t)| (reference(r).0, super::ca_input::tag(t)));
    [
        3,
        sh.collections
            .as_ref()
            .is_some_and(|c| c.writes.contains_key(&site)) as u32,
        sh.effects.contains(name) as u32,
        r,
        t,
        sh.ambiguous.contains(&site) as u32,
    ]
}
pub fn target(
    c: &contract_syntax::Component,
    sh: &Shapes,
    key: &str,
    s: Option<usize>,
    m: Option<usize>,
) -> [u32; 6] {
    [
        2,
        s.map_or(0, |i| i as u32 + 1),
        m.map_or(0, |i| i as u32 + 1),
        sh.route_components.contains(&c.name) as u32,
        sh.route_slot.is_some() as u32,
        sh.static_data.contains_key(key) as u32,
    ]
}
pub fn resource(s: &Stmt, c: &contract_syntax::Component, sc: &Scope, sh: &Shapes) -> Tape {
    let mut x = Tape::default();
    match s {
        Stmt::More { target, .. } => x.p.extend([6, sc.paginated_resource(target) as u32]),
        Stmt::Retry { target, .. } => {
            let (r, i) = sc.lookup(target).map_or((0, 0), |(r, _)| reference(r));
            x.p.extend([7, r, i, c.resources.len() as u32]);
        }
        Stmt::Refresh { target, span } => {
            let served = sh
                .collections
                .as_ref()
                .and_then(|c| c.collection(target, *span))
                .and_then(|d| d.served.as_ref())
                .is_some();
            x.p.extend([8, served as u32, c.resources.len() as u32]);
            for r in &c.resources {
                let pair = x.word(&r.name);
                x.p.extend(pair)
            }
        }
        _ => unreachable!(),
    }
    x
}
pub fn assign(op: u32, t: &crate::Ty, slot: &crate::Ty) -> [u32; 6] {
    [
        op,
        super::ca_input::tag(t),
        crate::enums::contains(slot) as u32,
        crate::ids::contains(slot) as u32,
        slot.contains_list_maximum() as u32,
        2,
    ]
}
