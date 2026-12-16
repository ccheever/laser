// Compiled beside a clean copy of route_codec under cfg(test). The
// generator supplies only plan fields. Rust constructs the expected
// spec and borrowed parameters using its original functions.
#[test]
fn routespec_generated_plans() {
    use exact_plan::{RedirectsRow, RouteParamKind, RouteParamsRow, RoutesId, StrId};
    use routespec_ffi as k;
    let mut raw =
        contract::compile("routes nav\n  home \"/\"\ncomponent App\n  view\n    text \"Home\"\n")
            .unwrap();
    let mut seed = 1212u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    let mut strings = vec![];
    for _ in 0..4096 {
        let mut s = String::new();
        for _ in 0..next() % 8 {
            let item = [
                "", "a", "/", ":", "a=b", "=", "é", "x", "//", "\n", "\0", "\"", ",", ":x", "🙂",
                "\\",
            ][(next() % 16) as usize];
            s.push_str(item);
        }
        strings.push(s);
    }
    strings.extend(
        [
            "/:x/:x",
            "/:",
            ":a/:b//",
            "/:é/:🙂",
            "x",
            "",
            ",x,,x,",
            "a=b=c,=x,missing",
            "/",
        ]
        .map(str::to_owned),
    );
    let ids = strings
        .iter()
        .map(|s| {
            let id = StrId(raw.strings.len() as u32);
            raw.strings.push(s.as_str());
            id
        })
        .collect::<Vec<_>>();
    let mut count = 0usize;
    let mut dst = vec![0; 16384];
    for i in 0..1_000_000 {
        let pattern = ids[(next() as usize) % ids.len()];
        let list = ids[(next() as usize) % ids.len()];
        let mapping = ids[(next() as usize) % ids.len()];
        let name = if i % 3 == 0 {
            ids[4100]
        } else {
            ids[(next() as usize) % ids.len()]
        };
        raw.routes[0].pattern = pattern;
        raw.routes[0].notfound = i % 13 == 0;
        raw.routes[0].tab = i % 5 == 0;
        raw.route_params.clear();
        raw.query_params.clear();
        raw.redirects.clear();
        if i % 7 == 0 {
            raw.query_params.push(exact_plan::QueryParamsRow { name });
        }
        for j in 0..next() % 4 {
            // The first parameter keeps the shared name; later ones may
            // differ, so identity deduplication compares distinct names.
            let name = if j == 0 { name } else { ids[(next() as usize) % ids.len()] };
            raw.route_params.push(RouteParamsRow {
                route: RoutesId(0),
                name,
                is_query: j != 0 || i % 2 == 1,
                kind: RouteParamKind::ALL[(next() % 5) as usize],
                required: next() % 2 == 0,
                identity: next() % 2 == 0,
                default_value: list,
                enum_values: list,
            });
        }
        for _ in 0..(i % 3 != 0) as u32 + (i % 11 == 0) as u32 {
            raw.redirects.push(RedirectsRow {
                from_pattern: pattern,
                to_route: RoutesId((i % 17 == 0) as u32),
                param_map: mapping,
                status: next(),
            });
        }
        let plan = Plan::new(&raw);
        let packed = super::pack_plan(&plan, None);
        let spec = CodecSpec::from_plan(&plan);
        let expected = pack_spec(&spec);
        let len = k::web_route_codec_read(&packed.0, &mut dst).unwrap();
        assert_eq!(
            len,
            expected.0.len() as i64,
            "spec {i} input {:?}",
            packed.0
        );
        assert_eq!(
            &dst[..len as usize],
            expected.0,
            "spec {i} input {:?}",
            packed.0
        );
        for (mode, values) in [spec.param_names(), spec.all_query_names()]
            .iter()
            .enumerate()
        {
            let answer = serde_json::to_vec(values).unwrap();
            let len = k::web_routespec_names(&expected.0, mode as u32, &mut dst).unwrap();
            assert_eq!(
                len,
                answer.len() as i64,
                "names {i} {mode} input {:?}",
                packed.0
            );
            assert_eq!(
                &dst[..len as usize],
                answer,
                "names {i} {mode} input {:?}",
                packed.0
            );
        }
        if i < 300 {
            super::save(5, Packet(packed.0.clone()), &expected.0);
            super::save(15, Packet(packed.0.clone()), [plan_needs_encoder(&plan) as u8]);
            super::save(1, Packet(expected.0.clone()), serde_json::to_vec(&spec.param_names()).unwrap());
            super::save(2, Packet(expected.0.clone()), serde_json::to_vec(&spec.all_query_names()).unwrap());
        }
        let mut params = Packet::default();
        params.simple(1, 0, 0, 0);
        let mut q = 0;
        for param in &super::plain_locations::location_params(&raw)[0] {
            if param.required {
                let offset = param.name.as_ptr() as usize - raw.str(pattern).as_ptr() as usize;
                params.row(2, 0, offset as u32, 1, param.name, "", &[]);
            } else {
                params.row(3, 0, q, 0, param.name, "", &[]);
                q += 1;
            }
        }
        let len = k::web_routespec_locations(&packed.0, 1, u32::MAX, &mut dst).unwrap();
        assert_eq!(
            len,
            params.0.len() as i64,
            "params {i} input {:?}",
            packed.0
        );
        assert_eq!(
            &dst[..len as usize],
            params.0,
            "params {i} input {:?}",
            packed.0
        );
        if i < 300 {
            super::save(8, Packet(packed.0.clone()), &params.0);
        }
        count += 1;
    }
    println!("{count} generated route plans matched");
}

