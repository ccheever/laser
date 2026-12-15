use contract_syntax::RoutesDecl;
use exact_route::Table;
pub fn projection(r: &RoutesDecl) -> Vec<u32> {
    let mut p = vec![];
    for row in &r.rows {
        let parent = row.parent.unwrap_or_default() as u64;
        p.extend([
            row.parent.is_some() as u32,
            parent as u32,
            (parent >> 32) as u32,
            row.tab as u32,
            row.notfound as u32,
        ]);
    }
    p
}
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
