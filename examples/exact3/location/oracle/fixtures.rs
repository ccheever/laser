fn escape(s: &str) -> String {
    stock::encode_uri_component(s)
        .replace('!', "%21")
        .replace('*', "%2A")
        .replace('(', "%28")
        .replace(')', "%29")
        .replace('\'', "%27")
}

fn list(parts: impl Iterator<Item = String>) -> String {
    parts.collect::<Vec<_>>().join(",")
}

pub fn config(table: &Routes) -> String {
    rows_config(table.rows())
}
fn rows_config(rows: &[Route]) -> String {
    rows.iter()
        .map(|r| {
            let defs = list(r.params.iter().map(|d| {
                let (tag, variants) = match d.kind {
                    Kind::Text => (0, String::new()),
                    Kind::Uint => (1, String::new()),
                    Kind::Bool => (2, String::new()),
                    Kind::SafeUint => (3, String::new()),
                    Kind::SafeInt => (4, String::new()),
                    Kind::Enum(v) => (5, v.iter().map(|x| escape(x)).collect::<Vec<_>>().join("+")),
                };
                format!("{}:{tag}:{}:{variants}", escape(d.name), d.required as u8)
            }));
            let places = list(r.places.iter().map(|p| {
                match p {
                    Place::Main => "M",
                    Place::Context => "C",
                    Place::Outlet(n) => n,
                }
                .into()
            }));
            format!(
                "{}|{}|{defs}|{places}|{}|{}|{}|{}|{}",
                r.name,
                r.pattern,
                r.contexts.join(","),
                r.default_context.unwrap_or(""),
                r.outlets.join(","),
                r.parent.unwrap_or(""),
                r.presentation as u32
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn trace(table: &Routes, mut projection: Projection) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend((projection.modals.len() as u64).to_le_bytes());
    bytes.extend((projection.columns.len() as u64).to_le_bytes());
    while let Some(pane) = projection
        .modals
        .last()
        .or_else(|| projection.columns.last())
    {
        bytes.extend((pane.address.len() as u64).to_le_bytes());
        for part in pane.address.iter().rev() {
            bytes.extend((part.len() as u64).to_le_bytes());
            bytes.extend(part.as_bytes());
        }
        let n = pane.stack.len();
        bytes.extend((n as u64).to_le_bytes());
        for _ in 0..n {
            let d = projection.active().unwrap().clone();
            assert_eq!(projection.pop(), Some(d.clone()));
            let mut raw = Vec::new();
            fn text(out: &mut Vec<u8>, s: &str) {
                out.extend((s.len() as u64).to_le_bytes());
                out.extend(s.as_bytes());
            }
            text(&mut raw, d.route());
            raw.extend((d.params().len() as u64).to_le_bytes());
            for (k, v) in d.params() {
                text(&mut raw, k);
                match v {
                    Parameter::Text(s) => {
                        raw.push(0);
                        text(&mut raw, s)
                    }
                    Parameter::Uint(n) => {
                        raw.push(1);
                        raw.extend(n.to_le_bytes())
                    }
                    Parameter::Bool(b) => raw.extend([2, *b as u8]),
                    Parameter::SafeUint(n) => {
                        raw.push(3);
                        raw.extend(n.to_le_bytes())
                    }
                    Parameter::SafeInt(n) => {
                        raw.push(4);
                        raw.extend(n.to_le_bytes())
                    }
                    Parameter::Enum(s) => {
                        raw.push(5);
                        text(&mut raw, s)
                    }
                }
            }
            assert!(table.row(d.route()).is_ok());
            bytes.extend(raw);
        }
    }
    bytes
}

fn browsers(v: &mut Vectors) {
    let mut inputs: Vec<String> = [
        "",
        ".",
        "..",
        "/a/..//b",
        "/a/%2e%2E///",
        "/doc?sort=a+b#?sort=c",
        "myapp:///posts/42",
        "file:///tmp/x",
        "HTTP://x/a?b=1#c",
        "myapp:foo",
        "%FF%E2%82x%00",
        " a\n\r\t ",
        "ä🧭",
        "https:/\\x?b#f",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let atoms = [
        "%20", "%2e", "%", "%C3", "%AF", "%FF", "%00", ".", "..", "/", "?", "#", "=", "&", "\\",
        " ", "\t", "\0", "\r", "🧭", "é", "~", "\u{7f}", "sort", "+", "a", "^", "'", "@", "\u{1}",
        "%EF%BF", "%F0%9F",
    ];
    let mut z = 0x92bc4319u32;
    for i in 0..2048 {
        let mut s = String::from(["", "/", "myapp:", "http://", "/x?sort="][i % 5]);
        for _ in 0..i % 39 {
            z ^= z << 13;
            z ^= z >> 17;
            z ^= z << 5;
            s.push_str(atoms[z as usize % atoms.len()]);
        }
        inputs.push(s);
    }
    for s in &inputs {
        for (op, value) in [
            (0, stock::url::canonical(s)),
            (1, stock::fragment_of(s)),
            (2, stock::encode_fragment(s)),
            (3, stock::location_of(s)),
            (5, stock::encode_uri_component(s)),
            (8, stock::decode_url(s, false)),
            (9, stock::decode_url(s, true)),
            (10, stock::search_param_url(s, "sort")),
        ] {
            v.optional(op, s, "sort", "", Some(value));
        }
        v.optional(
            4,
            s,
            "myapp",
            "/open?q=%s",
            stock::protocol_location_of(s, "myapp", "/open?q=%s"),
        );
        v.optional(7, s, "", "", stock::fragment_id(s));
        match stock::encode_route_segment(s) {
            Ok(x) => v.optional(6, s, "", "", Some(x)),
            Err(e) => v.save(
                6,
                s.as_bytes(),
                "",
                "",
                0,
                e.reason as u32 + 1,
                e.detail.as_bytes(),
                e.fix,
            ),
        }
    }
    for t in ["//%s", "/%s/%s", "/%s#", "%s", "/none", "/%s/.."] {
        v.optional(
            4,
            "MYAPP:x",
            "myapp",
            t,
            stock::protocol_location_of("MYAPP:x", "myapp", t),
        );
    }
    for (s, k) in [
        ("/doc#tab?sort=recent", "sort"),
        ("/doc?sort=asc#tab?sort=recent", "sort"),
        ("/doc?sort=asc#tab?other=1", "other"),
        ("/doc?#tab?sort=recent", "sort"),
        ("/doc?#sort=recent", "sort"),
        ("/doc?a=1&b=hello+world#sec?c=3", "b"),
    ] {
        v.optional(10, s, k, "", Some(stock::search_param_url(s, k)));
    }
    for s in [
        "myapp:/posts/42",
        "myapp:///posts/42",
        "myapp://posts/42",
        "file:///tmp/x",
        "myapp:/posts/42?a=1#h",
    ] {
        v.optional(3, s, "", "", Some(stock::location_of(s)));
    }
    for s in [
        "/?q=a&junk&%zz&=a&_context=%2F",
        "/?q=1&q=2",
        "/?q=%ff",
        "/?z=1#frag",
        "/?q",
        "/?q=a+z",
    ] {
        v.text(12, s, "q", "", 0, web_entry_query(s, |k| k == "q"));
    }
}

fn fixtures(v: &mut Vectors) {
    let d = design();
    let child = leaf(&d, "document", &[("document", text("a"))]);
    let pair = loc(
        &d,
        child.destination.clone(),
        None,
        &[("secondary", child.clone())],
    );
    v.text(
        44,
        &d.url(&pair).unwrap(),
        &d.url(&child).unwrap(),
        &config(&d),
        0,
        Ok(owners::measure(&d, &pair).to_string()),
    );
    for url in [
        "/documents/a",
        "/documents/a?_outlet.secondary=%2Fdocuments%2Fb#hi",
        "/documents/a?preview=true&selection=18446744073709551615#x",
    ] {
        let value = d.open_with_fragment(url).unwrap();
        v.round(&d, &value);
        let b = value.serialize(&d).unwrap();
        let mut record = |x: &[u8]| {
            v.binary(
                16,
                x,
                &config(&d),
                d.restore(x)
                    .and_then(|y| d.url_with_fragment(&y))
                    .map(String::into_bytes),
            )
        };
        for i in 0..b.len() {
            record(&b[..i]);
            let mut x = b.clone();
            x[i] ^= 255;
            record(&x);
        }
        let mut x = b.clone();
        x[3] = 2;
        record(&x);
        x = b.clone();
        x.push(0);
        record(&x);
        if url == "/documents/a" {
            let i = b.iter().rposition(|&c| c == b'a').unwrap();
            x = b.clone();
            x[i] = b'b';
            record(&x);
        }
    }
    let t = product();
    for s in [
        "/products/-1",
        "/products/18446744073709551616",
        "/products/42?variant=1&variant=2",
        "/products/42?variant=1&%76ariant=2",
        "/products/42?product=42",
        "/products/42?unknown=1",
        "/products/42?variant",
        "/products/42#section",
        "/products/%",
        "/products/%+1",
        "/products/%FF",
        "/products/42?_context=%2Fsearch",
        "/products/42?_context=%2Fproducts%2F1",
        "/products/42?_outlet.secondary=%2Fproducts%2F1",
        "/products/42?_other=1",
        "https://example.test/products/42",
        "//products/42",
        "/missing",
    ] {
        v.parse(13, &t, &Query, s);
    }
    let mut seed = 0x8a179c421b37ee91u64;
    for _ in 0..1024 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        v.parse(
            13,
            &t,
            &Query,
            &format!("/products/00{seed}?variant={}", seed.rotate_left(8)),
        );
    }
    for s in [
        "/products/00042?variant=0003",
        "/%70roducts/%34%32?%76ariant=3",
        "/products/42?_context=%2fshop",
        "/products/42?",
        "/products/42?variant=3&_context=%2Fsearch%3Fq%3Da%2Bb",
    ] {
        v.parse(13, &t, &Query, s);
    }
    for s in [
        "/documents/.",
        "/documents/..",
        "/documents/a%2Fb",
        "/documents/a%5Cb",
        "/documents/a?preview=1",
    ] {
        v.parse(13, &d, &Query, s);
    }
    let t = Routes::new(notes_routes()).unwrap();
    for s in [
        "/notes/9007199254740991?offset=-9007199254740991",
        "/notes/9007199254740992",
        "/notes/1?offset=-9007199254740992",
        "/notes/7#sec",
        "/notes/7# section ",
        "/notes/7#section 1",
        "/notes/7#section%202",
        "/notes/7#",
        "/notes/8#section 1",
    ] {
        v.parse(13, &t, &Query, s);
        let value = t.open_with_fragment(s);
        if let Ok(ref x) = value {
            v.round(&t, x);
        }
        v.text(
            14,
            s,
            "",
            &config(&t),
            0,
            value.and_then(|x| t.url_with_fragment(&x)),
        );
    }
    for (path, map, status) in [
        ("/n/:old", &[("id", "old")][..], 301),
        ("/notes/:old", &[("id", "old")], 301),
        ("/old-note", &[], 301),
        ("/n/:old", &[("id", "old")], 200),
        ("/n/:old/:extra", &[("id", "old"), ("bogus", "extra")], 301),
    ] {
        let rules = [Redirect {
            from_pattern: path,
            to_route: "note",
            param_map: map,
            status,
        }];
        let cfg = format!(
            "{}\n>|{path}|note|{}|{status}",
            config(&t),
            list(map.iter().map(|(k, s)| format!("{k}:{s}")))
        );
        for s in [
            "/n/42?offset=-3#section 1",
            "/notes/42",
            "/n/nope",
            "/n/42?offset=1\r\nLocation: https://evil.example",
            "/n/42?offset=1 2",
        ] {
            let result = RedirectTable::new(&t, &rules).and_then(|r| r.resolve(s));
            let st = result
                .as_ref()
                .ok()
                .and_then(|r| r.status)
                .unwrap_or_default();
            v.text(23, s, "", &cfg, st.into(), result.map(|r| r.url));
        }
    }
    roots(v);
}

fn roots(v: &mut Vectors) {
    let root = Route {
        name: "root",
        pattern: "/",
        params: &[],
        places: &[Place::Main],
        contexts: &[],
        default_context: None,
        outlets: &[],
        parent: None,
        presentation: Presentation::Column,
    };
    let detail = Route {
        name: "detail",
        pattern: "/notes/:id",
        params: &[Param {
            name: "id",
            kind: Kind::Text,
            required: true,
        }],
        ..root.clone()
    };
    let pair = [root.clone(), detail];
    let table = Routes::new(&pair).unwrap();
    for s in [
        "/",
        "/?",
        "/notes/1",
        "/notes/%31",
        "/notes/%c3%a9",
        "/?q=1",
    ] {
        v.parse(13, &table, &Query, s);
    }
    let duplicate = [
        root.clone(),
        Route {
            name: "other",
            ..root.clone()
        },
    ];
    for n in [1, 2] {
        v.text(
            11,
            "",
            "",
            if n == 1 {
                "root|/||M"
            } else {
                "root|/||M\nother|/||M"
            },
            0,
            Routes::new(&duplicate[..n]).map(|_| String::new()),
        );
    }
    for name in [
        "q",
        "MixedCase",
        "snake_case",
        "a b",
        "é",
        "\u{feff}key",
        "\0",
        "",
        "_reserved",
    ] {
        let params = [Param {
            name,
            kind: Kind::Text,
            required: false,
        }];
        let rows = [Route {
            params: &params,
            ..root.clone()
        }];
        let t = Routes::new(&rows);
        let cfg = format!("root|/|{}:0:0|M", escape(name));
        v.text(
            11,
            "",
            "",
            &cfg,
            0,
            t.as_ref().map(|_| String::new()).map_err(Clone::clone),
        );
        if let Ok(t) = t {
            if name == "q" {
                v.parse(13, &t, &Query, "/?q=%c3%a9+");
            }
            let values = if name == "q" {
                ["", "0", "é", "+", "a b", "/", "?", "&", "'", "%"]
                    .map(String::from)
                    .to_vec()
            } else {
                vec![
                    "\0\u{1}\n\t\u{7f}\u{85}".into(),
                    "x".repeat(257),
                    "é".repeat(32768),
                ]
            };
            for text in values {
                let d = t
                    .destination("root", [(name.to_owned(), Parameter::Text(text))].into())
                    .unwrap();
                let value = t.location(d, None, Default::default()).unwrap();
                v.round(&t, &value);
                v.parse(13, &t, &Query, &t.url(&value).unwrap());
            }
        }
    }
}

fn declaration(rows: &[Declared], params: &[&str], queries: &[&str]) -> String {
    let mut cfg = format!("!|{}|{}", params.join(","), queries.join(","));
    for r in rows {
        let parent = r.parent.map(|n| n.to_string()).unwrap_or_default();
        let flag = if r.notfound {
            "N"
        } else if r.tab {
            "T"
        } else {
            "D"
        };
        cfg.push_str(&format!(
            "\n{}|{}||||||{parent}|||{flag}",
            r.name, r.pattern
        ));
    }
    cfg
}
fn declarations(v: &mut Vectors) {
    for seed in 1..20_000u64 {
        let mut d = Draw(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let rows = rows(&mut d);
        let params: Vec<_> = (0..d.below(3)).map(|_| d.pick(&PARAMS)).collect();
        let queries: Vec<_> = (0..d.below(3)).map(|_| d.pick(&["q", "a", "id"])).collect();
        let url = if d.below(2) == 0 {
            d.pick(&URLS).to_string()
        } else {
            composed(&mut d)
        };
        let cfg = declaration(&rows, &params, &queries);
        for raw in [None, Some(url.as_str())] {
            let res = canonical(&rows, &params, &queries, raw);
            if let (Some(_), Ok(s)) = (raw, &res) {
                v.text(
                    25,
                    s,
                    "",
                    &cfg,
                    0,
                    canonical(&rows, &params, &queries, Some(s)),
                );
            }
            v.text(
                if raw.is_some() { 25 } else { 26 },
                raw.unwrap_or(""),
                "",
                &cfg,
                0,
                res,
            );
        }
    }
}

fn alternatives(v: &mut Vectors) {
    let codecs: [(u32, &dyn Spelling); 4] = [
        (13, &Query),
        (40, &nested::Nested),
        (41, &prefix::Prefix),
        (42, &grouped::Grouped),
    ];
    let mut round = |t: &Routes, x: &Location| {
        v.round(t, x);
        for (op, c) in codecs {
            let url = c.encode(t, x).unwrap();
            v.parse(op, t, c, &url);
            v.text(op + 50, &t.url(x).unwrap(), "", &config(t), 0, Ok(url));
        }
    };
    for case in cases() {
        for (_, x) in case.states {
            round(&case.table, &x);
        }
    }
    let all = exhaustive();
    assert_eq!(all.len(), 1848);
    for (t, x) in all {
        round(&t, &x);
    }
    let mut generator = Generator(0x8a17_9c42_1b37_ee91);
    for case in cases() {
        let t = &case.table;
        for _ in 0..1024 {
            let x = generator.value(&case);
            for (op, c) in codecs {
                let url = c.encode(t, &x).unwrap();
                v.parse(op, t, c, &url);
                let cut = generator.next() as usize % (url.len() + 1);
                for altered in [
                    url[..cut].to_owned(),
                    format!("{}%", &url[..cut]),
                    format!("{url}&unknown=1"),
                ] {
                    v.parse(op, t, c, &altered);
                }
            }
        }
    }
    for (op, c) in codecs {
        let table = design();
        for _ in 0..4096 {
            let n = generator.next() % 96;
            let s: String = (0..n)
                .map(|_| char::from_u32((generator.next() % 0x110000) as u32).unwrap_or('\0'))
                .collect();
            v.parse(op, &table, c, &s);
        }
    }
    let table = product();
    for s in [
        "/search/products/42?q=desk%20lamp&variant=3",
        "/shop/products/42",
        "/search/products/42?q=a&q=b",
        "/search/products/42",
        "/search/products/42?q=a&other=b",
    ] {
        v.parse(40, &table, &nested::Nested, s);
    }
}

fn typed_cases(v: &mut Vectors) {
    let home = Declared {
        name: "home",
        pattern: "/",
        parent: None,
        tab: true,
        notfound: false,
        pages: None,
    };
    let note = Declared {
        name: "note",
        pattern: "/notes/:id",
        parent: Some(0),
        tab: false,
        ..home.clone()
    };
    let settings = Declared {
        name: "settings",
        pattern: "/settings",
        ..home.clone()
    };
    let compose = Declared {
        name: "compose",
        pattern: "/notes/new",
        ..note.clone()
    };
    let rows = [home.clone(), note, settings, compose];
    let id = DeclaredParam {
        route_index: 1,
        name: "id",
        kind: Kind::SafeUint,
        required: true,
        identity: true,
        default_value: None,
    };
    let view = DeclaredParam {
        name: "view",
        kind: Kind::Text,
        required: false,
        default_value: Some("overview"),
        ..id
    };
    let edit = DeclaredParam {
        name: "edit",
        kind: Kind::Bool,
        required: false,
        identity: false,
        default_value: Some("false"),
        ..id
    };
    let section = DeclaredParam {
        route_index: 2,
        name: "section",
        kind: Kind::Text,
        required: false,
        ..id
    };
    let typed = [id, view, edit, section];
    let redirects = [Redirect {
        from_pattern: "/n/:id",
        to_route: "note",
        param_map: &[("id", "id")],
        status: 308,
    }];
    use WindowPolicy::*;
    let policies = [Current, Reuse, Single, New];
    let cfg="!|id,section|\nhome|/|||||||||T|0\nnote|/notes/:id|id:3:1::1,view:0:0::1:overview,edit:2:0::0:false|||||0|||D|1\nsettings|/settings|section:0:0::1||||||||T|2\ncompose|/notes/new||||||0|||D|3\n>|/n/:id|note|id:id|308";
    for (s, origin) in [
        (
            "/notes/42?edit=true&view=overview&_context=%2Fsettings#sec2",
            "",
        ),
        ("/n/42?edit=false", ""),
        (
            "/notes/42?view=history&edit=true#top",
            "https://notes.example/",
        ),
        ("/settings?section=account", ""),
        ("/settings?section=billing", ""),
        ("/notes/new", ""),
        ("/notes/42?edit=true", ""),
        ("/notes/42?edit=false", ""),
        ("/n/7", "\u{2003}https://a///\u{a0}"),
        ("/n/01", ""),
        ("/n/42", " \thttps://x/\u{1680}"),
        ("/n/42", "\u{200A}x\u{3000}"),
        ("/n/42", "\u{1681}x\u{3001}"),
        ("/n/42", "\u{1000}x\u{200B}"),
        ("/n/42", "\u{2100}x\u{3100}"),
        ("/absent", ""),
    ] {
        for (op, policy) in [
            (31, None),
            (33, Some(Current)),
            (34, Some(Reuse)),
            (35, Some(Single)),
            (36, Some(New)),
        ] {
            let origin_opt = (!origin.is_empty()).then_some(origin);
            let r = match policy {
                None => canonical_entity_key(
                    &rows,
                    &["id", "section"],
                    &[],
                    &typed,
                    &redirects,
                    &policies,
                    origin_opt,
                    s,
                ),
                Some(p) => canonical_entity_key_for_policy(
                    &rows,
                    &["id", "section"],
                    &[],
                    &typed,
                    &redirects,
                    p,
                    origin_opt,
                    s,
                ),
            };
            match r {
                Ok(x) => v.optional(op, s, origin, cfg, x),
                Err(e) => v.text(op, s, origin, cfg, 0, Err(e)),
            }
        }
    }
    let rows = [
        home.clone(),
        Declared {
            name: "product",
            pattern: "/product/:id",
            tab: false,
            parent: Some(0),
            ..home.clone()
        },
        Declared {
            name: "search",
            pattern: "/search",
            ..home.clone()
        },
    ];
    let rules = [Redirect {
        from_pattern: "/p/:id",
        to_route: "product",
        param_map: &[("id", "id")],
        status: 308,
    }];
    let cfg="!|id|q\nhome|/|||||||||T\nproduct|/product/:id|id:3:1::1|||||0|||D\nsearch|/search|||||||||T\n>|/p/:id|product|id:id|308";
    for s in [
        "/product/42?_context=%2F",
        "/product/42?_context=%2Fsearch%3Fq%3Dchair#specs",
        "/p/42?_context=%2Fsearch#top",
        "/product/42?_context=%2Fproduct%2F1",
        "/p/01",
    ] {
        v.text(
            27,
            s,
            "",
            cfg,
            0,
            canonical_resolved(&rows, &["id"], &["q"], &[id], &rules, true, Some(s)),
        );
    }
    let search = Declared {
        name: "search",
        pattern: "/search/:sort",
        tab: false,
        ..home.clone()
    };
    let sort = DeclaredParam {
        route_index: 0,
        name: "sort",
        kind: Kind::Enum(&["relevance", "price", "newest"]),
        ..id
    };
    let page = DeclaredParam {
        route_index: 0,
        name: "page",
        required: false,
        identity: false,
        ..id
    };
    let cfg = "!|sort|\nsearch|/search/:sort|sort:5:1:relevance+price+newest:1,page:3:0||||||||D";
    for s in [
        "/search/price?page=2#top",
        "/search/newest?page=3#results",
        "/search/newest?page=01",
        "/search/unknown?page=3",
        "/search/invalid",
    ] {
        v.text(
            27,
            s,
            "",
            cfg,
            0,
            canonical_typed(
                std::slice::from_ref(&search),
                &["sort"],
                &[],
                &[sort, page],
                true,
                Some(s),
            ),
        );
    }
    let home = Declared { tab: false, ..home };
    let bad = [Declared {
        parent: Some(1),
        ..home.clone()
    }];
    v.text(
        26,
        "",
        "",
        &declaration(&bad, &[], &[]),
        0,
        canonical(&bad, &[], &[], None),
    );
    let missing = Declared {
        name: "notfound",
        notfound: true,
        ..home.clone()
    };
    for rows in [
        vec![home.clone(), missing.clone()],
        vec![
            home.clone(),
            Declared {
                name: "item",
                pattern: "/item/:id",
                ..home.clone()
            },
            missing,
        ],
    ] {
        for s in [
            "/a/..//b",
            "/a/../b",
            "/b",
            "/missing/../item/%2F",
            "/item/%2F",
            "/missing/../item/1",
        ] {
            v.text(
                25,
                s,
                "",
                &declaration(&rows, &["id"], &[]),
                0,
                canonical(&rows, &["id"], &[], Some(s)),
            );
        }
    }
    let closed = Declared {
        name: "static",
        pattern: "/articles/:slug",
        pages: Some(StaticPages::new(vec!["intro".into()])),
        ..home.clone()
    };
    let rest = Declared {
        name: "rest",
        pattern: "/articles/:slug",
        ..home.clone()
    };
    let literal = Declared {
        name: "intro",
        pattern: "/articles/intro",
        ..home
    };
    let rows = [closed.clone(), rest];
    for s in ["/articles/intro", "/articles/caf%C3%A9"] {
        let r = match_route_names(&rows, &["slug"], &[], &[s.to_string()].into())
            .map(|set| set.into_iter().collect::<Vec<_>>().join("\n"));
        v.text(
            29,
            s,
            "",
            "!|slug|\nstatic|/articles/:slug||||||||+intro|D\nrest|/articles/:slug|||||||||D",
            0,
            r,
        );
    }
    for rows in [[closed.clone(), literal.clone()], [literal, closed]] {
        let cfg = declaration(&rows, &["slug"], &[]).replace(
            "static|/articles/:slug|||||||||D",
            "static|/articles/:slug||||||||+intro|D",
        );
        v.text(26, "", "", &cfg, 0, canonical(&rows, &["slug"], &[], None));
    }
}

include!(concat!(env!("S"), "/tie_inputs.rs"));
fn round_trip(c: &dyn Spelling, t: &Routes, x: &Location) {
    assert_eq!(&c.parse(t, &c.encode(t, x).unwrap()).unwrap(), x);
}
fn catalogue(v: &mut Vectors, t: &Routes) {
    v.binary(
        46,
        b"",
        &config(t),
        nested::Nested::patterns(t).map(|ps| {
            let mut bytes = vec![];
            for p in ps {
                for s in [p.path.as_str(), p.route, p.context.unwrap_or("")] {
                    bytes.extend((s.len() as u64).to_le_bytes());
                    bytes.extend(s.as_bytes());
                }
            }
            bytes
        }),
    );
}
fn indexes(v: &mut Vectors) {
    for n in [8usize, 64, 512] {
        for mode in 0..4 {
            let mut source = Vec::new();
            for i in 0..n {
                let (name, pattern) = match mode {
                    0 => (format!("r{i}"), format!("/r{i}/:id")),
                    1 | 2 if i < n / 2 => (format!("a{i}"), format!("/a{i}/left")),
                    1 | 2 => (format!("b{}", i - n / 2), format!("/:id/b{}", i - n / 2)),
                    _ => {
                        let mut path = format!("/r{i}");
                        for k in 1..=9 {
                            if i >> (k - 1) & 1 == 1 {
                                path.push_str(&format!("/:c{k}"))
                            } else {
                                path.push_str(&format!("/s{k}"))
                            }
                        }
                        (format!("r{i}"), path)
                    }
                };
                source.push((name, pattern));
            }
            if mode == 2 {
                source.rotate_left(n / 2);
            }
            let params: Vec<Vec<_>> = source
                .iter()
                .map(|(_, s)| {
                    s.split('/')
                        .filter_map(|p| p.strip_prefix(':'))
                        .map(|name| Param {
                            name,
                            kind: Kind::Text,
                            required: true,
                        })
                        .collect()
                })
                .collect();
            let rows: Vec<_> = source
                .iter()
                .zip(&params)
                .map(|((name, pattern), params)| Route {
                    name,
                    pattern,
                    params,
                    places: &[Place::Main],
                    contexts: &[],
                    default_context: None,
                    outlets: &[],
                    parent: None,
                    presentation: Presentation::Column,
                })
                .collect();
            let urls = source
                .iter()
                .map(|(_, p)| {
                    p.split('/')
                        .map(|s| {
                            if s.starts_with(':') {
                                if mode == 0 {
                                    "value"
                                } else {
                                    "x"
                                }
                            } else {
                                s
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("/")
                })
                .collect::<Vec<_>>();
            for op in [47, 48] {
                let t = if op == 47 {
                    Routes::observed(&rows)
                } else {
                    Routes::new(&rows)
                }
                .unwrap();
                let mut names = vec![];
                for url in &urls {
                    let x = t.open(url).unwrap();
                    let s = x.destination().route();
                    names.extend((s.len() as u64).to_le_bytes());
                    names.extend(s.as_bytes());
                }
                let (a, b) = t.path_visits();
                let mut bytes = (a as u64).to_le_bytes().to_vec();
                bytes.extend((b as u64).to_le_bytes());
                bytes.extend(names);
                v.binary(op, urls.join("\n").as_bytes(), &config(&t), Ok(bytes));
            }
        }
    }
}
fn regressions(v: &mut Vectors) {
    for n in [1, 2, 4] {
        let t = scaled(n);
        catalogue(v, &t);
        for row in t.rows() {
            for c in row.contexts {
                v.parse(40, &t, &nested::Nested, &format!("/{c}{}", row.pattern));
            }
        }
    }
    for case in cases() {
        let t = &case.table;
        catalogue(v, t);
        if let Some(shared) = shared_key(t) {
            catalogue(v, &shared);
            let mut r = t
                .rows()
                .iter()
                .find(|r| !r.contexts.is_empty())
                .unwrap()
                .clone();
            let ctx = t.row(r.contexts[0]).unwrap();
            r.pattern = Box::leak(format!("{}{}", ctx.pattern, r.pattern).into_boxed_str());
            r.name = "collision";
            r.contexts = &[];
            r.default_context = None;
            let mut defs = r.params.to_vec();
            for d in ctx.params {
                if !defs.iter().any(|x| x.name == d.name) {
                    defs.push(*d)
                }
            }
            r.params = defs.leak();
            let mut rows = t.rows().to_vec();
            rows.push(r);
            catalogue(v, &Routes::new(&rows).unwrap());
        }
        for (_, x) in case.states {
            if x.context().is_some() || !x.outlets().is_empty() {
                let mut w = Query.read(t, &t.url(&x).unwrap()).unwrap();
                w.context = None;
                w.outlets.clear();
                let lost = Query.write(t, w).unwrap();
                v.text(
                    45,
                    &t.url(&x).unwrap(),
                    &lost,
                    &config(t),
                    0,
                    Ok(x.same_identity(&t.open(&lost).unwrap()).to_string()),
                );
            }
        }
    }
    let t = Routes::new(notes_routes()).unwrap();
    let s = "/notes/7#section 1";
    let x = t.open_with_fragment(s).unwrap();
    for other in ["/notes/7#section%202", "/notes/7#", "/notes/8#section 1"] {
        v.text(
            45,
            s,
            other,
            &config(&t),
            0,
            Ok(x.same_identity(&t.open_with_fragment(other).unwrap())
                .to_string()),
        );
    }
    let t = design();
    let mut rows = t.rows().to_vec();
    rows[1].parent = Some("workbench");
    rows[1].presentation = Presentation::Modal;
    let modal = Routes::new(&rows).unwrap();
    v.round(&modal, &modal.open("/documents/a/inspect").unwrap());
    v.round(&t, &t.open("/documents/a/inspect").unwrap());
    let mut parent = t.rows()[0].clone();
    parent.params = &[Param {
        name: "id",
        kind: Kind::Text,
        required: true,
    }];
    parent.name = "parent";
    parent.pattern = "/parents/:id";
    let child = Route {
        name: "child",
        pattern: "/child",
        parent: Some("parent"),
        ..parent.clone()
    };
    let rows = [parent, child];
    let inherited = Routes::new(&rows).unwrap();
    let mut storage = rows.clone();
    storage[1].parent = None;
    let storage = Routes::new(&storage).unwrap();
    for id in ["a%2Fb", "a%5Cb", ".", "..", "", "a", "a%3Fb", "%C3%A9"] {
        let s = format!("/child?id={id}");
        v.parse(13, &inherited, &Query, &s);
        if let Ok(x) = inherited.open(&s) {
            v.round(&inherited, &x);
        }
        let bytes = storage.open(&s).unwrap().serialize(&storage).unwrap();
        v.binary(
            16,
            &bytes,
            &config(&inherited),
            inherited
                .restore(&bytes)
                .and_then(|x| inherited.url(&x))
                .map(String::into_bytes),
        );
    }
    let mut rows = split().rows().to_vec();
    rows[2].pattern = "/child";
    let table = Routes::new(&rows).unwrap();
    let mut seed = 0x8a17_9c42_1b37_ee91u64;
    let atoms = ["a", "/", "\\", ".", "..", "", "é", "?", "🧭"];
    for _ in 0..1024 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let id = atoms[seed as usize % atoms.len()];
        v.parse(
            13,
            &table,
            &Query,
            &format!("/child?list={}&item={seed}", codec::escape(id)),
        );
    }
    let mut only = t.rows()[0].clone();
    only.places = &[Place::Context];
    v.parse(13, &Routes::new(&[only]).unwrap(), &Query, "/workbench");
    let leaf = leaf(&t, "document", &[("document", text("a"))]);
    let mut x = leaf.clone();
    for _ in 1..MAX_DEPTH {
        x = loc(&t, leaf.destination.clone(), None, &[("secondary", x)])
    }
    for (op, c) in [
        (13, &Query as &dyn Spelling),
        (40, &nested::Nested),
        (41, &prefix::Prefix),
        (42, &grouped::Grouped),
    ] {
        let s = c.encode(&t, &x).unwrap();
        v.parse(op, &t, c, &s);
        let mut w = c.read(&t, &s).unwrap();
        w.outlets.insert("secondary".into(), s);
        v.parse(op, &t, c, &c.write(&t, w).unwrap());
    }
    for mode in 0..4 {
        let mut rows = t.rows().to_vec();
        match mode {
            1 => rows.push(Route {
                name: "other",
                ..rows[1].clone()
            }),
            2 => rows[1].parent = Some("document"),
            3 => rows[1].pattern = "/documents/:missing",
            _ => {}
        }
        v.text(
            11,
            "",
            "",
            &rows_config(&rows),
            0,
            Routes::new(&rows).map(|_| String::new()),
        );
    }
    for reason in [
        Reason::Table,
        Reason::Syntax,
        Reason::Escape,
        Reason::Utf8,
        Reason::UnknownRoute,
        Reason::UnknownParameter,
        Reason::Duplicate,
        Reason::Missing,
        Reason::Type,
        Reason::Placement,
        Reason::Limit,
    ] {
        let e = Refusal {
            reason,
            detail: "a 🧭".into(),
            fix: "adjust route",
        };
        v.text(
            49,
            &format!("{reason:?}"),
            &e.detail,
            e.fix,
            0,
            Ok(e.to_string()),
        );
    }
}
