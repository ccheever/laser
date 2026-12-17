// @ref LLP 0046.044.009#revision — share the writer and caller
// budget with a narrow safe Rust implementation on the same inputs.
unsafe extern "C" {
    fn packed_init();
    fn packed_route() -> i32;
    fn authored_route() -> i32;
    fn packed_observe(active: i32);
}
type Low = [Vec<u64>; 2];

fn low<const RUST: bool>(v: &View<'_>, d: &[u64], u: &[u64], [x, y]: &mut Low, limit: u64) -> u64 {
    low_parts::<RUST>(v, d, u, x, y, limit)
}

fn low_parts<const RUST: bool>(
    v: &View<'_>,
    d: &[u64],
    u: &[u64],
    x: &mut [u64],
    y: &mut [u64],
    limit: u64,
) -> u64 {
    if !RUST {
        // Both compiled methods use exactly this writer and view.
        // Only used after admission and replay, on one thread.
        return unsafe { v.enter_compact(d, u, x, y, limit) }.unwrap();
    }
    let (rows, _) = v.input_0().as_chunks::<4>();
    let (edges, _) = v.input_1().as_chunks::<2>();
    let g = Slices {
        rows,
        edges,
        defs: &[],
        uses: &[],
    };
    if limit == u64::MAX || [d.len(), u.len(), x.len(), y.len()] != [rows.len(); 4] {
        return u64::MAX;
    }
    let cap = price(&g, limit, 2).0;
    let mut changed = 0;
    for ((a, b), used) in x.iter().zip(&*y).zip(u) {
        if a | b != 0 {
            return u64::MAX;
        }
        changed |= used;
    }
    for pass in 1..=cap {
        let mut previous = 0;
        for (i, &[a, b, start, end]) in rows.iter().enumerate().rev() {
            let mut bits = if a as usize == (i + 1) * 4 {
                previous
            } else if a == u32::MAX {
                0
            } else {
                x[a as usize / 4]
            };
            if b != u32::MAX {
                bits |= x[b as usize / 4];
            }
            bits &= !d[i];
            for &[h, reg] in &edges[start as usize / 2..end as usize / 2] {
                let mut extra = x[h as usize / 4];
                if reg < 64 {
                    extra &= !(1u64 << reg);
                }
                bits |= extra;
            }
            previous = bits | u[i];
            changed |= bits ^ y[i];
            y[i] = bits;
            x[i] = previous;
        }
        if changed == 0 {
            return pass;
        }
        changed = 0;
    }
    0
}

fn shrink(col: Vec<Row>) -> Vec<u64> {
    col.into_iter().map(|r| r[0]).collect()
}
fn expand(col: Vec<u64>) -> Vec<Row> {
    col.into_iter().map(|v| [v, 0, 0, 0]).collect()
}

fn dispatch<const RUST: bool, const PLAIN: bool>(f: &FuncAnalysis) -> Output {
    let n = f.insts.len();
    let (mut rows, mut edges) = (Vec::with_capacity(n), Vec::new());
    let (v, d, u, map, narrow) = classify(f, &mut rows, &mut edges).unwrap();
    let limit = n as u64 * 512 + 1;
    let (count, [x, y]) = if narrow && (!PLAIN || v.input_1().is_empty()) {
        let (d, u) = (shrink(d), shrink(u));
        let mut s = [vec![0; n], vec![0; n]];
        let count = low::<RUST>(&v, &d, &u, &mut s, limit);
        (
            count,
            s.map(|a| a.into_iter().map(|v| RegSet([v, 0, 0, 0])).collect()),
        )
    } else {
        let mut s = [vec![[0; 4]; n], vec![[0; 4]; n]];
        let count = if RUST {
            call::<2>(&v, &d, &u, &mut s, limit)
        } else {
            call::<0>(&v, &d, &u, &mut s, limit)
        };
        (count, s.map(convert::<false>))
    };
    assert!((1..=limit).contains(&count));
    (x, y, map)
}

fn mixed<const RUST: bool, const PLAIN: bool>(fs: &[FuncAnalysis]) -> impl FnMut() + '_ {
    move || {
        for f in black_box(fs) {
            black_box(dispatch::<RUST, PLAIN>(f));
        }
    }
}

