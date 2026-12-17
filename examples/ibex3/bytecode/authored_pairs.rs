// @ref LLP 0046.044.008#revision — the private typed writer is shared
// by the Arm64 entry, the rescan control and the safe Rust consumer.
mod authored {
    use super::*;
    mod hinted {
        use super::super::hinted::ffi;
        include!("authored.rs");
    }
    mod raw {
        include!("authored_raw.rs");
    }
    struct Slices<'a> {
        rows: &'a [[u32; 4]],
        edges: &'a [[u32; 2]],
        defs: &'a [Row],
        uses: &'a [Row],
    }
    include!("producer.rs");
    #[cfg(feature = "adjacent")]
    include!("adjacent_pairs.rs");

    fn previous(g: &Graph, s: &mut State, limit: u64) -> u64 {
        let [x, y] = s;
        unsafe {
            raw::checked(
                g.rows.as_flattened(),
                g.edges.as_flattened(),
                g.defs.as_flattened(),
                g.uses.as_flattened(),
                x.as_flattened_mut(),
                y.as_flattened_mut(),
                limit,
            )
        }
        .unwrap()
    }
    fn build(fs: &[FuncAnalysis]) -> impl FnMut() + '_ {
        move || {
            for f in black_box(fs) {
                let mut g = Vec::with_capacity(f.insts.len());
                let mut e = Vec::new();
                let (v, d, u, map) = write_graph::<false>(f, &mut g, &mut e).unwrap();
                black_box((&v, &d, &u, &map));
            }
        }
    }
    unsafe extern "C" {
        fn authored_init();
        fn authored_observe(active: i32);
    }
    type View<'a> = hinted::CheckedView<'a>;
    fn call<const ARM: u8>(v: &View<'_>, d: &[Row], u: &[Row], s: &mut State, limit: u64) -> u64 {
        #[cfg(feature = "adjacent")]
        if matches!(ARM, 2 | 4 | 5) {
            if let Some(code) = rust_refusal(
                v,
                d.as_flattened(),
                u.as_flattened(),
                s[0].as_flattened(),
                s[1].as_flattened(),
            ) {
                return code;
            }
        }
        #[cfg(feature = "adjacent")]
        if ARM >= 3 {
            return alternate::<ARM>(v, d, u, s, limit);
        }
        if ARM == 2 {
            let (rows, tail) = v.input_0().as_chunks::<4>();
            let (edges, extra) = v.input_1().as_chunks::<2>();
            assert!(tail.is_empty() && extra.is_empty());
            return same_rust(
                &Slices {
                    rows,
                    edges,
                    defs: d,
                    uses: u,
                },
                s,
                limit,
            );
        }
        let [x, y] = s;
        #[cfg(any(feature = "packed", feature = "adjacent"))]
        let method = if ARM == 1 {
            View::rescan_quick
        } else {
            View::enter_quick
        };
        #[cfg(not(any(feature = "packed", feature = "adjacent")))]
        let method = if ARM == 1 { View::rescan } else { View::enter };
        // Private single-threaded trial after Pilot, Lean admission and
        // linked word checks. Both paths use the same typed slice ABI.
        unsafe {
            method(
                v,
                d.as_flattened(),
                u.as_flattened(),
                x.as_flattened_mut(),
                y.as_flattened_mut(),
                limit,
            )
        }
        .unwrap()
    }

    fn integrated_call<const ARM: u8>(f: &FuncAnalysis) -> Output {
        let n = f.insts.len();
        let (mut rows, mut edges) = (Vec::with_capacity(n), Vec::new());
        let (v, d, u, map) = write_graph::<false>(f, &mut rows, &mut edges).unwrap();
        let mut s = [vec![[0; 4]; n], vec![[0; 4]; n]];
        let limit = 512 * n as u64 + 1;
        let count = call::<ARM>(&v, &d, &u, &mut s, limit);
        assert!((1..=limit).contains(&count));
        let [x, y] = s.map(convert::<false>);
        (x, y, map)
    }

    fn run<const ARM: u8>(fs: &[FuncAnalysis]) -> impl FnMut() + '_ {
        move || {
            for f in black_box(fs) {
                black_box(integrated_call::<ARM>(f));
            }
        }
    }

    fn replay(reverse: bool) {
        fn list<T: std::str::FromStr>(x: &str) -> Vec<T> {
            x[1..x.len() - 1]
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().ok().unwrap())
                .collect()
        }
        let mut accepted = 0;
        for (i, line) in include_str!("all.cases").lines().enumerate() {
            let [g, e, d, u, x, y, limit, sep, result, rx, ry]: [&str; 11] = line
                .split_whitespace()
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            assert_eq!(sep, "=>");
            let (g, e, d, u) = (
                list::<u32>(g),
                list::<u32>(e),
                list::<u64>(d),
                list::<u64>(u),
            );
            let (original_d, original_u) = (d.clone(), u.clone());
            let mut rows = Vec::new();
            let mut edges = Vec::new();
            let mut build = || {
                if g.len() % 4 != 0 || e.len() % 2 != 0 {
                    return None;
                }
                let mut w = hinted::CheckedWriter::new(&mut rows, g.len() / 4, &mut edges)?;
                for chunk in g.chunks_exact(4) {
                    assert!(w.reserve_graph(1));
                    w.push_graph(chunk.try_into().unwrap()).ok()?;
                }
                for chunk in e.chunks_exact(2) {
                    assert!(w.reserve_edges(1));
                    w.push_edges(chunk.try_into().unwrap()).ok()?;
                }
                let v = w.finish()?;
                #[cfg(feature = "adjacent")]
                let mut methods = [
                    View::enter_quick,
                    View::rescan_quick,
                    View::enter_compact,
                    View::rescan_compact,
                ];
                #[cfg(feature = "packed")]
                let mut methods = [View::enter_quick, View::rescan_quick];
                #[cfg(not(any(feature = "packed", feature = "adjacent")))]
                let mut methods = [View::enter, View::rescan];
                if reverse {
                    methods.reverse();
                }
                for method in methods {
                    let (mut a, mut b) = (list(x), list(y));
                    let count =
                        unsafe { method(&v, &d, &u, &mut a, &mut b, limit.parse().unwrap()) }
                            .unwrap();
                    assert_eq!((v.input_0(), v.input_1()), (&g[..], &e[..]));
                    assert_eq!((&d, &u), (&original_d, &original_u));
                    assert_eq!(
                        (count, a, b),
                        (result.parse().unwrap(), list(rx), list(ry)),
                        "case {i}"
                    );
                }
                #[cfg(feature = "adjacent")]
                replay_rust(
                    &v,
                    &d,
                    &u,
                    [list(x), list(y)],
                    limit.parse().unwrap(),
                    result.parse().unwrap(),
                    [list(rx), list(ry)],
                );
                Some(())
            };
            let ok = build().is_some();
            assert_eq!(ok, view::CheckedView::new(&g, &e).unwrap().is_some());
            if ok {
                assert_eq!(
                    (rows.as_flattened(), edges.as_flattened()),
                    (&g[..], &e[..])
                );
                accepted += 1;
            } else {
                assert!(i >= 703);
            }
        }
        assert_eq!(accepted, 716);
        eprintln!("writer accepted {accepted} of 749");
    }

    fn verify(f: &FuncAnalysis, g: &Graph) -> usize {
        let (mut rows, mut edges) = (Vec::with_capacity(g.rows.len()), Vec::new());
        let (v, d, u, map) = write_graph::<false>(f, &mut rows, &mut edges).unwrap();
        let log = trace(f);
        let answer = isolated(f);
        assert_eq!((&d, &u, &map), (&g.defs, &g.uses, &answer.2));
        for limit in (0..=log.len() as u64).chain([g.budget()]) {
            let mut expected = g.empty();
            #[cfg(not(feature = "adjacent"))]
            let n = matched(g, &mut expected, limit);
            #[cfg(feature = "adjacent")]
            let n = flow::solve::<false, true>(g, &mut expected, limit);
            #[cfg(feature = "adjacent")]
            for method in [call::<3>, call::<4>, call::<5>, call::<6>] {
                let mut s = g.empty();
                assert_eq!(method(&v, &d, &u, &mut s, limit), n);
                assert_eq!(s, expected);
            }
            for method in [call::<0>, call::<1>, call::<2>] {
                let mut s = g.empty();
                assert_eq!(method(&v, &d, &u, &mut s, limit), n);
                assert_eq!(s, expected);
            }
        }
        assert_eq!((&rows, &edges), (&g.rows, &g.edges));
        for result in [
            full(f, previous, false),
            integrated_call::<0>(f),
            integrated_call::<1>(f),
            integrated_call::<2>(f),
        ] {
            assert_eq!(result, answer);
        }
        #[cfg(feature = "adjacent")]
        for result in [
            integrated_call::<3>(f),
            integrated_call::<4>(f),
            integrated_call::<5>(f),
            integrated_call::<6>(f),
            fused::<false, false>(f),
        ] {
            assert_eq!(result, answer);
        }
        log.len() + 2
    }

    type Prepared<'a> = (View<'a>, Vec<Row>, Vec<Row>, Map);
    fn finished<'a, const ARM: u8>(inputs: &'a [Prepared<'a>]) -> impl FnMut() + 'a {
        let mut scratch = inputs
            .iter()
            .map(|(_, d, _, _)| [vec![[0; 4]; d.len()], vec![[0; 4]; d.len()]])
            .collect::<Vec<_>>();
        move || {
            for ((v, d, u, _), s) in black_box(inputs).iter().zip(&mut scratch) {
                for col in s.iter_mut() {
                    col.fill([0; 4]);
                }
                let limit = d.len() as u64 * 512 + 1;
                let count = call::<ARM>(v, d, u, s, limit);
                assert!((1..=limit).contains(&count));
                black_box(&*s);
            }
        }
    }

    #[cfg(feature = "packed")]
    include!("packed_pairs.rs");

    pub fn compare_authored() {
        let mut args = std::env::args().skip(1);
        let action = args.next().unwrap();
        unsafe {
            #[cfg(feature = "adjacent")]
            {
                incumbent_init();
                incumbent_observe(0);
            }
            authored_init();
            authored_observe(0);
        }
        if action == "check" {
            #[cfg(feature = "adjacent")]
            malformed_columns();
            fixtures();
            small();
            replay(false);
            replay(true);
        }
        for (app, arg) in args.enumerate() {
            let name = ["mini", "dashboard"][app];
            let bytes = std::fs::read(arg).unwrap();
            let m = ibex_bc::verify_module_header(&bytes).unwrap();
            let fs = (0..m.header.num_functions)
                .map(|i| super::super::super::analyze_function(&m, i).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(fs.len(), [66, 47][app]);
            let graphs = fs
                .iter()
                .map(|f| {
                    let mut rows = Vec::with_capacity(f.insts.len());
                    let mut edges = Vec::new();
                    let (_, defs, uses, _) =
                        write_graph::<false>(f, &mut rows, &mut edges).unwrap();
                    Graph {
                        rows,
                        edges,
                        defs,
                        uses,
                    }
                })
                .collect::<Vec<_>>();
            if action == "check" {
                for active in [1, 0] {
                    unsafe {
                        #[cfg(feature = "adjacent")]
                        incumbent_observe(active);
                        authored_observe(active);
                    }
                    let mut n = 0;
                    let mut storage = [0usize; 2];
                    #[cfg(feature = "adjacent")]
                    let mut peaks = [0u64; 2];
                    for (f, g) in fs.iter().zip(&graphs) {
                        assert_eq!(verify_write(f), verify(f, g));
                        #[cfg(feature = "adjacent")]
                        if active != 0 {
                            let (mut rows, mut edges) =
                                (Vec::with_capacity(g.rows.len()), Vec::new());
                            let (v, d, u, _) =
                                write_graph::<false>(f, &mut rows, &mut edges).unwrap();
                            let charges = check_charges(&v, &d, &u, g.budget());
                            for (peak, c) in peaks.iter_mut().zip(charges) {
                                *peak = (*peak).max(c);
                            }
                        }
                        n += trace(f).len() + 2;
                        storage[0] += g.rows.len() * 16 + g.edges.len() * 8;
                        storage[1] += g.rows.capacity() * 16 + g.edges.capacity() * 8;
                    }
                    #[cfg(feature = "adjacent")]
                    if active != 0 {
                        eprintln!(
                            "adjacent {name} peak charges={peaks:?} column capacity={}",
                            graphs
                                .iter()
                                .map(
                                    |g| (g.uses.capacity() + g.defs.capacity() + 2 * g.rows.len())
                                        * 32
                                )
                                .sum::<usize>()
                        );
                    }
                    eprintln!(
                        "authored {name} observed={active} prefixes={n} graph bytes/capacity={storage:?}"
                    );
                }
                continue;
            }
            let mut owners = fs
                .iter()
                .map(|f| (Vec::with_capacity(f.insts.len()), Vec::new()))
                .collect::<Vec<_>>();
            let data = owners
                .iter_mut()
                .zip(&fs)
                .map(|((g, e), f)| write_graph::<false>(f, g, e).unwrap())
                .collect::<Vec<_>>();
            #[cfg(not(feature = "adjacent"))]
            macro_rules! pair {
                ($label:literal,$l:expr,$r:expr) => {
                    pairs::pair(&action, name, $label, $l, $r)
                };
            }
            #[cfg(feature = "adjacent")]
            {
                paired_entries(&action, name, &data, &fs);
                continue;
            }
            #[cfg(not(feature = "adjacent"))]
            {
                pair!("rows_scan", finished::<1>(&data), finished::<0>(&data));
                pair!("rows_rust", finished::<2>(&data), finished::<0>(&data));
                pair!("rows_noise", finished::<0>(&data), finished::<0>(&data));
                pair!("live_scan", run::<1>(&fs), run::<0>(&fs));
                pair!("live_rust", run::<2>(&fs), run::<0>(&fs));
                pair!("live_noise", run::<0>(&fs), run::<0>(&fs));
                pair!("live_portable", written::<false>(&fs), run::<0>(&fs));
                pair!(
                    "live_specialized",
                    integrated::<false, false>(&fs),
                    run::<0>(&fs)
                );
                pair!("live_original", original(&fs, false), run::<0>(&fs));
                pair!("live_previous", live(&fs, previous, false), run::<0>(&fs));
                pair!("build_audit", prepared_only::<0>(&fs), build(&fs));
                pair!("build_writer", prepared_only::<2>(&fs), build(&fs));
            }
        }
    }
}
pub use authored::compare_authored;
#[cfg(feature = "packed")]
pub use authored::compare_packed;
