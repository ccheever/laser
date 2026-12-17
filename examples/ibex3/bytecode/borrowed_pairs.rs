//! @ref LLP 0046.040.002.001#revised-boundary — compare complete single
//! calls and amortization on real pass-prefix replay separately.
use super::super::{isolated, trace};
use super::*;
mod view {
    include!("view.rs");
}

mod hinted {
    include!("hinted.rs");
}
fn fast(g: &Graph, s: &mut State, limit: u64) -> u64 {
    let v = hinted::CheckedView::new(g.rows.as_flattened(), g.edges.as_flattened())
        .unwrap()
        .unwrap();
    let [x, y] = s;
    v.quick(
        g.defs.as_flattened(),
        g.uses.as_flattened(),
        x.as_flattened_mut(),
        y.as_flattened_mut(),
        limit,
    )
    .unwrap()
}

struct RustView<'g>(&'g Graph);
impl<'g> RustView<'g> {
    fn new(g: &'g Graph) -> Option<Self> {
        g.valid().then_some(Self(g))
    }
    fn quick(&self, s: &mut State, limit: u64) -> u64 {
        let g = self.0;
        if limit == u64::MAX || s.iter().any(|col| col.len() != g.rows.len()) {
            return u64::MAX;
        }
        let cap = price(g, limit, 2).0;
        let mut change = [0; 4];
        let mut dirty = [0; 4];
        for ((u, x), y) in g.uses.iter().zip(&s[0]).zip(&s[1]) {
            for j in 0..4 {
                dirty[j] |= x[j] | y[j];
                change[j] |= u[j];
            }
        }
        if dirty != [0; 4] {
            return u64::MAX;
        }
        wide(g, s, cap, change, false)
    }
}
fn open(g: &Graph) -> view::CheckedView<'_> {
    view::CheckedView::new(g.rows.as_flattened(), g.edges.as_flattened())
        .unwrap()
        .unwrap()
}
fn invoke(v: &view::CheckedView<'_>, g: &Graph, s: &mut State, limit: u64) -> u64 {
    let [x, y] = s;
    v.quick(
        g.defs.as_flattened(),
        g.uses.as_flattened(),
        x.as_flattened_mut(),
        y.as_flattened_mut(),
        limit,
    )
    .unwrap()
}
fn borrowed(g: &Graph, s: &mut State, limit: u64) -> u64 {
    invoke(&open(g), g, s, limit)
}
fn checked(g: &Graph, s: &mut State, limit: u64) -> u64 {
    let [x, y] = s;
    view::checked(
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
fn matched(g: &Graph, s: &mut State, limit: u64) -> u64 {
    RustView::new(g).unwrap().quick(s, limit)
}
fn prepared_rust(g: &Graph, s: &mut State, limit: u64) -> u64 {
    RustView(g).quick(s, limit)
}

fn fixtures() {
    fn list<T: std::str::FromStr>(s: &str) -> Vec<T> {
        let body = s.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
        if body.is_empty() {
            return vec![];
        }
        body.split(',').map(|v| v.parse().ok().unwrap()).collect()
    }
    let cases = include_str!("all.cases");
    assert_eq!(cases.lines().count(), 749);
    let mut refused = 0;
    for line in cases.lines() {
        let [g, e, d, u, x, y, limit, sep, n, a, b]: [&str; 11] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        assert_eq!(sep, "=>");
        let (g, e, d, u) = (list(g), list(e), list(d), list(u));
        let (limit, n) = (limit.parse().unwrap(), n.parse::<u64>().unwrap());
        let expected = (n, list(a), list(b));
        let mut xx = list(x);
        let mut yy = list(y);
        assert_eq!(
            (
                view::checked(&g, &e, &d, &u, &mut xx, &mut yy, limit).unwrap(),
                xx,
                yy
            ),
            expected
        );
        let (mut xx, mut yy) = (list(x), list(y));
        assert_eq!(
            (
                hinted::checked(&g, &e, &d, &u, &mut xx, &mut yy, limit).unwrap(),
                xx,
                yy
            ),
            expected
        );
        let second = hinted::CheckedView::new(&g, &e).unwrap();
        match view::CheckedView::new(&g, &e).unwrap() {
            None => {
                assert!(second.is_none());
                refused += 1;
                assert_eq!(n, u64::MAX);
                assert_eq!((list(x), list(y)), (expected.1, expected.2));
            }
            Some(v) => {
                let h = second.unwrap();
                let (mut xx, mut yy) = (list(x), list(y));
                assert_eq!(
                    (h.quick(&d, &u, &mut xx, &mut yy, limit).unwrap(), xx, yy),
                    expected
                );
                let cap = v.pass_limit(limit).unwrap();
                assert_eq!(cap, h.pass_limit(limit).unwrap());
                let (mut xx, mut yy) = (list(x), list(y));
                assert_eq!(
                    (h.solve(&d, &u, &mut xx, &mut yy, cap).unwrap(), xx, yy),
                    expected
                );
                for call in [view::CheckedView::quick, view::CheckedView::solve] {
                    let (mut xx, mut yy) = (list(x), list(y));
                    assert_eq!(
                        (call(&v, &d, &u, &mut xx, &mut yy, limit).unwrap(), xx, yy),
                        expected
                    );
                }
            }
        }
    }
    eprintln!(
        "view geometry refusals {refused}, descriptor {} bytes",
        std::mem::size_of::<view::CheckedView>()
    );
    assert_eq!(refused, 33);
}

// Prefix replay uses the exact budgets captured by region_cases. Fixed
// N is a separate sensitivity test on the same graphs, ending in a full solve.
fn series<'a, const MODE: u8>(graphs: &'a [Graph], limits: &'a [Vec<u64>]) -> impl FnMut() + 'a {
    let mut states = graphs.iter().map(Graph::empty).collect::<Vec<_>>();
    move || {
        for ((g, s), visits) in black_box(graphs).iter().zip(&mut states).zip(limits) {
            let k = (MODE == 1).then(|| open(g));
            let h = (MODE == 3).then(|| {
                hinted::CheckedView::new(g.rows.as_flattened(), g.edges.as_flattened())
                    .unwrap()
                    .unwrap()
            });
            let r = (MODE == 2).then(|| RustView::new(g).unwrap());
            for &limit in visits {
                for col in &mut *s {
                    col.fill([0; 4]);
                }
                let count = match MODE {
                    0 => checked(g, s, limit),
                    1 => invoke(k.as_ref().unwrap(), g, s, limit),
                    2 => r.as_ref().unwrap().quick(s, limit),
                    3 => {
                        let [x, y] = s;
                        h.as_ref()
                            .unwrap()
                            .quick(
                                g.defs.as_flattened(),
                                g.uses.as_flattened(),
                                x.as_flattened_mut(),
                                y.as_flattened_mut(),
                                limit,
                            )
                            .unwrap()
                    }
                    _ => unreachable!(),
                };
                black_box((count, &*s));
            }
        }
    }
}

pub fn compare_borrowed() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    if action == "check" {
        fixtures();
    }
    let mut calls = 0;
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
        let mut visits = vec![];
        for (g, f) in graphs.iter().zip(&funcs) {
            let log = trace(f);
            let limits = (0..=log.len() as u64)
                .chain([g.budget()])
                .collect::<Vec<_>>();
            calls += limits.len();
            if action == "check" {
                let k = open(g);
                let r = RustView::new(g).unwrap();
                for &limit in &limits {
                    let (mut a, mut b, mut c) = (g.empty(), g.empty(), g.empty());
                    let want = if limit >= log.len() as u64 {
                        log.len() as u64
                    } else {
                        0
                    };
                    assert_eq!(invoke(&k, g, &mut a, limit), want);
                    assert_eq!(checked(g, &mut b, limit), want);
                    assert_eq!(r.quick(&mut c, limit), want);
                    assert_eq!(a, b);
                    assert_eq!(a, c);
                    if limit == 0 {
                        assert_eq!(a, g.empty())
                    } else {
                        assert_eq!(a, log[(limit as usize).min(log.len()) - 1]);
                    }
                }
                let answer = isolated(f);
                for solver in [
                    borrowed as Solve,
                    fast,
                    checked,
                    matched,
                    prepared_rust,
                    built,
                    base,
                ] {
                    assert_eq!(full(f, solver, false), answer);
                }
                assert_eq!(fused::<true, false>(f), answer);
                assert_eq!(fused::<false, false>(f), answer);
            }
            visits.push(limits);
        }
        if action == "check" {
            continue;
        }
        for (key, left) in [
            ("public", checked as Solve),
            ("base", base),
            ("prepared", built),
            ("matched", matched),
            ("constructed", prepared_rust),
            ("noise", borrowed),
        ] {
            pairs::pair(
                &action,
                name,
                &format!("live_view_{key}"),
                live(&funcs, left, false),
                live(&funcs, borrowed, false),
            );
        }
        pairs::pair(
            &action,
            name,
            "live_view_original",
            original(&funcs, false),
            live(&funcs, borrowed, false),
        );
        pairs::pair(
            &action,
            name,
            "live_view_specialized",
            integrated::<false, false>(&funcs),
            live(&funcs, borrowed, false),
        );
        pairs::pair(
            &action,
            name,
            "live_view_kfacts",
            integrated::<true, false>(&funcs),
            live(&funcs, borrowed, false),
        );
        for (key, left) in [
            ("public", checked as Solve),
            ("view", borrowed),
            ("matched", matched),
            ("base", base),
        ] {
            pairs::pair(
                &action,
                name,
                &format!("live_hint_{key}"),
                live(&funcs, left, false),
                live(&funcs, fast, false),
            );
        }
        pairs::pair(
            &action,
            name,
            "rows_hint_view",
            series::<1>(&graphs, &visits),
            series::<3>(&graphs, &visits),
        );
        pairs::pair(
            &action,
            name,
            "rows_hint_matched",
            series::<2>(&graphs, &visits),
            series::<3>(&graphs, &visits),
        );
        for count in [0, 1, 2, 4, 8] {
            let budgets = if count == 0 {
                visits.clone()
            } else {
                graphs
                    .iter()
                    .map(|g| (1..count).chain([g.budget()]).collect::<Vec<_>>())
                    .collect()
            };
            for (key, left) in [("public", 0), ("matched", 2)] {
                let case = format!("rows_view_{key}_{count}");
                if left == 0 {
                    pairs::pair(
                        &action,
                        name,
                        &case,
                        series::<0>(&graphs, &budgets),
                        series::<1>(&graphs, &budgets),
                    );
                } else {
                    pairs::pair(
                        &action,
                        name,
                        &case,
                        series::<2>(&graphs, &budgets),
                        series::<1>(&graphs, &budgets),
                    );
                }
            }
        }
    }
    assert_eq!(calls, 475);
}
