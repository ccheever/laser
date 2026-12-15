// Boundary inputs from the independent audit. Use the stock implementation for every answer.
fn browser_edges(v: &mut Vectors) {
    for byte in 0..=127u8 {
        let s = format!("/a{0}z?q=a{0}z#a{0}z", char::from(byte));
        v.optional(0, &s, "", "", Some(stock::url::canonical(&s)));
        v.optional(1, &s, "", "", Some(stock::fragment_of(&s)));
        v.optional(2, &s, "", "", Some(stock::encode_fragment(&s)));
        v.optional(5, &s, "", "", Some(stock::encode_uri_component(&s)));
    }
    for byte in 0..=255u8 {
        for s in [format!("%{byte:02X}"), format!("x%{byte:02x}y")] {
            v.optional(8, &s, "", "", Some(stock::decode_url(&s, false)));
        }
    }
    for s in [
        "%F4%90%80%80",
        "%ED%A0%80",
        "%ED%9F%BF",
        "%F4%8F%BF%BF",
        "%ED%BF%BF",
        "%ED%A0%80%ED%B0%80",
        "%EE%80%80",
        "%F5%80%80%80",
        "%C0%80",
        "%C1%BF",
        "%C2%80",
        "%E0%9F%BF",
        "%E0%A0%80",
        "%F0%8F%BF%BF",
        "%F0%90%80%80",
        "%F0%90%80",
        "%E1%80x",
        "%0G",
        "%G0",
        "%+1",
        "%é",
        "%2525",
        "%1",
        "%%",
    ] {
        for plus in [false, true] {
            v.optional(8 + plus as u32, s, "", "", Some(stock::decode_url(s, plus)));
        }
    }
    for s in [
        "HTTP://x",
        "hTtPs://x/a",
        "HtTp:/a",
        "htt://x",
        "httpx://x",
        "a:b",
        "+a:b",
        "a+b.c-d://x",
        "1a:x",
    ] {
        v.optional(3, s, "", "", Some(stock::location_of(s)));
    }
    for part in [
        ".", "..", "%2e", "%2E", ".%2E", "%2e.", "%2e%2E", "%2E%2e", "...", ".%2",
    ] {
        for s in [
            format!("/a/{part}/b"),
            format!("/a\\{part}?q"),
            format!("/{part}#z"),
        ] {
            v.optional(0, &s, "", "", Some(stock::url::canonical(&s)));
        }
    }
    for (s, scheme, template) in [
        ("a:b", "x", "/open?q=%s"),
        ("a:b", "A", "/open?q=%s"),
        ("a:b", "", "/%s"),
        ("ab:c", "ax", "/%s"),
        ("a:b", "a", "/%s%s%s"),
        ("a:b", "a", "/#%s"),
    ] {
        v.optional(
            4,
            s,
            scheme,
            template,
            stock::protocol_location_of(s, scheme, template),
        );
    }
    for (s, k) in [
        ("/p?sort&sort=2", "sort"),
        ("/p?sort&x=2", "sort"),
        ("/p?x&sort=3", "sort"),
        ("/p?=x&=z", ""),
        ("/p?s%6Frt=2", "sort"),
        ("/?%FF=x", "�"),
        ("/?a+b=x", "a b"),
    ] {
        v.optional(10, s, k, "", Some(stock::search_param_url(s, k)));
    }
}

