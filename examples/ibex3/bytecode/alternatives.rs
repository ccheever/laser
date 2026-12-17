//! @ref LLP 0047#common-trial — private controls in a disposable copy of
//! the analyzer. No generated specialization is an installed entry point.
#![allow(dead_code, unused_imports, unexpected_cfgs)]
use super::{FuncAnalysis, RegSet, flow};
use flow::{Graph, Row, State};
use std::hint::black_box;
include!("walk_snapshots.rs");
include!("variants.rs");
mod pairs;

type Solve = fn(&Graph, &mut State, u64) -> u64;
type Output = (
    Vec<RegSet>,
    Vec<RegSet>,
    std::collections::BTreeMap<usize, usize>,
);

// @ref LLP 0047.005#revision — count adjacent rows or one general row.
// Advance by the same positive distance as the consumer, never past 0.
fn span(g: &Graph, end: usize) -> usize {
    let mut start = end;
    while start > 0 {
        let [a, b, lo, hi] = g.rows[start - 1];
        if a as usize != 4 * start || b != u32::MAX || lo != hi {
            break;
        }
        start -= 1;
    }
    end - start
}
fn plan(g: &Graph) -> Vec<usize> {
    let mut end = g.rows.len();
    let mut out = Vec::new();
    while end > 0 {
        let len = span(g, end);
        out.push(len);
        end -= len.max(1);
    }
    out
}

fn lane(g: &Graph, s: &mut State, limit: u64, mut diff: u64, forward: bool) -> u64 {
    let [x, y] = s;
    let n = g.rows.len();
    assert_eq!(x.len(), n);
    assert_eq!(y.len(), n);
    assert_eq!(g.uses.len(), n);
    assert_eq!(g.defs.len(), n);
    for pass in 1..=limit {
        let mut prev = 0;
        for i in (0..n).rev() {
            let [a, b, lo, hi] = g.rows[i];
            let mut bits = if a as usize == 4 * (i + 1) {
                prev
            } else if a == u32::MAX {
                0
            } else {
                x[(a / 4) as usize][0]
            };
            if b != u32::MAX {
                bits |= x[(b / 4) as usize][0]
            }
            bits &= !g.defs[i][0];
            if lo != hi {
                for &[t, r] in &g.edges[(lo / 2) as usize..(hi / 2) as usize] {
                    let mut v = x[(t / 4) as usize][0];
                    if r < 64 {
                        v &= !(1u64 << r)
                    }
                    bits |= v;
                }
            }
            prev = bits | g.uses[i][0];
            diff |= bits ^ y[i][0];
            y[i][0] = bits;
            x[i][0] = prev;
        }
        if diff == 0 {
            return pass;
        }
        if forward {
            return if pass < limit { pass + 1 } else { 0 };
        }
        diff = 0;
    }
    0
}

// Checked Rust gets the same transformations. Treat every handler as
// potentially backward for the static shortcut. No unchecked indexing.
fn trial<
    const SKIP: bool,
    const THIN: bool,
    const FIRST: bool,
    const CHECK: bool,
    const PLAN: u8,
>(
    g: &Graph,
    s: &mut State,
    limit: u64,
) -> u64 {
    let [x, y] = s;
    let n = g.rows.len();
    if limit == u64::MAX || x.len() != n || y.len() != n {
        return u64::MAX;
    }
    const {
        assert!(!(THIN && FIRST));
    }
    let mut forward = SKIP && g.edges.is_empty();
    if CHECK {
        let ok = |v: u32| v & 3 == 0 && (v as usize) < n * 4;
        let mut end = 0;
        for (i, &[a, b, lo, hi]) in g.rows.iter().enumerate() {
            if (a != u32::MAX && !ok(a))
                || (b != u32::MAX && !ok(b))
                || lo != end
                || hi < end
                || hi & 1 != 0
            {
                return u64::MAX;
            }
            end = hi;
            forward &= a as usize > 4 * i && b as usize > 4 * i;
        }
        if end as usize != 2 * g.edges.len()
            || !g.edges.iter().all(|&[h, _]| ok(h))
            || g.uses.len() != n
            || g.defs.len() != n
        {
            return u64::MAX;
        }
    } else {
        assert!(!SKIP);
    }
    let mut start = [0; 4];
    if CHECK || !FIRST {
        for i in 0..n {
            if CHECK && (x[i] != [0; 4] || y[i] != [0; 4]) {
                return u64::MAX;
            }
            if !FIRST {
                for j in 0..4 {
                    start[j] |= g.uses[i][j]
                }
            }
        }
    }
    if THIN && start[1..] == [0; 3] {
        return lane(g, s, limit, start[0], forward);
    }
    if !FIRST && PLAN == 0 {
        return wide(g, s, limit, start, forward);
    }
    passes::<FIRST, PLAN>(g, s, limit, start, forward)
}