fn compact<'a, const RUST: bool>(data: &'a [Prepared<'a>]) -> impl FnMut() + 'a {
    let mut buffers = data
        .iter()
        .map(|(_, d, u, _)| {
            (
                shrink(d.clone()),
                shrink(u.clone()),
                [vec![0; d.len()], vec![0; d.len()]],
            )
        })
        .collect::<Vec<_>>();
    move || {
        for ((v, _, _, _), (d, u, s)) in black_box(data).iter().zip(&mut buffers) {
            for col in s.iter_mut() {
                col.fill(0);
            }
            let limit = d.len() as u64 * 512 + 1;
            assert!((1..=limit).contains(&low::<RUST>(v, d, u, s, limit)));
            black_box(&*s);
        }
    }
}

// A hint can only skip a speculation. Inspect actual high uses in
// every row before finishing, including unreachable instructions.
fn lower(d: Row, u: Row) -> Option<(u64, u64)> {
    (u[1..] == [0; 3]).then_some((d[0], u[0]))
}

fn classify<'a>(
    f: &FuncAnalysis,
    rows: &'a mut Vec<[u32; 4]>,
    edges: &'a mut Vec<[u32; 2]>,
) -> Option<(View<'a>, Vec<Row>, Vec<Row>, Map, bool)> {
    let mut high = 0;
    let (v, d, u, map) = write_columns::<false, _>(f, rows, edges, |d, u| {
        high |= u[1] | u[2] | u[3];
        Some((d, u))
    })?;
    Some((v, d, u, map, high == 0))
}

// Borrow the front of each final column for low words. Moving
// backwards cannot destroy a source word still needed for expansion.
fn attempt_low<const RUST: bool>(f: &FuncAnalysis) -> Option<Output> {
    let n = f.insts.len();
    let (mut rows, mut edges) = (Vec::with_capacity(n), Vec::new());
    let (v, d, u, map) = write_columns::<false, _>(f, &mut rows, &mut edges, lower)?;
    let limit = n as u64 * 512 + 1;
    let mut state = [vec![[0; 4]; n], vec![[0; 4]; n]];
    let [x, y] = &mut state;
    let count = low_parts::<RUST>(
        &v,
        &d,
        &u,
        &mut x.as_flattened_mut()[..n],
        &mut y.as_flattened_mut()[..n],
        limit,
    );
    assert!((1..=limit).contains(&count));
    for col in &mut state {
        for i in (0..n).rev() {
            col[i] = [col.as_flattened()[i], 0, 0, 0];
        }
    }
    let [x, y] = state.map(convert::<false>);
    Some((x, y, map))
}

fn choose<const RUST: bool, const SAME: bool>(f: &FuncAnalysis) -> Output {
    if f.meta.num_regs <= 64
        && let Some(result) = attempt_low::<RUST>(f)
    {
        return result;
    }
    if RUST && !SAME {
        integrated_call::<2>(f)
    } else {
        integrated_call::<0>(f)
    }
}

fn direct_columns<const RUST: bool, const SAME: bool>(fs: &[FuncAnalysis]) -> impl FnMut() + '_ {
    move || {
        for f in black_box(fs) {
            black_box(choose::<RUST, SAME>(f));
        }
    }
}