fn redirect_edges(v: &mut Vectors) {
    fn record(v: &mut Vectors, t: &Routes, rules: &[Redirect], inputs: &[&str]) {
        let mut cfg = rows_config(t.rows());
        for rule in rules {
            let pairs = list(rule.param_map.iter().map(|(k, s)| format!("{k}:{s}")));
            cfg.push_str(&format!(
                "\n>|{}|{}|{pairs}|{}",
                rule.from_pattern, rule.to_route, rule.status
            ));
        }
        for s in inputs {
            let result = RedirectTable::new(t, rules).and_then(|r| r.resolve(s));
            let st = result
                .as_ref()
                .ok()
                .and_then(|r| r.status)
                .unwrap_or_default();
            v.text(23, s, "", &cfg, st.into(), result.map(|r| r.url));
        }
    }
    let t = Routes::new(notes_routes()).unwrap();
    let first = Redirect {
        from_pattern: "/old-note/:old",
        to_route: "note",
        param_map: &[("id", "old")],
        status: 301,
    };
    let other = Redirect {
        from_pattern: "/old-note/:other",
        param_map: &[("id", "other")],
        status: 308,
        ..first
    };
    let literal = Redirect {
        from_pattern: "/old-note/new",
        to_route: "newNote",
        param_map: &[],
        status: 307,
    };
    let second = Redirect {
        from_pattern: "/legacy/:old",
        status: 302,
        ..first
    };
    for rules in [
        &[first, other],
        &[first, first],
        &[literal, first],
        &[first, literal],
        &[first, second],
    ] {
        record(v, &t, rules, &["/old-note/3", "/legacy/7"]);
    }
    record(v, &t, &[], &["/notes/3", "/old-note/3"]);
    record(
        v,
        &t,
        &[first],
        &[
            "/old-note/.",
            "/old-note/..",
            "/old-note/%2E",
            "/old-note/%2e%2E",
            "/old-note/a%2Fb",
            "/old-note/%2f",
            "/old-note/a%5Cb",
            "/old-note/",
            "/old-note//",
            "/old-note/%FF",
            "/old-note/%zz",
            "/old-note/4?offset=-1#x",
            "/old-note/01",
            "/old-note/9007199254740992",
            "old-note/4",
            "/old-%6Eote/7",
        ],
    );
    for path in [
        "xn/:old",
        "/x/:old/:old",
        "/x/:1x",
        "/x/:",
        "/x/:a-b",
        "/x//:old",
        "/x/:old/",
        "/é/:old",
        "/x/:$x_1",
    ] {
        record(
            v,
            &t,
            &[Redirect {
                from_pattern: path,
                ..first
            }],
            &["/x/7"],
        );
    }
    for rule in [
        Redirect {
            from_pattern: "/n/:old/:o2",
            param_map: &[("id", "old"), ("id", "o2")],
            ..first
        },
        Redirect {
            param_map: &[("id", "other")],
            ..first
        },
        Redirect {
            to_route: "missing",
            ..first
        },
        Redirect {
            to_route: "notes",
            ..first
        },
        Redirect {
            param_map: &[],
            ..first
        },
        literal,
    ] {
        record(v, &t, &[rule], &["/old-note/new"]);
    }
    for status in [0, 300, 301, 302, 303, 306, 307, 308, 309, 65535] {
        record(v, &t, &[Redirect { status, ..first }], &["/old-note/7"]);
    }
    for pages in [vec![], vec!["7".to_owned()]] {
        let table =
            Routes::with_static_pages(notes_routes(), [("note", StaticPages::new(pages))]).unwrap();
        for path in ["/notes/:old", "/notes/new"] {
            let rule = Redirect {
                from_pattern: path,
                ..literal
            };
            let cfg = rows_config(table.rows())
                .lines()
                .zip(table.rows())
                .map(|(s, row)| {
                    if row.name == "note" {
                        format!(
                            "{s}|+{}",
                            if table.static_pages("note").unwrap().is_empty() {
                                ""
                            } else {
                                "7"
                            }
                        )
                    } else {
                        s.to_owned()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
                + &format!("\n>|{path}|newNote||307");
            let input = "/notes/new";
            let result = RedirectTable::new(&table, &[rule]).and_then(|r| r.resolve(input));
            let st = result
                .as_ref()
                .ok()
                .and_then(|r| r.status)
                .unwrap_or_default();
            v.text(23, input, "", &cfg, st.into(), result.map(|r| r.url));
        }
    }
}

fn model_edges(v: &mut Vectors) {
    for s in ["/?q=a&qq=b", "/?qq=b&q=a", "/?qqq=3&q=1&qq=2"] {
        v.text(
            12,
            s,
            "q,qq,qqq",
            "",
            0,
            web_entry_query(s, |k| matches!(k, "q" | "qq" | "qqq")),
        );
    }
    // Broad, shallow trees reach the size limit independently of the depth limit.
    let names: Vec<_> = (0..64).map(|i| format!("slot{i:02}")).collect();
    let outlets: Vec<_> = names.iter().map(String::as_str).collect();
    let places: Vec<_> = outlets.iter().copied().map(Place::Outlet).collect();
    let rows = [
        Route {
            outlets: &outlets,
            ..notes_routes()[0].clone()
        },
        Route {
            places: &places,
            ..notes_routes()[2].clone()
        },
    ];
    let t = Routes::new(&rows).unwrap();
    for count in [63, 64, 65] {
        let s = format!(
            "/?{}",
            outlets[..count - 1]
                .iter()
                .map(|k| format!("_outlet.{k}=%2Fcompose"))
                .collect::<Vec<_>>()
                .join("&")
        );
        let opened = t.open(&s);
        if count <= 64 {
            assert!(opened.is_ok(), "{opened:?}");
        } else {
            assert_eq!(opened.as_ref().unwrap_err().reason, Reason::Limit);
        }
        v.parse(13, &t, &Query, &s);
    }
}

// Separate ABI loan/retry probes. These deliberately exceed Pilot's fixed-array limit.
fn loan_probes() {
    let mut v = Vectors {
        file: BufWriter::new(
            File::create(std::path::Path::new(env!("S")).join("loans.bin")).unwrap(),
        ),
        n: 0,
    };
    for size in [300_000, 1_048_576] {
        let raw = "x".repeat(size);
        v.optional(0, &raw, "", "", Some(stock::url::canonical(&raw)));
        v.optional(3, &raw, "", "", Some(stock::location_of(&raw)));
    }
    v.file.flush().unwrap();
}