fn passes<const FIRST: bool, const PLAN: u8>(
    g: &Graph,
    s: &mut State,
    limit: u64,
    mut diff: Row,
    forward: bool,
) -> u64 {
    let [x, y] = s;
    let n = g.rows.len();
    assert_eq!(x.len(), n);
    assert_eq!(y.len(), n);
    assert_eq!(g.uses.len(), n);
    assert_eq!(g.defs.len(), n);
    const W: usize = 4;
    let runs = if PLAN == 2 { plan(g) } else { vec![] };
    for pass in 1..=limit {
        let mut prev = [0; W];
        let mut end = g.rows.len();
        let mut iter = runs.iter();
        while end > 0 {
            let len = match PLAN {
                1 => span(g, end),
                2 => *iter.next().unwrap(),
                _ => 0,
            };
            let base = end - len.max(1);
            for i in (base..end).rev() {
                let mut bits = prev;
                let mut lo = 0;
                let mut hi = 0;
                if len == 0 {
                    let [a, b, l, h] = g.rows[i];
                    (lo, hi) = (l, h);
                    if a as usize != 4 * (i + 1) {
                        bits = if a == u32::MAX {
                            [0; W]
                        } else {
                            x[(a / 4) as usize]
                        };
                    }
                    if b != u32::MAX {
                        for j in 0..W {
                            bits[j] |= x[(b / 4) as usize][j]
                        }
                    }
                }
                for j in 0..W {
                    bits[j] &= !g.defs[i][j]
                }
                if lo != hi {
                    for &[t, r] in &g.edges[(lo / 2) as usize..(hi / 2) as usize] {
                        let mut row = x[(t / 4) as usize];
                        if r < 256 {
                            row[(r / 64) as usize] &= !(1u64 << (r % 64))
                        }
                        for j in 0..W {
                            bits[j] |= row[j]
                        }
                    }
                }
                for j in 0..W {
                    prev[j] = bits[j] | g.uses[i][j];
                    diff[j] |= if FIRST && pass == 1 {
                        prev[j]
                    } else {
                        bits[j] ^ y[i][j]
                    };
                    x[i][j] = prev[j];
                    y[i][j] = bits[j];
                }
            }
            end = base;
        }
        if diff == [0; 4] {
            return pass;
        }
        if forward {
            return if limit > pass { pass + 1 } else { 0 };
        }
        diff = [0; 4];
    }
    0
}

const R: Solve = trial::<false, false, false, true, 0>;
const RS: Solve = trial::<true, false, false, true, 0>;
const RT: Solve = trial::<false, true, false, true, 0>;
const RJ: Solve = trial::<true, true, false, true, 0>;
const RF: Solve = trial::<false, false, true, true, 0>;
const RP: Solve = trial::<false, false, false, false, 0>;
const RX: Solve = trial::<false, false, true, false, 0>;
const STREAM: Solve = trial::<false, false, false, true, 1>;
const PLAN: Solve = trial::<false, false, false, true, 2>;

fn one(g: &Graph, s: &mut State, limit: u64, facts: u32) -> u64 {
    if limit == 0 {
        return 0;
    }
    if facts & 4 == 0 {
        return 1;
    }
    let [x, y] = s;
    let n = g.rows.len();
    assert_eq!(x.len(), n);
    assert_eq!(y.len(), n);
    assert_eq!(g.defs.len(), n);
    assert_eq!(g.uses.len(), n);
    let mut prev = 0;
    for i in (0..n).rev() {
        let [a, b, _, _] = g.rows[i];
        let mut bits = if a as usize == 4 * (i + 1) {
            prev
        } else if a == u32::MAX {
            0
        } else {
            x[(a / 4) as usize][0]
        };
        if b != u32::MAX {
            bits |= x[(b / 4) as usize][0]
        }
        bits &= !g.defs[i][0];
        prev = bits | g.uses[i][0];
        y[i][0] = bits;
        x[i][0] = prev;
    }
    if limit == 1 { 0 } else { 2 }
}