fn specialized_rows(inputs: &[Prepared<'_>]) -> impl FnMut() {
    let mut prepared = inputs
        .iter()
        .map(|(v, d, u, _)| {
            let g = Graph {
                rows: v.input_0().as_chunks::<4>().0.to_vec(),
                edges: v.input_1().as_chunks::<2>().0.to_vec(),
                defs: d.clone(),
                uses: u.clone(),
            };
            let facts = metadata(&g);
            (facts, g.empty(), g)
        })
        .collect::<Vec<_>>();
    move || {
        for (facts, s, g) in black_box(&mut prepared) {
            for c in s.iter_mut() {
                c.fill([0; 4]);
            }
            assert!((1..=g.budget()).contains(&consume::<false, false>(g, s, g.budget(), *facts)));
            black_box(&*s);
        }
    }
}

fn fixtures_low(observed: bool) {
    // The last row is unreachable from entry. One upper use there
    // still makes projection invalid. Upper kills alone are harmless.
    let none = u32::MAX;
    let mut rows = Vec::with_capacity(3);
    let mut edges = Vec::new();
    let mut w = hinted::CheckedWriter::new(&mut rows, 3, &mut edges).unwrap();
    assert!(w.reserve_edges(2));
    w.push_edges([4, 63]).unwrap();
    w.push_edges([4, 64]).unwrap();
    for row in [[4, none, 0, 4], [none, none, 4, 4], [none, none, 4, 4]] {
        w.push_graph(row).unwrap();
    }
    let v = w.finish().unwrap();
    let d = [[0, 0, 0, u64::MAX]; 3];
    let mut u = [[0; 4], [1 << 63, 0, 0, 0], [0, 0, 1, 0]];
    let eligible = |uses: &[Row]| d.iter().zip(uses).all(|(&d, &u)| lower(d, u).is_some());
    assert!(!eligible(&u));
    let mut wide = [vec![[0; 4]; 3], vec![[0; 4]; 3]];
    assert_eq!(call::<0>(&v, &d, &u, &mut wide, 4), 2);
    assert_eq!(wide[0][2][2], 1);
    // @ref LLP 0046.044.010#revision — the view survives both
    // calls. The previous result is not fresh scratch.
    let [x, y] = &mut wide;
    let x = &mut x.as_flattened_mut()[..3];
    let y = &mut y.as_flattened_mut()[..3];
    assert_ne!(x[0], 0);
    let original = (x.to_vec(), y.to_vec());
    for (method, route) in [View::enter_compact, View::rescan_compact]
        .into_iter()
        .zip([3, 1])
    {
        let result = unsafe { method(&v, &[0; 3], &[0; 3], x, y, 4) }.unwrap();
        assert_eq!(result, u64::MAX);
        if observed {
            assert_eq!(unsafe { packed_route() }, route);
        }
        assert_eq!((&*x, &*y), (&original.0[..], &original.1[..]));
        assert_eq!(
            unsafe { method(&v, &[0; 2], &[0; 3], x, y, 4) }.unwrap(),
            u64::MAX
        );
    }
    u[2][2] = 0;
    assert!(eligible(&u));
    for j in [0, 1] {
        let mut dirty = [vec![[0; 4]; 3], vec![[0; 4]; 3]];
        dirty[j][2][3] = 1;
        let original = dirty.clone();
        assert_eq!(call::<0>(&v, &d, &u, &mut dirty, 4), u64::MAX);
        assert_eq!(dirty, original);
    }
    for limit in 0..=3 {
        let mut wide = [vec![[0; 4]; 3], vec![[0; 4]; 3]];
        let count = call::<2>(&v, &d, &u, &mut wide, limit);
        for arm in [0, 1] {
            let mut clean = [vec![[0; 4]; 3], vec![[0; 4]; 3]];
            let actual = if arm == 0 {
                call::<0>(&v, &d, &u, &mut clean, limit)
            } else {
                call::<1>(&v, &d, &u, &mut clean, limit)
            };
            assert_eq!((actual, &clean), (count, &wide));
            if observed {
                assert_eq!(unsafe { authored_route() }, if arm == 0 { 3 } else { 1 });
            }
        }
        let mut x = [0; 3];
        let mut y = [0; 3];
        assert_eq!(
            unsafe { v.rescan_compact(&[0; 3], &[0, 1 << 63, 0], &mut x, &mut y, limit) }.unwrap(),
            count
        );
        assert_eq!([x.to_vec(), y.to_vec()].map(expand), wide);
        for method in [low::<false>, low::<true>] {
            let mut s = [vec![0; 3], vec![0; 3]];
            assert_eq!(method(&v, &[0; 3], &[0, 1 << 63, 0], &mut s, limit), count);
            assert_eq!(s.map(expand), wide);
        }
    }
}

fn audit_packed(f: &FuncAnalysis, counters: &mut [usize; 9]) {
    let (mut rows, mut edges) = (Vec::with_capacity(f.insts.len()), Vec::new());
    let (v, d, u, _, narrow) = classify(f, &mut rows, &mut edges).unwrap();
    assert_eq!(narrow, u.iter().all(|row| row[1..] == [0; 3]));
    let g = Graph {
        rows: v.input_0().as_chunks::<4>().0.to_vec(),
        edges: v.input_1().as_chunks::<2>().0.to_vec(),
        defs: d,
        uses: u,
    };
    let passes = trace(f).len();
    counters[0] += g.rows.len();
    counters[1] += g.rows.len() * passes;
    assert_eq!(verify_write(f), passes + 2);
    assert_eq!(verify(f, &g), passes + 2);
    let result = isolated(f);
    assert_eq!(dispatch::<false, false>(f), result);
    assert_eq!(dispatch::<false, true>(f), result);
    assert_eq!(dispatch::<true, false>(f), result);
    let output = choose::<false, false>(f);
    assert_eq!(output, result);
    assert_eq!(
        (output.0.capacity(), output.1.capacity()),
        (g.rows.len(), g.rows.len())
    );
    assert_eq!(choose::<true, false>(f), result);
    assert_eq!(choose::<true, true>(f), result);
    let forced = attempt_low::<false>(f);
    assert_eq!(forced.is_some(), narrow);
    if let Some(out) = forced {
        assert_eq!(out, result);
        if f.meta.num_regs <= 64 {
            counters[7] += 1;
            counters[8] += g.rows.len() * passes;
        }
    }
    if !narrow {
        return;
    }
    counters[2] += 1;
    counters[3] += g.rows.len();
    counters[4] += g.rows.len() * passes;
    counters[5] += usize::from(!g.edges.is_empty());
    counters[6] += passes + 2;
    let d = shrink(g.defs.clone());
    let u = shrink(g.uses.clone());
    for limit in (0..=passes as u64).chain([g.budget()]) {
        let mut expected = g.empty();
        let answer = matched(&g, &mut expected, limit);
        for method in [low::<false>, low::<true>] {
            let mut s = [vec![0; d.len()], vec![0; d.len()]];
            assert_eq!(method(&v, &d, &u, &mut s, limit), answer);
            assert_eq!(s.map(expand), expected);
        }
    }
}

// A synthetic stale hint. The only high use is in the final,
// unreachable row. Verify reconstruction after a partial write.
fn late_high(mut f: FuncAnalysis) {
    use super::super::super::{DecodedOp, Inst};
    f.meta.num_regs = 1;
    f.handlers.clear();
    f.insts = vec![
        Inst {
            pc: 0,
            len: 1,
            op: DecodedOp::RetUndef,
        },
        Inst {
            pc: 1,
            len: 2,
            op: DecodedOp::Ret(255),
        },
    ];
    let expected = isolated(&f);
    assert!(expected.0[1].contains(255));
    assert!(attempt_low::<false>(&f).is_none());
    assert_eq!(choose::<false, false>(&f), expected);
    assert_eq!(choose::<true, false>(&f), expected);
    assert_eq!(choose::<true, true>(&f), expected);
}

pub fn compare_packed() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    unsafe {
        authored_init();
        packed_init();
        authored_observe(0);
        packed_observe(0);
    }
    if action == "check" {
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
        if action == "check" {
            for active in [1, 0] {
                unsafe {
                    authored_observe(active);
                    packed_observe(active);
                }
                fixtures_low(active != 0);
                late_high(super::super::super::analyze_function(&m, 0).unwrap());
                let mut counters = [0; 9];
                for f in &fs {
                    audit_packed(f, &mut counters);
                }
                eprintln!(
                    "packed {name} observed={active} rows,visits,low,rows,visits,handlers,prefixes,direct,visits={counters:?}"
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
            .filter_map(|((g, e), f)| {
                let (v, d, u, map, ok) = classify(f, g, e).unwrap();
                ok.then_some((v, d, u, map))
            })
            .collect::<Vec<_>>();
        macro_rules! pair {
            ($label:literal,$l:expr,$r:expr) => {
                pairs::pair(&action, name, $label, $l, $r)
            };
        }
        pair!(
            "rows_specialized",
            specialized_rows(&data),
            compact::<false>(&data)
        );
        pair!(
            "direct_wide",
            run::<0>(&fs),
            direct_columns::<false, false>(&fs)
        );
        pair!(
            "direct_rust",
            direct_columns::<true, false>(&fs),
            direct_columns::<false, false>(&fs)
        );
        pair!(
            "direct_shared",
            direct_columns::<true, true>(&fs),
            direct_columns::<false, false>(&fs)
        );
        pair!(
            "direct_specialized",
            integrated::<false, false>(&fs),
            direct_columns::<false, false>(&fs)
        );
        pair!(
            "direct_original",
            original(&fs, false),
            direct_columns::<false, false>(&fs)
        );
        pair!(
            "direct_noise",
            direct_columns::<false, false>(&fs),
            direct_columns::<false, false>(&fs)
        );
        pair!("rows_wide", finished::<0>(&data), compact::<false>(&data));
        pair!("rows_rust", compact::<true>(&data), compact::<false>(&data));
        pair!(
            "rows_noise",
            compact::<false>(&data),
            compact::<false>(&data)
        );
        pair!("live_wide", run::<0>(&fs), mixed::<false, false>(&fs));
        pair!(
            "live_rust",
            mixed::<true, false>(&fs),
            mixed::<false, false>(&fs)
        );
        pair!("live_plain", run::<0>(&fs), mixed::<false, true>(&fs));
        pair!(
            "live_handlers",
            mixed::<false, true>(&fs),
            mixed::<false, false>(&fs)
        );
        pair!(
            "live_specialized",
            integrated::<false, false>(&fs),
            mixed::<false, false>(&fs)
        );
        pair!(
            "live_original",
            original(&fs, false),
            mixed::<false, false>(&fs)
        );
        pair!(
            "live_noise",
            mixed::<false, false>(&fs),
            mixed::<false, false>(&fs)
        );
    }
}
