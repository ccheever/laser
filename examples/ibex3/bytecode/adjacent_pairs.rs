// @ref LLP 0048.002#fourth-trial — only the frozen comparison changes
// the second method from a one-word to a four-word solver.
include!("adjacent_rust.rs");
unsafe extern "C" {
    fn incumbent_init();
    fn incumbent_observe(active: i32);
    fn incumbent_route() -> i32;
    fn authored_route() -> i32;
    fn incumbent_last(charge: i32) -> u64;
    fn authored_last(charge: i32) -> u64;
}

// Exact port of affordable + pass_limit on the writer loan. The
// 10M expression selects a cap. Only the K adapter prices actual work.
fn pass_cap(g: &Slices<'_>, limit: u64) -> u64 {
    if limit <= 2 || limit == u64::MAX {
        return limit;
    }
    let r = g.rows.len() as u64;
    let e = g.edges.len() as u64;
    let p = limit.min(r + 2);
    if r <= 1024 && e <= 1024 && 42 + 41 * r + 9 * e + p * r * (61 + 30 * e) <= 10_000_000 {
        return p;
    }
    let mut cap = 2;
    for (i, &[a, b, start, end]) in g.rows.iter().enumerate() {
        let at = i as u32 * 4;
        if a <= at
            || b <= at
            || g.edges[start as usize / 2..end as usize / 2]
                .iter()
                .any(|h| h[0] <= at)
        {
            cap += 1;
            if cap == limit {
                break;
            }
        }
    }
    cap
}

fn rust_refusal(v: &View<'_>, d: &[u64], u: &[u64], x: &[u64], y: &[u64]) -> Option<u64> {
    ([d.len(), u.len(), x.len(), y.len()] != [v.input_0().len(); 4]).then_some(u64::MAX)
}

fn alternate<const ARM: u8>(v: &View<'_>, d: &[Row], u: &[Row], s: &mut State, limit: u64) -> u64 {
    if ARM == 3 || ARM == 6 {
        let [x, y] = s;
        // The same private, admitted writer family as enter_quick.
        let method = if ARM == 3 {
            View::enter_compact
        } else {
            View::rescan_compact
        };
        return unsafe {
            method(
                v,
                d.as_flattened(),
                u.as_flattened(),
                x.as_flattened_mut(),
                y.as_flattened_mut(),
                limit,
            )
        }
        .unwrap();
    }
    let (rows, tail) = v.input_0().as_chunks::<4>();
    let (edges, extra) = v.input_1().as_chunks::<2>();
    assert!(tail.is_empty() && extra.is_empty());
    let g = Slices {
        rows,
        edges,
        defs: d,
        uses: u,
    };
    // Include the cap inside the matched measurement. The natural
    // control can run without a resource admission rule.
    let cap = if ARM == 4 && limit != u64::MAX {
        pass_cap(&g, limit)
    } else {
        limit
    };
    expert(&g, s, cap)
}

