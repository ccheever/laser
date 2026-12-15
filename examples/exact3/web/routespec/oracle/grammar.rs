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
        if i % 3 != 0 {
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
        count += 1;
    }
    println!("{count} generated route plans matched");
}