fn comparable<const CHECK: bool>(g: &Graph, s: &mut State, limit: u64) -> u64 {
    // Use the identical generic traversal on the left of the plan and
    // reduction diagnostics. A separate control measures the uniform loop.
    trial::<false, false, false, CHECK, 3>(g, s, limit)
}

// The real builder is the only caller of this path in measurements.
// The two controls receive identical construction summaries.
fn consume<const K: bool, const SINGLE: bool>(
    g: &Graph,
    s: &mut State,
    limit: u64,
    facts: u32,
) -> u64 {
    if K {
        let [x, y] = s;
        if SINGLE {
            return single::solve(
                g.rows.as_flattened(),
                g.edges.as_flattened(),
                g.defs.as_flattened(),
                g.uses.as_flattened(),
                x.as_flattened_mut(),
                y.as_flattened_mut(),
                limit,
                facts,
            )
            .unwrap();
        }
        return specialized::solve(
            g.rows.as_flattened(),
            g.edges.as_flattened(),
            g.defs.as_flattened(),
            g.uses.as_flattened(),
            x.as_flattened_mut(),
            y.as_flattened_mut(),
            limit,
            facts,
        )
        .unwrap();
    }
    if limit == u64::MAX {
        return u64::MAX;
    }
    if SINGLE && facts & 3 == 1 {
        return one(g, s, limit, facts);
    }
    let seed = [(facts & 4) as u64, 0, 0, 0];
    if facts & 2 == 0 {
        lane(g, s, limit, seed[0], facts & 1 != 0)
    } else {
        wide(g, s, limit, seed, facts & 1 != 0)
    }
}

fn metadata(g: &Graph) -> u32 {
    let forward = g.edges.is_empty()
        && g.rows
            .iter()
            .enumerate()
            .all(|(i, r)| r[0] as usize > 4 * i && r[1] as usize > 4 * i);
    let upper = g.uses.iter().any(|r| r[1..] != [0; 3]);
    let any = g.uses.iter().any(|r| *r != [0; 4]);
    u32::from(forward) + u32::from(upper) * 2 + u32::from(any) * 4
}

fn fixture<const K: bool, const SINGLE: bool>(g: &Graph, s: &mut State, limit: u64) -> u64 {
    consume::<K, SINGLE>(g, s, limit, metadata(g))
}

fn fused<const K: bool, const SINGLE: bool>(f: &FuncAnalysis) -> Output {
    let (g, map, bits) = construct(&f.insts, &f.handlers, f.meta.num_regs).unwrap();
    let mut s = g.empty();
    let n = consume::<K, SINGLE>(&g, &mut s, g.budget(), bits);
    assert!((1..=g.budget()).contains(&n));
    let [x, y] = s.map(convert::<false>);
    (x, y, map)
}

fn integrated<const K: bool, const SINGLE: bool>(funcs: &[FuncAnalysis]) -> impl FnMut() + '_ {
    move || {
        for f in black_box(funcs) {
            black_box(fused::<K, SINGLE>(f));
        }
    }
}

fn check(g: &Graph, log: &[State]) {
    assert!(g.valid());
    let empty = g.empty();
    for solver in [
        base as Solve,
        skip,
        thin,
        joint,
        first,
        built,
        fresh,
        trusted,
        folded,
        R,
        RS,
        RT,
        RJ,
        RF,
        RP,
        RX,
        STREAM,
        PLAN,
        flow::scheduled,
        fixture::<false, false>,
        fixture::<true, false>,
        fixture::<false, true>,
        fixture::<true, true>,
        comparable::<true>,
        comparable::<false>,
    ] {
        for limit in 0..=log.len() + 1 {
            let mut state = empty.clone();
            let done = limit >= log.len();
            let want = if limit == 0 {
                &empty
            } else {
                &log[limit.min(log.len()) - 1]
            };
            assert_eq!(
                solver(g, &mut state, limit as u64),
                if done { log.len() as u64 } else { 0 }
            );
            assert_eq!(&state, want);
        }
        let mut state = empty.clone();
        assert_eq!(solver(g, &mut state, u64::MAX), u64::MAX);
        assert_eq!(state, empty);
    }
}