fn replay_rust(
    v: &View<'_>,
    d: &[u64],
    u: &[u64],
    scratch: [Vec<u64>; 2],
    limit: u64,
    expected: u64,
    outputs: [Vec<u64>; 2],
) {
    if let Some(code) = rust_refusal(v, d, u, &scratch[0], &scratch[1]) {
        // This is the typed Rust adapter's refusal, before constructing rows.
        assert_eq!(expected, code);
        assert_eq!(scratch, outputs);
        return;
    }
    let graph = Graph {
        rows: v.input_0().as_chunks::<4>().0.to_vec(),
        edges: v.input_1().as_chunks::<2>().0.to_vec(),
        defs: d.as_chunks::<4>().0.to_vec(),
        uses: u.as_chunks::<4>().0.to_vec(),
    };
    for method in [
        None,
        Some(call::<2> as fn(&View<'_>, &[Row], &[Row], &mut State, u64) -> u64),
        Some(call::<4>),
        Some(call::<5>),
    ] {
        let mut s = scratch.each_ref().map(|c| c.as_chunks::<4>().0.to_vec());
        let answer = match method {
            None => flow::solve::<false, true>(&graph, &mut s, limit),
            Some(run) => run(v, &graph.defs, &graph.uses, &mut s, limit),
        };
        assert_eq!(answer, expected);
        for (actual, want) in s.iter().zip(&outputs) {
            assert_eq!(actual.as_flattened(), want);
        }
    }
}

fn check_charges(v: &View<'_>, d: &[Row], u: &[Row], limit: u64) -> [u64; 2] {
    let g = Slices {
        rows: v.input_0().as_chunks::<4>().0,
        edges: v.input_1().as_chunks::<2>().0,
        defs: d,
        uses: u,
    };
    let cap = pass_cap(&g, limit);
    // Read each observed path immediately after the call. The two
    // independent checks reject an interchanged method or a stale cap.
    let mut s = [vec![[0; 4]; d.len()], vec![[0; 4]; d.len()]];
    let mut t = s.clone();
    let count = call::<0>(v, d, u, &mut s, limit);
    let a = unsafe {
        assert_eq!(authored_route(), 3);
        assert_eq!(authored_last(0), cap);
        authored_last(1)
    };
    assert_eq!(count, call::<3>(v, d, u, &mut t, limit));
    let b = unsafe {
        assert_eq!(incumbent_route(), 3);
        assert_eq!(incumbent_last(0), cap);
        incumbent_last(1)
    };
    assert_eq!(s, t);
    for (run, route, last, charge) in [
        (
            call::<1> as fn(&View<'_>, &[Row], &[Row], &mut State, u64) -> u64,
            authored_route as unsafe extern "C" fn() -> i32,
            authored_last as unsafe extern "C" fn(i32) -> u64,
            a,
        ),
        (call::<6>, incumbent_route, incumbent_last, b),
    ] {
        let mut replay = [vec![[0; 4]; d.len()], vec![[0; 4]; d.len()]];
        assert_eq!(count, run(v, d, u, &mut replay, limit));
        assert_eq!(s, replay);
        unsafe {
            assert_eq!(route(), 1);
            assert_eq!(last(0), cap);
            assert_eq!(last(1), charge);
        }
    }
    assert!([a, b].iter().all(|x| (1..=10_000_000).contains(x)));
    [a, b]
}

fn paired_entries(action: &str, name: &str, data: &[Prepared<'_>], fs: &[FuncAnalysis]) {
    macro_rules! pair {
        ($label:literal,$l:expr,$r:expr) => {
            pairs::pair(action, name, $label, $l, $r)
        };
    }
    pair!("rows_old", finished::<3>(data), finished::<0>(data));
    pair!("rows_rust", finished::<2>(data), finished::<0>(data));
    pair!("rows_tuned", finished::<4>(data), finished::<0>(data));
    pair!("rows_uncapped", finished::<5>(data), finished::<0>(data));
    pair!("rows_noise", finished::<0>(data), finished::<0>(data));
    pair!("live_old", run::<3>(fs), run::<0>(fs));
    pair!("live_rust", run::<2>(fs), run::<0>(fs));
    pair!("live_tuned", run::<4>(fs), run::<0>(fs));
    pair!("live_uncapped", run::<5>(fs), run::<0>(fs));
    pair!(
        "live_specialized",
        integrated::<false, false>(fs),
        run::<0>(fs)
    );
    pair!("live_original", original(fs, false), run::<0>(fs));
    pair!("live_noise", run::<0>(fs), run::<0>(fs));
}

// The adapter can reject a short column before the Rust body sees it.
// Exercise the body directly as well, with short and oversized columns.
fn malformed_columns() {
    let rows = [[u32::MAX, u32::MAX, 0, 0]];
    let (mut store, mut edges) = (Vec::with_capacity(1), Vec::new());
    let mut w = hinted::CheckedWriter::new(&mut store, 1, &mut edges).unwrap();
    w.push_graph(rows[0]).unwrap();
    let view = w.finish().unwrap();
    let full = [[0; 4]; 2];
    for limit in [0, 1, u64::MAX] {
        for method in [
            call::<0>, call::<1>, call::<2>, call::<3>, call::<4>, call::<5>, call::<6>,
        ] {
            let mut dirty = [vec![[0; 4]], vec![[0, 0, 0, 1]]];
            let before = dirty.clone();
            assert_eq!(
                method(&view, &full[..1], &full[..1], &mut dirty, limit),
                u64::MAX
            );
            assert_eq!(dirty, before);
        }
        for bad in 0..4 {
            for words in [0, 1, 3, 5, 8] {
                let input = |k| &full.as_flattened()[..if k == bad { words } else { 4 }];
                assert_eq!(
                    rust_refusal(&view, input(0), input(1), input(2), input(3)),
                    Some(u64::MAX)
                );
                for method in [
                    View::enter_quick,
                    View::rescan_quick,
                    View::enter_compact,
                    View::rescan_compact,
                ] {
                    let mut x = input(2).to_vec();
                    let mut y = input(3).to_vec();
                    let n = unsafe { method(&view, input(0), input(1), &mut x, &mut y, limit) }
                        .unwrap();
                    assert_eq!(n, u64::MAX);
                    assert_eq!((&x[..], &y[..]), (input(2), input(3)));
                }
            }
            for size in [0, 2] {
                let column = |k| &full[..if k == bad { size } else { 1 }];
                let g = Slices {
                    rows: &rows,
                    edges: &[],
                    defs: column(0),
                    uses: column(1),
                };
                let mut s = [column(2).to_vec(), column(3).to_vec()];
                let original = s.clone();
                for method in [call::<2>, call::<4>, call::<5>] {
                    assert_eq!(method(&view, g.defs, g.uses, &mut s, limit), u64::MAX);
                    assert_eq!(s, original);
                }
                assert_eq!(expert(&g, &mut s, limit), u64::MAX);
                assert_eq!(s, original);
            }
        }
    }
}
