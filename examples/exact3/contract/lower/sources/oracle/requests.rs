/// Inside the Rust reference module, so paging stays private.
pub fn vectors() {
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
        ("cursor", "a#frag&cursor"),
        ("�", "%ff"),
    ] {
        let text=include_str!("products.contract").replace("https://products.example/items\"",&format!("https://products.example/items?keep=1&{key}=old\"\n  pointer \"/items\"\n  next from \"/next\" query \"{name}\""));
        cases.push((
            contract_syntax::parse(&text).unwrap().sources[0].clone(),
            vec![],
        ));
    }
    for name in ["�", "x", "��"] {
        let text = include_str!("products.contract").replace(
            "https://products.example/items\"",
            &format!("https://example.com/?%E2%82=1\"\n  pointer \"/items\"\n  next from \"/cursor\" query \"{name}\""),
        );
        cases.push((
            contract_syntax::parse(&text).unwrap().sources[0].clone(),
            vec![],
        ));
    }
    for (depth, width) in [(0, 1), (127, 256), (128, 256), (1, 257), (1, 0)] {
        let cursor = "/".repeat(depth);
        let key = "x".repeat(width);
        let text = include_str!("products.contract").replace(
            "collection items:",
            &format!(
                "  pointer \"/items\"\n  next from \"{cursor}\" query \"{key}\"\ncollection items:"
            ),
        );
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
    // Keep each boundary in the committed replay as well as native fuzzing.
    for width in [0, 1, 63, 64, 65] {
        let mut d = base.clone();
        let secret = format!("{{secret:{}}}", "z".repeat(width));
        d.lines
            .push(make("header", vec![Bare("X".into()), Quoted(secret)]));
        cases.push((d, vec![]));
    }
    for method in METHODS.into_iter().chain(["get", ""]) {
        let mut d = base.clone();
        d.lines.push(make("method", vec![Bare(method.into())]));
        cases.push((d, vec![]));
    }
    for cap in [
        "0", "1", "999", "1000", "1001", "65536", "00001", "1.0", "+1", "",
    ] {
        let mut d = base.clone();
        d.lines.push(make("next", vec![Bare("link".into())]));
        d.lines.push(make("max-pages", vec![Number(cap.into())]));
        cases.push((d, vec![]));
    }
    // A bad header still reserves its name. Syntax wins over an unknown
    // parameter, which in turn wins over a line break.
    for (field, value) in [
        ("bad key", "{"),
        ("Sec-bad", "}"),
        ("X", "{missing}{"),
        ("X", "{missing}\n"),
        ("Accept", "text/event-stream; {"),
    ] {
        let mut d = base.clone();
        for v in [value, "{secret:BAD}"] {
            d.lines
                .push(make("header", vec![Bare(field.into()), Quoted(v.into())]));
        }
        cases.push((d, vec![]));
    }
    for (method, cap) in [("POST", "1001"), ("GET", "1001"), ("GET", "1")] {
        let mut d = base.clone();
        d.lines.push(make("method", vec![Bare(method.into())]));
        d.lines.push(make(
            "next",
            vec![
                Bare("from".into()),
                Quoted("bad".into()),
                Bare("query".into()),
                Quoted("".into()),
            ],
        ));
        d.lines.push(make("max-pages", vec![Number(cap.into())]));
        cases.push((d, vec![]));
    }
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
    emit(cases);
}

pub fn header_boundaries() {
    let mut cases = Vec::new();
    for suffix in ["/", "0", "8", "9", ":", "@", "A", "Z", "[", "a", "z", "{"] {
        let input = include_str!("products.contract").replace(
            "collection items:",
            &format!("  header \"X-Build-{suffix}\" \"v\"\ncollection items:"),
        );
        let file = contract_syntax::parse(&input).unwrap();
        cases.push((file.sources[0].clone(), vec![]));
    }
    emit(cases);
}

fn emit(cases: Vec<(SourceDecl, Vec<Ty>)>) {
    use crate::{Pack, packet};
    for (mut d, params) in cases {
        for (j, line) in d.lines.iter_mut().enumerate() {
            line.span.line = 5 + crate::pack::count(j);
        }
        let mut p = Pack::default();
        p.lines(&d);
        let at = p.rows.len();
        p.params(&d, &params);
        let args = [
            crate::pack::count(at),
            (d.profile == SourceProfile::RemoteX3rs) as u32,
        ];
        let mut a = vec![];
        let mut text = String::new();
        match check(&d, &params) {
            Ok(fetch) => {
                let mut part = |s: &str| {
                    text.push_str(s);
                    text.push('\0');
                };
                let method =
                    crate::pack::count(METHODS.iter().position(|m| *m == fetch.method).unwrap())
                        + 1;
                let body = crate::pack::count(
                    ["", "json", "graphql"]
                        .iter()
                        .position(|b| *b == fetch.body)
                        .unwrap(),
                );
                a.extend([0, method, body, crate::pack::count(fetch.headers.len())]);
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
                        u32::from(pg.max_pages),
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
                a.push(crate::pack::count(es.len()));
                for e in es {
                    let line = d
                        .lines
                        .iter()
                        .position(|l| l.span == e.span)
                        .map_or(u32::MAX, crate::pack::count);
                    a.push(line);
                    text.push_str(e.id);
                    text.push('\0');
                    text.push_str(&e.message);
                    text.push('\0');
                }
            }
        }
        packet(6, &p, &args, &a, &text);
    }
}
