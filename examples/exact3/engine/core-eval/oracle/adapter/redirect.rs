mod redirect {
    include!(concat!(env!("S"), "/out/redirect.rs"));
}
fn scope_table(r: &routes::Routes, rows: Value, keys: Value) -> Vec<u8> {
    let names = Value::list(r.names.iter().map(|s| Value::str(s)).collect());
    let mut fields = vec![rows, keys, Value::Number(r.rooted as u8 as f64), names];
    if !r.redirects.is_empty() {
        fields.push(Value::Number(1.));
    }
    seq(&fields)
}

// Same offsets as core-route's declared table. The stored rows have
// concrete parameter names and redirect targets in place of plan IDs.
fn resolve(r: &routes::Routes, raw: &str) -> Value {
    fn text(p: &mut Vec<u32>, s: &str) -> u32 {
        let start = narrow(p.len());
        p.push(narrow(s.len()));
        p.extend(s.bytes().map(u32::from));
        start
    }
    let names = 48;
    let rows = names + r.names.len();
    let params = rows + r.table.routes.len() * 9;
    let queries = params + r.typed_params.len() * 7;
    let redirects = queries + r.queries.len();
    let end = redirects + r.redirects.len() * 4;
    let mut p = vec![0; end];
    for (i, x) in [names, rows, params, queries, redirects, end, end]
        .into_iter()
        .enumerate()
    {
        p[34 + i] = narrow(x);
    }
    for (i, name) in r.names.iter().enumerate() {
        p[names + i] = text(&mut p, name)
    }
    for (i, t) in r.table.routes.iter().enumerate() {
        let pages = t.allowed_values.as_ref().map_or(0, |xs| {
            let refs = xs.iter().map(|s| text(&mut p, s)).collect::<Vec<_>>();
            let a = narrow(p.len());
            p.push(narrow(xs.len()));
            p.extend(refs);
            a
        });
        let row = [
            text(&mut p, &t.name),
            text(&mut p, &t.pattern),
            t.parent.map_or(u32::MAX, |x| narrow(x)),
            t.tab as u32,
            t.notfound as u32,
            pages,
        ];
        p[rows + i * 9..rows + i * 9 + 6].copy_from_slice(&row);
    }
    for (i, t) in r.typed_params.iter().enumerate() {
        let row = [
            narrow(t.route_index),
            text(&mut p, &t.name),
            t.kind as u32,
            text(&mut p, &t.enum_values.join(",")),
            t.required as u32,
            t.identity as u32,
            text(&mut p, t.default_value.as_deref().unwrap_or("")),
        ];
        p[params + i * 7..params + i * 7 + 7].copy_from_slice(&row);
    }
    for (i, name) in r.queries.iter().enumerate() {
        p[queries + i] = text(&mut p, name)
    }
    for (i, t) in r.redirects.iter().enumerate() {
        let map = t
            .param_map
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(",");
        let row = [
            text(&mut p, &t.to_route),
            text(&mut p, &t.from_pattern),
            text(&mut p, &map),
            t.status as u32,
        ];
        p[redirects + i * 4..redirects + i * 4 + 4].copy_from_slice(&row);
    }
    let mut a = vec![0; 4096 + 2 * p.len() + 16 * raw.len()];
    loop {
        let i = redirect::ce_resolve(&p, raw.as_bytes(), &mut a).unwrap() as usize;
        if a[1] == 0 {
            let bytes = a[i + 1..i + 1 + a[i] as usize]
                .iter()
                .map(|v| *v as u8)
                .collect::<Vec<_>>();
            return Value::str(std::str::from_utf8(&bytes).unwrap());
        }
        a.resize(grown(a.len()), 0);
    }
}
