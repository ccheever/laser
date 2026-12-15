/// Inside the Rust reference module, so paging stays private.
pub fn vectors() {
    use crate::{Pack, packet};
    let mut cases = Vec::new();
    for line in served_lines() {
        let s = include_str!("products.contract")
            .replace("collection items:", &format!("{line}collection items:"));
        let file = contract_syntax::parse(&s).unwrap();
        cases.push((file.sources[0].clone(), vec![]));
    }
    for (name, key) in [
        ("cursor", "cur%73or"),
        ("a+b", "a%2Bb"),
        ("a+b", "a+b"),
        ("cursor", "other"),
        ("�", "%ff"),
    ] {
        let text=include_str!("products.contract").replace("https://products.example/items\"",&format!("https://products.example/items?keep=1&{key}=old\"\n  pointer \"/items\"\n  next from \"/next\" query \"{name}\""));
        cases.push((
            contract_syntax::parse(&text).unwrap().sources[0].clone(),
            vec![],
        ));
    }
    let base = contract_syntax::parse(include_str!("products.contract"))
        .unwrap()
        .sources[0]
        .clone();
    let make = |k: &str, words: Vec<contract_syntax::SourceWord>| contract_syntax::SourceLine {
        key: k.into(),
        words,
        span: base.span,
    };
    for k in [
        "origin", "url", "method", "header", "body", "graphql", "pointer", "unknown", "next",
    ] {
        let mut d = base.clone();
        d.lines = vec![make(k, vec![])];
        cases.push((d, vec![]));
    }
    let mut empty = base.clone();
    empty.lines.clear();
    cases.push((empty, vec![]));
    for field in FORBIDDEN.iter().copied().chain([
        "",
        "Bad Field",
        "Proxy-ab",
        "Sec-data",
        "X-Custom",
        "x",
        "a!#$%&'*+-.^_`|~",
    ]) {
        let mut d = base.clone();
        d.lines.push(make(
            "header",
            vec![Bare(field.into()), Quoted("abc".into())],
        ));
        d.lines.push(make(
            "header",
            vec![Bare("X".into()), Quoted("{secret:abc}".into())],
        ));
        cases.push((d, vec![]));
    }
    for arg in [
        "\r",
        "\n",
        "\0",
        "abc{",
        "}",
        "{secret:BAD}",
        "{secret:}",
        "{secret:abc} {secret:second}",
        "{missing}",
        "{id}",
        "{item}",
        "{secret:.x-_5}",
    ] {
        let mut d = base.clone();
        for n in ["id", "item"] {
            d.params.push(contract_syntax::Param {
                name: n.into(),
                ty: None,
                span: d.span,
            });
        }
        d.lines
            .push(make("header", vec![Bare("A".into()), Quoted(arg.into())]));
        cases.push((d, vec![Ty::Number, Ty::Record("Item".into())]));
    }
    for url in [
        "https://a/{secret:k}",
        "https://a/#z",
        "https://{bad}",
        "http://bad",
        "http://localhost:80/{id}",
        "/x",
        "http://127.0.0.1",
        "http://[::1]",
        "https://a/{none}",
    ] {
        let mut d = base.clone();
        d.lines = vec![make("url", vec![Quoted(url.into())])];
        d.profile = SourceProfile::RemoteX3rs;
        cases.push((d.clone(), vec![]));
        d.lines.push(make("pointer", vec![Quoted("".into())]));
        cases.push((d, vec![]));
    }
    for (i, (mut d, params)) in cases.into_iter().enumerate() {
        for (j, line) in d.lines.iter_mut().enumerate() {
            line.span.line = 5 + j as u32;
        }
        let mut p = Pack::default();
        p.lines(&d);
        let at = p.rows.len();
        p.params(&d, &params);
        let args = [at as u32, (d.profile == SourceProfile::RemoteX3rs) as u32];
        let mut a = vec![];
        let mut text = String::new();
        match check(&d, &params) {
            Ok(fetch) => {
                let mut part = |s: &str| {
                    text.push_str(s);
                    text.push('\0');
                };
                let method = METHODS.iter().position(|m| *m == fetch.method).unwrap() as u32 + 1;
                let body = ["", "json", "graphql"]
                    .iter()
                    .position(|b| *b == fetch.body)
                    .unwrap() as u32;
                a.extend([0, method, body, fetch.headers.len() as u32]);
                for s in [&fetch.url, &fetch.origin, &fetch.document, &fetch.pointer] {
                    part(s)
                }
                for (n, v) in fetch.headers {
                    part(&n);
                    part(&v)
                }
                part(fetch.secret.as_deref().unwrap_or(""));
                if let Some(pg) = fetch.paging {
                    a.extend([
                        if pg.body_cursor().is_some() { 2 } else { 1 },
                        pg.max_pages as u32,
                    ]);
                    if let Some((c, p)) = pg.body_cursor() {
                        part(c);
                        part(p)
                    }
                } else {
                    a.extend([0, 0]);
                }
            }
            Err(es) => {
                a.push(es.len() as u32);
                for e in es {
                    let line = d
                        .lines
                        .iter()
                        .position(|l| l.span == e.span)
                        .map_or(u32::MAX, |k| k as u32);
                    a.push(line);
                    text.push_str(e.id);
                    text.push('\0');
                    text.push_str(&e.message);
                    text.push('\0');
                }
            }
        }
        let _ = i;
        packet(6, &p, &args, &a, &text);
    }
}
