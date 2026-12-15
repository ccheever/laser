use crate::{routes, Shapes};
use contract_syntax::{Attr, Expr, File, RouteParamKindAst as Kind, Span};

#[derive(Default)]
pub struct Decl {
    pub p: Vec<u32>,
    pub pool: String,
    pub sites: Vec<Span>,
}
impl Decl {
    fn site(&mut self, s: Span) -> u32 {
        self.sites.push(s);
        self.sites.len() as u32 - 1
    }
    fn text(&mut self, s: &str) -> [u32; 2] {
        let at = self.pool.len() as u32;
        self.pool.push_str(s);
        [at, s.len() as u32]
    }
    fn fields(&mut self, fields: &[Attr], s: &Shapes) -> [u32; 2] {
        let offset = self.p.len() as u32;
        for f in fields {
            let key = self.text(&f.name);
            let (kind, v, bits) = match &f.value {
                Expr::Ident(n, _) => (1, n.as_str(), 0),
                Expr::Str(n, _) => (2, n.as_str(), 0),
                Expr::Number(n, _) => (3, "", n.to_bits()),
                _ => (0, "", 0),
            };
            let val = self.text(v);
            let ix = self.site(f.span);
            self.p.extend(key);
            self.p.push(kind);
            self.p.extend(val);
            self.p.extend([
                bits as u32,
                (bits >> 32) as u32,
                routes::is_external_pages_call(&f.value, s) as u32,
                ix,
            ]);
        }
        [offset, fields.len() as u32]
    }
    fn param(&mut self, k: &Kind, required: bool, span: Span) {
        let (present, name) = match k {
            Kind::Enum(n) => (1, n.as_str()),
            _ => (0, ""),
        };
        let n = self.text(name);
        let site = self.site(span);
        self.p.extend([present, n[0], n[1], required as u32, site])
    }
    pub fn new(f: &File, s: &Shapes) -> Self {
        let mut d = Self::default();
        let Some(r) = &f.routes else {
            d.p.push(0);
            return d;
        };
        let n = r.rows.len();
        d.site(r.span);
        d.p = vec![0; 14 + n * 23];
        d.p[0] = 1;
        d.p[1] = f.components.len() as u32;
        d.p[2] = n as u32;
        let header = d.fields(&r.fields, s);
        d.p[3..5].copy_from_slice(&header);
        d.p[5] = d.p.len() as u32;
        for c in &f.components {
            let key = d.text(&c.name);
            d.p.extend(key);
            d.p.extend([
                c.props.len() as u32,
                c.resources.len() as u32,
                c.mutations.len() as u32,
            ]);
        }
        d.p[6] = d.p.len() as u32;
        d.p[7] = f.enums.len() as u32;
        d.p.resize(d.p.len() + 4 * f.enums.len(), 0);
        for (i, e) in f.enums.iter().enumerate() {
            let at = d.p[6] as usize + i * 4;
            let key = d.text(&e.name);
            d.p[at..at + 2].copy_from_slice(&key);
            d.p[at + 2] = d.p.len() as u32;
            d.p[at + 3] = e.variants.len() as u32;
            d.p.extend(e.variants.iter().map(|v| v.fields.len() as u32));
        }
        for (i, row) in r.rows.iter().enumerate() {
            let at = 14 + i * 23;
            let name = d.text(&row.name);
            let pattern = d.text(&row.pattern);
            let presentation = d.text(row.presentation.as_deref().unwrap_or(""));
            let fields = d.fields(&row.fields, s);
            let paths = d.p.len() as u32;
            for v in &row.path_params {
                d.param(&v.kind, false, v.span)
            }
            let queries = d.p.len() as u32;
            for v in &row.query_params {
                d.param(&v.kind, v.default_value.is_none(), v.span)
            }
            let guard = d.text(row.guard.as_ref().map_or("", |g| g.redirect_to.as_str()));
            let guard_site = row.guard.as_ref().map_or(0, |g| d.site(g.span));
            let site = d.site(row.span);
            d.p[at..at + 23].copy_from_slice(&[
                name[0],
                name[1],
                pattern[0],
                pattern[1],
                row.parent.map_or(0, |p| (p as u32).saturating_add(1)),
                row.tab as u32,
                row.notfound as u32,
                row.split as u32,
                row.presentation.is_some() as u32,
                presentation[0],
                presentation[1],
                row.component.is_some() as u32,
                fields[0],
                fields[1],
                paths,
                row.path_params.len() as u32,
                queries,
                row.query_params.len() as u32,
                row.guard.is_some() as u32,
                guard[0],
                guard[1],
                guard_site,
                site,
            ]);
        }
        d.p[8] = d.p.len() as u32;
        d.p[9] = r.redirects.len() as u32;
        d.p.resize(d.p.len() + 8 * r.redirects.len(), 0);
        for (i, rd) in r.redirects.iter().enumerate() {
            let at = d.p[8] as usize + i * 8;
            let from = d.text(&rd.from_pattern);
            let to = d.text(&rd.to_route);
            let site = d.site(rd.span);
            let types = d.p.len() as u32;
            for v in &rd.typed_params {
                d.param(&v.kind, false, v.span)
            }
            d.p[at..at + 8].copy_from_slice(&[
                from[0],
                from[1],
                to[0],
                to[1],
                rd.status,
                types,
                rd.typed_params.len() as u32,
                site,
            ]);
        }
        d.p[10] = d.p.len() as u32;
        d.p[11] = f.shapes.len() as u32;
        for shape in &f.shapes {
            let name = d.text(&shape.name);
            let site = d.site(shape.span);
            d.p.extend(name);
            d.p.push(site)
        }
        d.p[12] = contract_syntax::implicit_notfound(f) as u32;
        d
    }
}
