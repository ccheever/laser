use contract_syntax::{Attr, Expr, File, TemplatePart};
pub fn roots(f: &File) -> (Vec<u32>, String) {
    let mut p = vec![0];
    let mut pool = String::new();
    let mut add = |s: &str| {
        p.push(s.len() as u32);
        pool.push_str(s);
    };
    if let Some(routes) = &f.routes {
        add(&routes.slot)
    }
    if let Some(root) = f.components.first() {
        for x in &root.states {
            add(&x.name)
        }
        for x in &root.derives {
            add(&x.name)
        }
        for x in &root.resources {
            add(&x.name)
        }
    }
    for x in &f.shapes {
        add(&x.name)
    }
    for x in &f.enums {
        add(&x.name)
    }
    (p, pool)
}
pub fn resources(f: &File) -> (Vec<u32>, String) {
    let mut p = vec![2];
    let mut pool = String::new();
    if let Some(root) = f.components.first() {
        for r in &root.resources {
            p.extend([
                r.name.len() as u32,
                r.gate.is_some() as u32,
                r.each.is_some() as u32,
                r.pages.is_some() as u32,
                r.args.len() as u32,
            ]);
            pool.push_str(&r.name);
        }
    }
    (p, pool)
}
pub fn attrs(fields: &[Attr], decl: bool, table: bool) -> (Vec<u32>, String) {
    let mut p = vec![0, decl as u32, table as u32];
    let mut pool = String::new();
    for f in fields {
        let (kind, text) = match &f.value {
            Expr::Str(s, _) => (1, s.as_str()),
            Expr::Template(..) => (2, ""),
            _ => (0, ""),
        };
        p.extend([f.name.len() as u32, kind, text.len() as u32]);
        pool.push_str(&f.name);
        pool.push_str(text);
    }
    (p, pool)
}
pub fn parts(input: &[TemplatePart]) -> (Vec<u32>, String) {
    let mut p = vec![3];
    let mut pool = String::new();
    for t in input {
        match t {
            TemplatePart::Text(s) => {
                p.push(s.len() as u32);
                pool.push_str(s)
            }
            TemplatePart::Expr(_) => p.push(u32::MAX),
        }
    }
    (p, pool)
}
