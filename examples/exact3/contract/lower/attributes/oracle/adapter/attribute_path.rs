// Projection adapted from contract/types/routes/oracle/{path_input,table_input}.rs.
// Keep this adapter self-contained in the lower-only staging tree.
use contract_syntax::{Expr, IdCarrier, RouteParamKindAst as Kind};
use contract_types::{Shapes, Ty};
pub struct Loan<'a> {
    pub p: Vec<u32>,
    pub name: &'a str,
    pub args: String,
    pub kinds: String,
    pub table: String,
}
pub fn value(e: &Expr) -> &Expr {
    if let Expr::NamedArg(_, x, _) = e {
        x
    } else {
        e
    }
}
fn put(pool: &mut String, v: &str) -> [u32; 2] {
    let r = [pool.len() as u32, v.len() as u32];
    pool.push_str(v);
    r
}
impl<'a> Loan<'a> {
    pub fn new(args: &'a [Expr], s: &Shapes) -> Self {
        let (literal, name) = match args.first() {
            Some(Expr::Str(n, _)) => (1, n.as_str()),
            _ => (0, ""),
        };
        let mut p = vec![
            s.routes.is_some() as u32,
            literal,
            s.route_tabs.len() as u32,
            args.len().saturating_sub(1) as u32,
            (s.route_param_kinds.len() + s.route_query_kinds.len()) as u32,
        ];
        let mut data = String::new();
        for arg in args.iter().skip(1) {
            let (tag, n) = match arg {
                Expr::NamedArg(n, _, _) => (1, n.as_str()),
                _ => (0, ""),
            };
            p.push(tag);
            p.extend(put(&mut data, n));
            let (tag, v) = match arg {
                Expr::Str(v, _) => (1, v.as_str()),
                _ => (0, ""),
            };
            p.push(tag);
            p.extend(put(&mut data, v));
            p.extend([0; 3]);
        }
        let mut kinds = String::new();
        for (query, map) in [(0, &s.route_param_kinds), (1, &s.route_query_kinds)] {
            for ((route, n), ty) in map {
                p.push(query);
                p.extend(put(&mut kinds, route));
                p.extend(put(&mut kinds, n));
                p.push(match ty {
                    Kind::Text => 1,
                    Kind::SafeUint => 2,
                    Kind::SafeInt => 3,
                    Kind::Bool => 4,
                    Kind::Enum(_) => 5,
                });
                p.extend(put(&mut kinds, &format!("{ty:?}")));
            }
        }
        let (raw, table) = s
            .routes
            .as_ref()
            .map_or_else(|| (vec![0, 0, 0], String::new()), |t| loan(t, 0, 0));
        p.extend(raw);
        Self {
            p,
            name,
            args: data,
            kinds,
            table,
        }
    }
    pub fn reply(&mut self, i: usize, ty: &Ty) {
        let at = 5 + (i - 1) * 9 + 6;
        self.p[at] = match ty {
            Ty::String => 1,
            Ty::Enum(_) => 2,
            Ty::Number => 3,
            Ty::Id(_, IdCarrier::Number) => 4,
            Ty::Id(_, IdCarrier::String) => 5,
            Ty::Bool => 6,
            _ => 7,
        };
        self.p[at + 1..at + 3].copy_from_slice(&put(&mut self.args, &ty.to_string()));
    }
}

use exact_route::Table;
pub fn loan(t: &Table, mode: u32, sites: usize) -> (Vec<u32>, String) {
    let mut p = vec![mode, t.routes.len() as u32, sites as u32];
    let mut pool = String::new();
    for row in &t.routes {
        let parent = row.parent.unwrap_or_default() as u64;
        p.extend([
            row.name.len() as u32,
            row.pattern.len() as u32,
            row.parent.is_some() as u32,
            parent as u32,
            (parent >> 32) as u32,
            row.tab as u32,
            row.notfound as u32,
            row.allowed_values
                .as_ref()
                .map_or(0, |v| 1 + v.len() as u32),
        ]);
        pool.push_str(&row.name);
        pool.push_str(&row.pattern);
        if let Some(values) = &row.allowed_values {
            for v in values {
                p.push(v.len() as u32);
                pool.push_str(v);
            }
        }
    }
    (p, pool)
}
