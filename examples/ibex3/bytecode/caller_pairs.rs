// @ref LLP 0046.044.004#comparison-design — the same private module as
// alternatives.rs, with exactly the same construction and conversion.
mod limited;
mod measured;
unsafe extern "C" {
    fn prepare_image();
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
        let machine = region::<true, true> as Solve;
        let controls = [
            ("safe", flow::scheduled as Solve),
            ("capped", capped),
            ("portable", region::<false, true>),
            ("scan", region::<true, false>),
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