fn cases() {
    unusual(check);
    let mut forward = graph(3);
    forward.rows[0] = [4, 8, 0, 0];
    check(&forward, &snapshots(&forward));
    forward.uses[1][0] = 1;
    forward.uses[2][0] = 2;
    check(&forward, &snapshots(&forward));
    for reg in [0, 63, 64, 255, 256, 261] {
        let mut g = graph(3);
        g.rows[0] = [0, u32::MAX, 0, 0];
        g.rows[1] = [u32::MAX, u32::MAX, 0, 2];
        g.edges.push([0, reg]);
        g.rows[2] = [u32::MAX, u32::MAX, 2, 2];
        g.uses[0] = [u64::MAX, 0, 0, 0];
        check(&g, &snapshots(&g));
        g.uses[2][3] = 1 << 63;
        check(&g, &snapshots(&g));
        g.uses[0] = [u64::MAX; 4];
        let full = snapshots(&g);
        let mut expected = [u64::MAX; 4];
        if reg < 256 {
            expected[(reg / 64) as usize] ^= 1 << (reg % 64)
        }
        assert_eq!(full[0][1][1], [0; 4]);
        for state in &full[1..] {
            assert_eq!(state[1][1], expected)
        }
        if (64..256).contains(&reg) {
            let mut mutant = graph(3);
            mutant.rows = g.rows.clone();
            mutant.uses = g.uses.clone();
            mutant.edges.push([0, 256]);
            let mut s = mutant.empty();
            joint(&mutant, &mut s, 2);
            assert_ne!(s[1][1], expected);
        }
        check(&g, &full);
    }
    let mut g = graph(1);
    g.rows[0][0] = 0;
    g.uses[0][0] = 1;
    let log = snapshots(&g);
    assert_eq!(log.len(), 3);
    check(&g, &log);
    let checked = [
        base as Solve,
        skip,
        thin,
        joint,
        first,
        R,
        RS,
        RT,
        RJ,
        RF,
        STREAM,
        PLAN,
    ];
    for solver in checked.into_iter().chain([built as Solve]) {
        for k in 0..2 {
            let mut s = g.empty();
            s[k][0][3] = 1;
            let before = s.clone();
            assert_eq!(solver(&g, &mut s, 4), u64::MAX);
            assert_eq!(s, before);
        }
    }
    for solver in checked.into_iter().chain([fresh as Solve]) {
        for (row, edge) in [
            ([0, 12, 0, 2], [0, 0]),
            ([0, 4, 0, 2], [1, 0]),
            ([0, 4, 0, 4], [0, 0]),
            ([0, 4, 0, 1], [0, 0]),
            ([0, 4, 2, 2], [0, 0]),
        ] {
            let mut bad = graph(3);
            bad.rows[2] = row;
            bad.edges.push(edge);
            let mut s = bad.empty();
            assert_eq!(solver(&bad, &mut s, 4), u64::MAX);
            assert_eq!(s, bad.empty());
        }
    }
}

fn chain(g: &Graph, s: &mut State, _: u64) -> u64 {
    let [x, y] = s;
    if x.len() != y.len() || g.defs.len() != x.len() || g.uses.len() != x.len() {
        return 0;
    }
    let mut p = [0; 4];
    for i in (0..x.len()).rev() {
        for j in 0..4 {
            y[i][j] = p[j] & !g.defs[i][j];
            p[j] = y[i][j] | g.uses[i][j];
        }
        x[i] = p;
    }
    1
}

fn vectors() {
    for n in 0..17 {
        for fill in [0, 1, u64::MAX] {
            let d = vec![fill; n];
            let u = vec![fill.rotate_left(4); n];
            let mut got = [vec![7; n], vec![9; n]];
            let mut want = got.clone();
            let [x, y] = &mut want;
            let a = straight::run(&d, &u, x, y).unwrap();
            let [x, y] = &mut got;
            assert_eq!(vector::run(&d, &u, x, y).unwrap(), a);
            assert_eq!(got, want);
            assert_eq!(a, u64::from(n % 4 == 0));
        }
    }
}

fn rows(graphs: &[Graph], solver: Solve, clear: bool) -> impl FnMut() + '_ {
    let mut scratch = graphs.iter().map(Graph::empty).collect::<Vec<_>>();
    move || {
        for (g, s) in black_box(graphs).iter().zip(&mut scratch) {
            if clear {
                for c in s.iter_mut() {
                    c.fill([0; 4])
                }
            }
            let count = solver(g, s, g.budget());
            assert!((1..=g.budget()).contains(&count));
            black_box(&*s);
        }
    }
}

