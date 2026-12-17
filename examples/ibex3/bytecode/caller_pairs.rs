// @ref LLP 0046.044.004#comparison-design — the same private module as
// alternatives.rs, with exactly the same construction and conversion.
mod limited;
mod measured;
unsafe extern "C" {
    fn prepare_image();
}

// @ref LLP 0046.044.005#review-revision — validate the actual timed
// executables in both modes on the original prepared Rust cases.
#[cfg(feature = "handoff")]
mod local;
#[cfg(feature = "handoff")]
mod registers;
#[cfg(feature = "handoff")]
mod wide;
#[cfg(feature = "handoff")]
unsafe extern "C" {
    fn prepare_direct();
    fn prepare_local();
    fn monitor_local(active: i32);
    fn monitor_registers(active: i32);
}
#[cfg(feature = "handoff")]
fn validate_handoff() {
    fn list<T: std::str::FromStr>(s: &str) -> Vec<T> {
        let data = s.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
        if data.is_empty() {
            return vec![];
        }
        data.split(',').map(|x| x.parse().ok().unwrap()).collect()
    }
    unsafe {
        prepare_direct();
        prepare_local()
    };
    let cases = include_str!("solver.cases");
    assert_eq!(cases.lines().count(), 521);
    for observe in [1, 0] {
        unsafe {
            monitor_registers(observe);
            monitor_local(observe)
        };
        for line in cases.lines() {
            let [g, e, d, u, x, y, limit, sep, n, a, b]: [&str; 11] = line
                .split_whitespace()
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            assert_eq!(sep, "=>");
            let (g, e, d, u) = (list(g), list(e), list(d), list(u));
            let (mut x, mut y) = (list(x), list(y));
            let (mut x0, mut y0) = (x.clone(), y.clone());
            let (mut x1, mut y1) = (x.clone(), y.clone());
            let (mut x2, mut y2) = (x.clone(), y.clone());
            let p = limit.parse().unwrap();
            let r = registers::quick(&g, &e, &d, &u, &mut x, &mut y, p).unwrap();
            assert_eq!(r, n.parse::<u64>().unwrap());
            assert_eq!(x, list(a));
            assert_eq!(y, list(b));

            assert_eq!(
                measured::quick(&g, &e, &d, &u, &mut x0, &mut y0, p).unwrap(),
                r
            );
            assert_eq!(
                local::quick(&g, &e, &d, &u, &mut x1, &mut y1, p).unwrap(),
                r
            );
            assert_eq!(x, x1);
            assert_eq!(y, y1);
            assert_eq!(wide::quick(&g, &e, &d, &u, &mut x2, &mut y2, p).unwrap(), r);
            assert_eq!(x, x2);
            assert_eq!(y, y2);
            assert_eq!(x, x0);
            assert_eq!(y, y0);
        }
    }
}

#[cfg(feature = "handoff")]
fn pinned<const LOCAL: bool, const WIDE: bool>(g: &Graph, s: &mut State, limit: u64) -> u64 {
    let [x, y] = s;
    macro_rules! invoke {
        ($m:ident) => {
            $m::quick(
                g.rows.as_flattened(),
                g.edges.as_flattened(),
                g.defs.as_flattened(),
                g.uses.as_flattened(),
                x.as_flattened_mut(),
                y.as_flattened_mut(),
                limit,
            )
            .unwrap()
        };
    }
    if WIDE {
        invoke!(wide)
    } else if LOCAL {
        invoke!(local)
    } else {
        invoke!(registers)
    }
}

fn region<const NATIVE: bool, const QUICK: bool>(g: &Graph, s: &mut State, limit: u64) -> u64 {
    let [x, y] = s;
    macro_rules! call {
        ($module:ident,$f:ident) => {
            $module::$f(
                g.rows.as_flattened(),
                g.edges.as_flattened(),
                g.defs.as_flattened(),
                g.uses.as_flattened(),
                x.as_flattened_mut(),
                y.as_flattened_mut(),
                limit,
            )
            .unwrap()
        };
    }
    match (NATIVE, QUICK) {
        (true, true) => call!(measured, quick),
        (true, false) => call!(measured, limited),
        (false, true) => call!(limited, quick),
        (false, false) => call!(limited, limited),
    }
}