// emit_codec and GuardExpr::emit_js on generated specifications. Names
// repeat on purpose (shared tab and context names, F1 of the audit),
// parents run past the table up to u32::MAX, and every flag and
// parameter type occurs.
#[test]
fn routespec_generated_codecs() {
    use routespec_ffi as k;
    let mut seed = 4242u64;
    let mut next = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as u32
    };
    const WORDS: [&str; 14] = [
        "a", "b", "t", "", "x", "é", "🙂", "\"", "\\", "\n", "\0", "</script>", "next", "a b",
    ];
    // Segments the location canonicalizer respells (spaces, quotes,
    // backslashes, percent signs, non-ASCII) as well as plain ones.
    const PATTERNS: [&str; 22] = [
        "/", "", "/a", "/:x", "/a/:x", "/:x/:y", "//", "/b/:x/c", "x", "/:", "/é/:🙂", "/a/",
        "/a b", "/\"q\"/:x", "/a\\b", "/%41", "/%", "/~é", "/a?b", "/#", "/:x/a b/:y", "/A/%2f",
    ];
    let presentations: Vec<_> = (0..=255u8)
        .filter_map(exact_plan::RoutePresentation::from_wire)
        .collect();
    fn expr(next: &mut dyn FnMut() -> u32, depth: u32) -> GuardExpr {
        let word = |n: u32| WORDS[(n % WORDS.len() as u32) as usize].to_string();
        match next() % if depth > 2 { 6 } else { 9 } {
            0 => GuardExpr::ParamEq { name: word(next()), value: word(next()) },
            1 => GuardExpr::ParamNe { name: word(next()), value: word(next()) },
            2 => GuardExpr::QueryEq { name: word(next()), value: word(next()) },
            3 => GuardExpr::QueryNe { name: word(next()), value: word(next()) },
            4 => GuardExpr::QueryPresent { name: word(next()) },
            5 => GuardExpr::StateSlot {
                slot: [0, 1, 7, u32::MAX as usize, usize::MAX][(next() % 5) as usize],
            },
            6 => GuardExpr::Not(Box::new(expr(next, depth + 1))),
            7 => GuardExpr::And((0..next() % 4).map(|_| expr(next, depth + 1)).collect()),
            _ => GuardExpr::Or((0..next() % 4).map(|_| expr(next, depth + 1)).collect()),
        }
    }
    let mut space = vec![0u32; 1 << 20];
    let mut buf = vec![0u8; 1 << 16];
    let mut dst = vec![0u8; 1 << 16];
    let total = 1_000_000;
    for i in 0..total {
        let mut r = || next();
        let word = |n: u32| WORDS[(n % WORDS.len() as u32) as usize].to_string();
        let param = |r: &mut dyn FnMut() -> u32| ParamSpec {
            name: word(r()),
            ty: match r() % 5 {
                0 => ParamType::Text,
                1 => ParamType::SafeUint,
                2 => ParamType::SafeInt,
                3 => ParamType::Bool,
                _ => ParamType::Enum((0..r() % 3).map(|_| word(r())).collect()),
            },
            required: r() % 2 == 0,
            identity: r() % 2 == 0,
            default_value: word(r()),
        };
        let n = r() % 5;
        let mut spec = CodecSpec::default();
        for _ in 0..n {
            spec.routes.push(RouteSpec {
                name: ["t", "u", "c", "a", ""][(r() % 5) as usize].into(),
                pattern: PATTERNS[(r() % PATTERNS.len() as u32) as usize].into(),
                parent: match r() % 6 {
                    0 | 1 => None,
                    2 => Some(u32::MAX),
                    3 => Some(n + r() % 3),
                    _ => Some(r() % n.max(1)),
                },
                tab: r() % 2 == 0,
                notfound: r() % 7 == 0,
                presentation: presentations[(r() as usize) % presentations.len()],
                path_params: (0..r() % 3).map(|_| param(&mut r)).collect(),
                query_params: (0..r() % 3).map(|_| param(&mut r)).collect(),
                static_pages: (r() % 4 == 0).then(|| (0..r() % 3).map(|_| word(r())).collect()),
            });
        }
        spec.shared_queries = (0..r() % 3).map(|_| word(r())).collect();
        spec.identity_queries = (0..r() % 2).map(|_| word(r())).collect();
        for _ in 0..r() % 2 {
            spec.redirects.push(StaticRedirect {
                from_pattern: PATTERNS[(r() % PATTERNS.len() as u32) as usize].into(),
                to_route: ["t", "u", "c", "zz"][(r() % 4) as usize].into(),
                param_map: (0..r() % 3).map(|_| (word(r()), word(r()))).collect(),
                status: [301, 302, 307, 308, 0, 65535][(r() % 6) as usize],
            });
        }
        for _ in 0..r() % 2 {
            spec.guards.push(SyncGuard {
                route: ["t", "u", "c", "zz"][(r() % 4) as usize].into(),
                allow: expr(&mut r, 0),
                redirect_to: ["t", "u", "/login", ""][(r() % 4) as usize].into(),
                status: [302, 0, 65535][(r() % 3) as usize],
            });
        }
        spec.has_splits = r() % 2 == 0;
        spec.has_open_window = r() % 3 == 0;
        let expected = emit_codec(&spec);
        let d = pack_spec(&spec).0;
        let got = k::web_route_codec_emit(&d, &mut space, &mut buf, &mut dst).unwrap();
        assert!(got >= 0, "spec {i} refused {got}: {spec:?}");
        assert_eq!(
            std::str::from_utf8(&dst[..got as usize]).unwrap(),
            expected,
            "spec {i}: {spec:?}"
        );
        if i < 400 {
            let d = Packet(d.clone());
            super::save(1, Packet(d.0.clone()), serde_json::to_vec(&spec.param_names()).unwrap());
            super::save(2, Packet(d.0.clone()), serde_json::to_vec(&spec.all_query_names()).unwrap());
            let bits = spec.needs_encoder() as u8
                + 2 * spec.has_route_scoped_queries() as u8
                + 4 * spec.has_typed_params() as u8;
            super::save(3, Packet(d.0.clone()), [bits]);
            if i < 400 {
                super::save(0, d, &expected);
            }
        }
        if let Some(g) = spec.guards.first() {
            let expected = g.allow.emit_js();
            let d = pack_expr(&g.allow).0;
            let got = k::web_routespec_guard_expr(&d, &mut buf, &mut dst).unwrap();
            assert!(got >= 0, "guard {i} refused {got}: {:?}", g.allow);
            assert_eq!(
                std::str::from_utf8(&dst[..got as usize]).unwrap(),
                expected,
                "guard {i}: {:?}",
                g.allow
            );
            if i < 400 {
                super::save(4, Packet(d), &expected);
            }
        }
    }
    println!("{total} generated codec specifications matched");
}