// @ref LLP 0047.006#revision — observe reuse separately. Timing calls
// do not inspect addresses. Forced copying holds the old column live.
fn convert<const COPY: bool>(v: Vec<Row>) -> Vec<RegSet> {
    if COPY {
        v.iter().copied().map(RegSet).collect()
    } else {
        v.into_iter().map(RegSet).collect()
    }
}

#[inline(never)]
fn convert_once(v: Vec<Row>) -> Vec<RegSet> {
    convert::<false>(v)
}

fn full(f: &FuncAnalysis, solver: Solve, copy: bool) -> Output {
    let (g, map) = flow::prepare(&f.insts, &f.handlers, f.meta.num_regs).unwrap();
    let mut s = g.empty();
    let n = solver(&g, &mut s, g.budget());
    assert!((1..=g.budget()).contains(&n));
    let [x, y] = if copy {
        s.map(convert::<true>)
    } else {
        s.map(convert::<false>)
    };
    (x, y, map)
}
fn live(funcs: &[FuncAnalysis], solver: Solve, copy: bool) -> impl FnMut() + '_ {
    move || {
        for f in black_box(funcs) {
            black_box(full(f, solver, copy));
        }
    }
}
fn original(funcs: &[FuncAnalysis], compact: bool) -> impl FnMut() + '_ {
    move || {
        for f in black_box(funcs) {
            if compact {
                black_box(compact_live(&f.insts, &f.handlers, f.meta.num_regs));
            } else {
                black_box(super::isolated(f));
            }
        }
    }
}