fn capped(g: &Graph, s: &mut State, limit: u64) -> u64 {
    // The prepared Graph has a complete partition and checked targets.
    let mut cap = 2;
    let mut end = 0;
    if limit > 2 && limit != u64::MAX {
        let (r, e) = (g.rows.len() as u64, g.edges.len() as u64);
        let p = limit.min(r + 2);
        if r <= 1024 && e <= 1024 && 42 + 41 * r + 9 * e + p * r * (61 + 30 * e) <= 10_000_000 {
            return flow::scheduled(g, s, p);
        }
        for (i, &[a, b, lo, hi]) in g.rows.iter().enumerate() {
            if lo != end || hi < lo || hi & 1 != 0 || hi as usize / 2 > g.edges.len() {
                return flow::scheduled(g, s, limit);
            }
            let at = i as u32 * 4;
            if a <= at
                || b <= at
                || g.edges[lo as usize / 2..hi as usize / 2]
                    .iter()
                    .any(|e| e[0] <= at)
            {
                cap += 1;
                if cap >= limit {
                    break;
                }
            }
            end = hi;
        }
    }
    flow::scheduled(
        g,
        s,
        if limit == u64::MAX {
            limit
        } else {
            limit.min(cap)
        },
    )
}

pub fn compare_callers() {
    // Checks every linked adapter and body word in each fresh process.
    unsafe { prepare_image() };
    #[cfg(feature = "handoff")]
    validate_handoff();
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    for (app, arg) in args.enumerate() {
        let data = std::fs::read(arg).unwrap();
        let m = ibex_bc::verify_module_header(&data).unwrap();
        let funcs = (0..m.header.num_functions)
            .map(|id| super::analyze_function(&m, id).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(funcs.len(), [66, 47][app]);
        let name = ["mini", "dashboard"][app];
        let graphs = funcs
            .iter()
            .map(|f| {
                flow::prepare(&f.insts, &f.handlers, f.meta.num_regs)
                    .unwrap()
                    .0
            })
            .collect::<Vec<_>>();
        #[cfg(feature = "handoff")]
        let machine = pinned::<true, false> as Solve;
        #[cfg(not(feature = "handoff"))]
        let machine = region::<true, true> as Solve;
        let controls = [
            ("safe", flow::scheduled as Solve),
            ("capped", capped),
            ("portable", region::<false, true>),
            #[cfg(not(feature = "handoff"))]
            ("scan", region::<true, false>),
            #[cfg(feature = "handoff")]
            ("frame", region::<true, true>),
            #[cfg(feature = "handoff")]
            ("registers", pinned::<false, false>),
            #[cfg(feature = "handoff")]
            ("wide", pinned::<true, true>),
            ("ordinary", base),
            ("noise", machine),
        ];
        let verify = || {
            for (g, f) in graphs.iter().zip(&funcs) {
                let trace = super::trace(f);
                let expected = super::isolated(f);
                for (_, solver) in controls {
                    let mut s = g.empty();
                    assert_eq!(solver(g, &mut s, g.budget()), trace.len() as u64);
                    assert_eq!(&s, trace.last().unwrap());
                    assert_eq!(full(f, solver, false), expected);
                }
                assert_eq!(fused::<false, false>(f), expected);
            }
        };
        verify();
        if action == "check" {
            continue;
        }
        #[cfg(feature = "handoff")]
        {
            let empty = (0..graphs.len())
                .map(|_| Graph {
                    rows: vec![],
                    edges: vec![],
                    defs: vec![],
                    uses: vec![],
                })
                .collect::<Vec<_>>();
            pairs::pair(
                &action,
                name,
                "empty_wide",
                rows(&empty, pinned::<true, true>, true),
                rows(&empty, machine, true),
            );
            pairs::pair(
                &action,
                name,
                "empty_registers",
                rows(&empty, pinned::<false, false>, true),
                rows(&empty, machine, true),
            );
            pairs::pair(
                &action,
                name,
                "empty_frame",
                rows(&empty, region::<true, true>, true),
                rows(&empty, machine, true),
            );
        }
        for (tag, other) in controls {
            pairs::pair(
                &action,
                name,
                &format!("rows_{tag}"),
                rows(&graphs, other, true),
                rows(&graphs, machine, true),
            );
            pairs::pair(
                &action,
                name,
                &format!("live_{tag}"),
                live(&funcs, other, false),
                live(&funcs, machine, false),
            );
        }
        pairs::pair(
            &action,
            name,
            "live_facts",
            integrated::<false, false>(&funcs),
            live(&funcs, machine, false),
        );
        pairs::pair(
            &action,
            name,
            "live_original",
            original(&funcs, false),
            live(&funcs, machine, false),
        );
        verify();
    }
}
