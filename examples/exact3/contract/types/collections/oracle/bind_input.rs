use super::Collections;
use contract_syntax::{Component, Expr, Node, PropertyForm, Span, Stmt};
use std::collections::BTreeMap;

// Descriptors refer to syntax positions. Name lookup, precedence,
// wildcard suppression and source comparisons happen in K.
#[derive(Default)]
pub struct Loan {
    pub p: Vec<u32>,
    pub pool: String,
    pub sites: Vec<Span>,
    ids: BTreeMap<Span, u32>,
}
impl Loan {
    fn id(&mut self, at: Span) -> u32 {
        if let Some(&v) = self.ids.get(&at) {
            return v;
        }
        self.sites.push(at);
        let id = self.sites.len() as u32;
        self.ids.insert(at, id);
        id
    }
    fn text(&mut self, s: &str) -> [u32; 2] {
        let pos = self.pool.len() as u32;
        self.pool.push_str(s);
        [pos, s.len() as u32]
    }
    pub fn new(c: &Component, src: &Collections) -> Self {
        let mut v = Self::default();
        let results = src.results.get(&c.span);
        v.p.push(results.map_or(0, |r| r.len()) as u32);
        for (name, site) in results.into_iter().flatten() {
            let w = &src.writes[site];
            let key = v.text(name);
            let loc = v.text(&site.to_string());
            let action = v.id(w.action);
            let result = v.id(w.result.as_ref().unwrap().1);
            v.p.extend([
                key[0],
                key[1],
                site.source_id,
                action,
                loc[0],
                loc[1],
                result,
            ]);
        }
        let mut section = 0;
        let mut put = |section: u32, tag: u32, name: &str, at: Span, action: Option<Span>| {
            let key = v.text(name);
            let named = |s| src.names.get(&s).copied().unwrap_or(s);
            let a = named(at);
            let b = named(a);
            let id = action.map_or(0, |s| v.id(s));
            let sites = [v.id(at), v.id(a), v.id(b)];
            v.p.extend([section, tag, key[0], key[1], id]);
            v.p.extend(sites);
            v.p.extend([at.source_id, a.source_id, b.source_id]);
        };
        // Transfer the binder-bearing syntax, including underscores.
        // The syntax library supplies expression and view traversal.
        for action in &c.actions {
            for param in &action.params {
                put(section, 1, &param.name, param.span, Some(action.span))
            }
            for req in &action.requires {
                expr(&req.expr, section, &mut put)
            }
            statements(&action.body, section, &mut put)
        }
        section = 1;
        for node in Node::walk(&c.view) {
            match node {
                Node::Each {
                    var, index, span, ..
                } => {
                    put(
                        section,
                        if index.is_some() { 3 } else { 2 },
                        var,
                        *span,
                        None,
                    );
                    if let Some(n) = index {
                        put(section, 2, n, *span, None)
                    }
                }
                Node::Match { some, span, .. } => put(section, 2, &some.0, *span, None),
                Node::MatchArms { arms, .. } => {
                    for arm in arms {
                        for name in arm.pattern.bindings() {
                            put(section, 4, &name, arm.span, None)
                        }
                    }
                }
                Node::Let { name, span, .. } => put(section, 0, name, *span, None),
                _ => {}
            }
            for e in node.exprs() {
                expr(e, section, &mut put)
            }
        }
        section = 2;
        for r in &c.resources {
            if let Some(each) = &r.each {
                put(section, 2, &each.item, each.span, None);
                expr(&each.list, section, &mut put);
                if let Some(e) = &each.key {
                    expr(e, section, &mut put)
                }
            }
            if let Some(page) = &r.pages {
                put(section, 0, &page.cursor, page.span, None);
                put(section, 0, &page.page, page.span, None);
                if let Some(n) = &page.prev {
                    put(section, 0, n, page.span, None)
                }
                expr(&page.next, section, &mut put)
            }
            for e in r
                .args
                .iter()
                .chain(&r.gate)
                .chain(r.placeholder.iter().flat_map(|p| &p.args))
            {
                expr(e, section, &mut put)
            }
        }
        for b in c.states.iter().chain(&c.derives).chain(&c.provides) {
            expr(&b.expr, 3, &mut put)
        }
        for b in &c.requires {
            expr(&b.expr, 3, &mut put)
        }
        for t in &c.tasks {
            for e in std::iter::once(&t.timer.0)
                .chain(&t.gate)
                .chain(&t.key)
                .chain(t.options.iter().map(|o| &o.1))
            {
                expr(e, 4, &mut put)
            }
        }
        for t in &c.sequences {
            for e in std::iter::once(&t.tracks)
                .chain(&t.gate)
                .chain(&t.key)
                .chain(t.options.iter().map(|o| &o.1))
            {
                expr(e, 5, &mut put)
            }
        }
        for p in &c.properties {
            for line in &p.lines {
                if let PropertyForm::Expr(e) = &line.form {
                    expr(e, 6, &mut put)
                }
            }
        }
        v
    }
}
type Put<'a> = dyn FnMut(u32, u32, &str, Span, Option<Span>) + 'a;
fn expr(root: &Expr, group: u32, put: &mut Put<'_>) {
    for e in root.walk() {
        match e {
            Expr::Match { var, .. } => put(group, 2, var, e.span(), None),
            Expr::EnumMatch { arms, .. } => {
                for arm in arms {
                    for name in arm.pattern.bindings() {
                        put(group, 4, &name, arm.span, None)
                    }
                }
            }
            Expr::Arrow { params, .. } => {
                for n in params {
                    put(group, 0, n, e.span(), None)
                }
            }
            _ => {}
        }
    }
}
fn statements(body: &[Stmt], group: u32, put: &mut Put<'_>) {
    for item in body {
        match item {
            Stmt::Let {
                name,
                span,
                expr: e,
            } => {
                put(group, 0, name, *span, None);
                expr(e, group, put)
            }
            Stmt::Assign { expr: e, .. } => expr(e, group, put),
            Stmt::Command { args, .. } | Stmt::Send { args, .. } | Stmt::Call { args, .. } => {
                for e in args {
                    expr(e, group, put)
                }
            }
            Stmt::If {
                cond,
                then,
                otherwise,
                ..
            } => {
                expr(cond, group, put);
                statements(then, group, put);
                statements(otherwise, group, put)
            }
            Stmt::Match {
                subject,
                some,
                none,
                span,
            } => {
                expr(subject, group, put);
                put(group, 2, &some.0, *span, None);
                statements(&some.1, group, put);
                statements(none, group, put)
            }
            Stmt::MatchArms {
                subject,
                outcome,
                arms,
                ..
            } => {
                expr(subject, group, put);
                if let Some(g) = outcome.as_ref().and_then(|o| o.gate.as_ref()) {
                    expr(g, group, put)
                }
                for arm in arms {
                    for name in arm.pattern.bindings() {
                        put(group, 4, &name, arm.span, None)
                    }
                    statements(&arm.body, group, put)
                }
            }
            Stmt::Refresh { .. } | Stmt::More { .. } | Stmt::Retry { .. } => {}
        }
    }
}