pub fn run() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    if action == "check" {
        cases();
        vectors()
    }
    for (app, arg) in args.enumerate() {
        let data = std::fs::read(&arg).unwrap();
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
        if action == "check" {
            let (mut alloc, mut reuse, mut entries, mut bytes, mut fast) = (0, 0, 0, 0, 0);
            for (g, f) in graphs.iter().zip(&funcs) {
                let log = super::trace(f);
                check(g, &log);
                let mut s = g.empty();
                chain(g, &mut s, 0);
                for fun in [kline as Solve, cline] {
                    let mut out = g.empty();
                    assert_eq!(fun(g, &mut out, 0), 1);
                    assert_eq!(out, s);
                }
                let want = super::isolated(f);
                let (built, _, bits) = construct(&f.insts, &f.handlers, f.meta.num_regs).unwrap();
                assert!(built.valid());
                assert_eq!(metadata(g), bits);
                assert_eq!(fused::<true, false>(f), want);
                assert_eq!(fused::<true, true>(f), want);
                assert_eq!(fused::<false, true>(f), want);
                assert_eq!(fused::<false, false>(f), want);
                assert_eq!(compact_live(&f.insts, &f.handlers, f.meta.num_regs), want);
                for solver in [
                    joint as Solve,
                    RJ,
                    trusted,
                    flow::scheduled,
                    prepared,
                    base,
                    thin,
                    skip,
                ] {
                    assert_eq!(full(f, solver, false), want);
                }
                assert_eq!(full(f, R, true), want);
                for v in s {
                    if !v.is_empty() {
                        alloc += 1;
                        let address = v.as_ptr() as usize;
                        let out = convert_once(v);
                        reuse += usize::from(out.as_ptr() as usize == address);
                    }
                }
                let runs = plan(g);
                entries += runs.len();
                bytes = bytes.max(runs.capacity() * size_of::<usize>());
                fast += runs.iter().sum::<usize>();
            }
            println!(
                "check {name} columns {reuse}/{alloc} plan {entries} peak_capacity {bytes} adjacent {fast}"
            );
            continue;
        }
        macro_rules! pair {
            ($case:expr,$a:expr,$b:expr) => {
                pairs::pair(&action, name, $case, $a, $b)
            };
        }
        pair!(
            "live_single",
            integrated::<true, false>(&funcs),
            integrated::<true, true>(&funcs)
        );
        pair!(
            "live_single_equal",
            integrated::<false, true>(&funcs),
            integrated::<true, true>(&funcs)
        );
        pair!(
            "live_single_rust",
            integrated::<false, false>(&funcs),
            integrated::<false, true>(&funcs)
        );
        pair!(
            "live_fused",
            live(&funcs, base, false),
            integrated::<true, false>(&funcs)
        );
        pair!(
            "live_fused_equal",
            integrated::<false, false>(&funcs),
            integrated::<true, false>(&funcs)
        );
        pair!(
            "live_fused_compact",
            original(&funcs, true),
            integrated::<true, false>(&funcs)
        );
        pair!(
            "live_fused_prepared",
            live(&funcs, prepared, false),
            integrated::<true, false>(&funcs)
        );
        pair!(
            "live_fused_original",
            original(&funcs, false),
            integrated::<true, false>(&funcs)
        );
        pair!(
            "rows_reset",
            rows(&graphs, base, true),
            rows(&graphs, |_, _, _| 1, true)
        );
        pair!(
            "rows_hot",
            rows(&graphs, kline, false),
            rows(&graphs, cline, false)
        );
        for (tag, a, b) in [
            ("noise", base as Solve, base as Solve),
            ("skip", base, skip),
            ("thin", base, thin),
            ("joint", base, joint),
            ("first", base, first),
            ("built", base, built),
            ("fresh", base, fresh),
            ("trusted", base, trusted),
            ("folded", trusted, folded),
            ("schedule", flow::scheduled, base),
            ("rskip", R, RS),
            ("rthin", R, RT),
            ("rjoint", R, RJ),
            ("rfirst", comparable::<true>, RF),
            ("rtrusted", R, RP),
            ("rfolded", comparable::<false>, RX),
            ("uniform", R, comparable::<true>),
            ("stream", comparable::<true>, STREAM),
            ("plan", comparable::<true>, PLAN),
            ("equal", RJ, joint),
            ("line", chain, kline),
            ("vector", kline, cline),
            ("intrinsic", chain, cline),
        ] {
            pair!(
                &format!("rows_{tag}"),
                rows(&graphs, a, true),
                rows(&graphs, b, true)
            )
        }
        for (tag, a, b) in [
            ("noise", base as Solve, base as Solve),
            ("skip", base, skip),
            ("thin", base, thin),
            ("joint", base, joint),
            ("rjoint", R, RJ),
            ("trusted", base, trusted),
            ("equal", RJ, joint),
            ("prepared", prepared, joint),
            ("schedule", flow::scheduled, joint),
            ("tuned", prepared, RJ),
        ] {
            pair!(
                &format!("live_{tag}"),
                live(&funcs, a, false),
                live(&funcs, b, false)
            )
        }
        pair!("live_copy", live(&funcs, R, false), live(&funcs, R, true));
        pair!(
            "live_compact",
            original(&funcs, true),
            live(&funcs, joint, false)
        );
        pair!(
            "live_original",
            original(&funcs, false),
            live(&funcs, joint, false)
        );
    }
}
fn prepared(g: &Graph, s: &mut State, limit: u64) -> u64 {
    if limit == u64::MAX {
        return u64::MAX;
    }
    flow::solve::<true, false>(g, s, limit)
}

// @ref LLP 0047.002#private-machine-calls — shared independent admission calculation.
fn price(g: &Graph, limit: u64, i: usize) -> (u64, u64) {
    let r = g.rows.len() as u64;
    let e = g.edges.len() as u64;
    let mut cap = limit.min(r + 2);
    let rates = [(42, 41, 9), (42, 33, 9), (30, 15, 0), (25, 7, 0)];
    let charge = |p: u64, (base, row, edge): (u128, u128, u128)| {
        let (r, e) = (r as u128, e as u128);
        base + row * r + edge * e + (p as u128) * r * (61 + 30 * e)
    };
    if limit > 2 && (r > 1024 || e > 1024 || charge(cap, rates[0]) > 10_000_000) {
        cap = 2;
        for (j, &[a, b, lo, hi]) in g.rows.iter().enumerate() {
            let at = 4 * j as u32;
            if a <= at
                || b <= at
                || g.edges[lo as usize / 2..hi as usize / 2]
                    .iter()
                    .any(|h| h[0] <= at)
            {
                cap += 1;
                if cap == limit {
                    break;
                }
            }
        }
    }
    let cost = charge(cap, rates[i]);
    assert!(cost <= 10_000_000);
    (cap, cost as u64)
}
