// @ref LLP 0046.044.006#review-revision — same K entry and same
// source rows for three independently linked, checked test bodies.
macro_rules! field_method {
    ($call:ident,$binding:literal,$init:ident,$observe:ident) => {
        mod $call {
            include!($binding);
        }
        unsafe extern "C" {
            fn $init();
            fn $observe(on: i32);
        }
        fn $call(g: &Graph, s: &mut State, limit: u64) -> u64 {
            let [x, y] = s;
            $call::invoke_prepared(
                g.rows.as_flattened(),
                g.edges.as_flattened(),
                g.defs.as_flattened(),
                g.uses.as_flattened(),
                x.as_flattened_mut(),
                y.as_flattened_mut(),
                limit,
            )
            .unwrap()
        }
    };
}
field_method!(prior, "prior.rs", prior_init, prior_observe);
field_method!(scanned, "scanned.rs", scanned_init, scanned_observe);
field_method!(loaded, "loaded.rs", loaded_init, loaded_observe);

// @ref LLP 0046.044.007#trial — compare both loop bodies with
// the independent check performed during the validator's walk.
#[cfg(feature = "reuse")]
field_method!(walked, "walked.rs", walked_init, walked_observe);
#[cfg(feature = "reuse")]
field_method!(reused, "reused.rs", reused_init, reused_observe);
#[cfg(feature = "reuse")]
const CHOICE: Solve = reused;
#[cfg(not(feature = "reuse"))]
const CHOICE: Solve = loaded;

fn field_observe(active: i32) {
    // One synchronous test thread owns the private adapters.
    unsafe {
        if active != 0 {
            prior_init();
            scanned_init();
            loaded_init();
            #[cfg(feature = "reuse")]
            {
                walked_init();
                reused_init();
            }
        }
        prior_observe(active);
        scanned_observe(active);
        loaded_observe(active);
        #[cfg(feature = "reuse")]
        {
            walked_observe(active);
            reused_observe(active);
        }
    }
}

fn field_control(n: usize, long: bool) -> Graph {
    let mut g = Graph {
        rows: (0..n)
            .map(|i| {
                let target = if long {
                    i.checked_sub(1)
                } else {
                    (i + 1 < n).then_some(i + 1)
                };
                [
                    target.map_or(u32::MAX, |j| 4 * j as u32),
                    4 * i as u32,
                    0,
                    0,
                ]
            })
            .collect(),
        defs: vec![[0; 4]; n],
        uses: vec![[0; 4]; n],
        edges: vec![],
    };
    g.uses[if long { 0 } else { n - 1 }] = [0, 0, 0, 1];
    g
}

pub fn compare_fields() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    if action == "check" {
        fixtures();
        small();
    }
    field_observe(1);
    for (app, arg) in args.enumerate() {
        let name = ["mini", "dashboard"][app];
        let bytes = std::fs::read(arg).unwrap();
        let m = ibex_bc::verify_module_header(&bytes).unwrap();
        let funcs = (0..m.header.num_functions)
            .map(|i| super::super::analyze_function(&m, i).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(funcs.len(), [66, 47][app]);
        let graphs = funcs
            .iter()
            .map(|f| {
                flow::prepare(&f.insts, &f.handlers, f.meta.num_regs)
                    .unwrap()
                    .0
            })
            .collect::<Vec<_>>();
        let synthetic = [field_control(96, false), field_control(96, true)];
        if action == "check" {
            let arms = [
                prior as Solve,
                scanned,
                loaded,
                #[cfg(feature = "reuse")]
                walked,
                #[cfg(feature = "reuse")]
                reused,
            ];
            for active in [1, 0] {
                field_observe(active);
                let mut count = 0;
                for (f, g) in funcs.iter().zip(&graphs) {
                    let answer = isolated(f);
                    let log = trace(f);
                    for method in arms.into_iter().chain([matched as Solve, fast]) {
                        assert_eq!(full(f, method, false), answer);
                        for limit in (0..=log.len() as u64).chain([g.budget()]) {
                            let mut s = g.empty();
                            let mut expected = g.empty();
                            assert_eq!(method(g, &mut s, limit), matched(g, &mut expected, limit));
                            assert_eq!(s, expected);
                            if limit > 0 {
                                assert_eq!(s, log[(limit as usize).min(log.len()) - 1]);
                            }
                        }
                    }
                    count += verify_write(f);
                }
                for (i, g) in synthetic.iter().enumerate() {
                    let mut expected = g.empty();
                    let n = matched(g, &mut expected, g.budget());
                    // The terminal self edge changes the after column
                    // on pass two. In the reverse case, next rows still
                    // have work while that change propagates.
                    assert_eq!(n, [3, 97][i]);
                    for method in arms {
                        let mut s = g.empty();
                        assert_eq!(method(g, &mut s, g.budget()), n);
                        assert_eq!(s, expected);
                    }
                }
                eprintln!("fields {name} observed={active} prefixes={count}");
            }
            continue;
        }
        field_observe(0);
        for (key, left, right) in [
            ("scan", prior as Solve, scanned as Solve),
            ("body", scanned, loaded),
            ("total", prior, CHOICE),
            #[cfg(feature = "reuse")]
            ("audit", prior, walked),
            #[cfg(feature = "reuse")]
            ("shorter", walked, reused),
            #[cfg(feature = "reuse")]
            ("move", loaded, reused),
            #[cfg(feature = "reuse")]
            ("move_full", scanned, walked),
            ("noise", CHOICE, CHOICE),
            ("matched", matched, CHOICE),
            ("rust", prepared_rust, CHOICE),
            ("portable", fast, CHOICE),
            ("base", base, CHOICE),
        ] {
            pairs::pair(
                &action,
                name,
                &format!("rows_field_{key}"),
                rows(&graphs, left, true),
                rows(&graphs, right, true),
            );
            pairs::pair(
                &action,
                name,
                &format!("live_field_{key}"),
                live(&funcs, left, false),
                live(&funcs, right, false),
            );
            if matches!(
                key,
                "scan" | "body" | "total" | "audit" | "shorter" | "move" | "move_full"
            ) || (cfg!(feature = "reuse") && key == "matched")
            {
                for (kind, g) in ["short", "long"].into_iter().zip(&synthetic) {
                    let one = std::slice::from_ref(g);
                    pairs::pair(
                        &action,
                        name,
                        &format!("rows_{kind}_{key}"),
                        rows(one, left, true),
                        rows(one, right, true),
                    );
                }
            }
        }
        pairs::pair(
            &action,
            name,
            "live_field_original",
            original(&funcs, false),
            live(&funcs, CHOICE, false),
        );
        pairs::pair(
            &action,
            name,
            "live_field_specialized",
            integrated::<false, false>(&funcs),
            live(&funcs, CHOICE, false),
        );
        pairs::pair(
            &action,
            name,
            "live_field_writer",
            written::<false>(&funcs),
            live(&funcs, CHOICE, false),
        );
    }
}
