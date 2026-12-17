//! @ref LLP 0047.002#revised-boundary — the private input invariant
//! belongs to this experiment. The K compiler cannot yet enforce it.
use super::super::{isolated, trace};
use super::*;
use inputs::{Built, Fresh};
type Method = fn(Fresh<'_>, u64) -> u64;

mod inputs {
    use super::*;
    mod both {
        include!("both.rs");
    }
    mod geometry {
        include!("geometry.rs");
    }
    mod scratch {
        include!("scratch.rs");
    }
    mod neither {
        include!("neither.rs");
    }

    #[cfg(feature = "validated")]
    mod shared {
        include!("shared.rs");
    }
    #[cfg(feature = "validated")]
    mod repeat {
        include!("repeat.rs");
    }

    pub(super) struct Built(Graph);
    pub(super) struct Fresh<'a> {
        owner: &'a Built,
        state: &'a mut State,
    }

    impl Built {
        pub(super) fn build(f: &FuncAnalysis) -> (Self, BTreeMap<usize, usize>) {
            let (g, map) = flow::prepare(&f.insts, &f.handlers, f.meta.num_regs).unwrap();
            (Self(g), map)
        }

        // An independent way to obtain the same invariant for replay.
        pub(super) fn import(g: Graph) -> Option<Self> {
            flow::words(g.rows.len(), 4)?;
            flow::words(g.edges.len(), 2)?;
            g.valid().then_some(Self(g))
        }

        pub(super) fn view(&self) -> &Graph {
            &self.0
        }

        pub(super) fn clear<'a>(&'a self, s: &'a mut State) -> Option<Fresh<'a>> {
            if s.iter().any(|c| c.len() != self.0.rows.len()) {
                return None;
            }
            for c in s.iter_mut() {
                c.fill([0; 4]);
            }
            Some(Fresh {
                owner: self,
                state: s,
            })
        }

        pub(super) fn start(&self, method: Method, limit: u64) -> (u64, State) {
            let mut state = self.0.empty();
            let count = method(
                Fresh {
                    owner: self,
                    state: &mut state,
                },
                limit,
            );
            (count, state)
        }
    }

    pub(super) fn solve<const K: bool, const G: bool, const S: bool>(
        fresh: Fresh<'_>,
        limit: u64,
    ) -> u64 {
        let g = &fresh.owner.0;
        let [x, y] = fresh.state;
        if K {
            macro_rules! call {
                ($name:ident) => {
                    $name::invoke_prepared(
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
            return match (G, S) {
                (true, true) => call!(both),
                (true, false) => call!(geometry),
                (false, true) => call!(scratch),
                (false, false) => call!(neither),
            };
        }
        if limit == u64::MAX || (G && !g.valid()) {
            return u64::MAX;
        }
        let mut dirty = [0; 4];
        let mut change = [0; 4];
        if S {
            for ((u, a), b) in g.uses.iter().zip(x.iter()).zip(y.iter()) {
                for j in 0..4 {
                    dirty[j] |= a[j] | b[j];
                    change[j] |= u[j];
                }
            }
            if dirty != [0; 4] {
                return u64::MAX;
            }
        } else {
            for u in &g.uses {
                for j in 0..4 {
                    change[j] |= u[j]
                }
            }
        }
        wide(g, fresh.state, limit, change, false)
    }

    // Admission is calculated independently for the pinned inputs.
    // This prices the same policy, without claiming a Rust step proof.
    pub(super) fn priced(fresh: Fresh<'_>, limit: u64) -> u64 {
        let (cap, _) = price(fresh.owner.view(), limit, 3);
        solve::<false, false, false>(fresh, cap)
    }

    // @ref LLP 0046.040.002.000#review-revision — all three K
    // calls enter checked, including both private hardware links.
    #[cfg(feature = "validated")]
    pub(super) fn checked<const MODE: u8>(fresh: Fresh<'_>, limit: u64) -> u64 {
        let g = fresh.owner.view();
        let [x, y] = fresh.state;
        macro_rules! invoke {
            ($module:ident,$fun:ident) => {
                $module::$fun(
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
        match MODE {
            0 => invoke!(shared, invoke_prepared),
            1 => invoke!(repeat, invoke_prepared),
            2 => invoke!(portable_shared, checked),
            3 | 4 => {
                if limit == u64::MAX || !g.valid() {
                    return u64::MAX;
                }
                if MODE == 3 {
                    let (cap, _) = price(g, limit, 2);
                    solve::<false, false, true>(fresh, cap)
                } else {
                    let (cap, _) = price(g, limit, 0);
                    solve::<false, true, true>(fresh, cap)
                }
            }
            _ => unreachable!(),
        }
    }

    #[cfg(feature = "validated")]
    unsafe extern "C" {
        fn shared_init();
        fn repeat_init();
        fn shared_observe(active: i32);
        fn repeat_observe(active: i32);
        fn shared_last(charge: i32) -> u64;
        fn repeat_last(charge: i32) -> u64;
    }
    #[cfg(feature = "validated")]
    pub(super) fn checked_last(i: usize) -> (u64, u64) {
        let get = [shared_last, repeat_last][i];
        unsafe { (get(0), get(1)) }
    }

    unsafe extern "C" {
        fn both_last(charge: i32) -> u64;
        fn geometry_last(charge: i32) -> u64;
        fn scratch_last(charge: i32) -> u64;
        fn neither_last(charge: i32) -> u64;
        fn both_init();
        fn geometry_init();
        fn scratch_init();
        fn neither_init();
        fn both_observe(active: i32);
        fn geometry_observe(active: i32);
        fn scratch_observe(active: i32);
        fn neither_observe(active: i32);
    }
    pub(super) fn last(i: usize) -> (u64, u64) {
        let get = [both_last, geometry_last, scratch_last, neither_last][i];
        // Invoked immediately after a monitored synchronous solve.
        unsafe { (get(0), get(1)) }
    }
    pub(super) fn observe(active: i32) {
        // One thread owns the private test runtime for its entire life.
        unsafe {
            if active != 0 {
                both_init();
                geometry_init();
                scratch_init();
                neither_init();
            }
            both_observe(active);
            geometry_observe(active);
            scratch_observe(active);
            neither_observe(active);
            #[cfg(feature = "validated")]
            {
                if active != 0 {
                    shared_init();
                    repeat_init();
                }
                shared_observe(active);
                repeat_observe(active);
            }
        }
    }
}

const ARMS: [(&str, Method, Method); 4] = [
    (
        "both",
        inputs::solve::<false, true, true>,
        inputs::solve::<true, true, true>,
    ),
    (
        "geometry",
        inputs::solve::<false, true, false>,
        inputs::solve::<true, true, false>,
    ),
    (
        "scratch",
        inputs::solve::<false, false, true>,
        inputs::solve::<true, false, true>,
    ),
    (
        "neither",
        inputs::solve::<false, false, false>,
        inputs::solve::<true, false, false>,
    ),
];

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

mod public_both {
    include!("both_checked.rs");
}
mod public_geometry {
    include!("geometry_checked.rs");
}
mod public_scratch {
    include!("scratch_checked.rs");
}
mod public_neither {
    include!("neither_checked.rs");
}

#[cfg(feature = "validated")]
mod portable_shared {
    include!("shared_checked.rs");
}
#[cfg(feature = "validated")]
mod portable_repeat {
    include!("repeat_checked.rs");
}
#[cfg(feature = "validated")]
const CHECKED: [Method; 5] = [
    inputs::checked::<0>,
    inputs::checked::<1>,
    inputs::checked::<2>,
    inputs::checked::<3>,
    inputs::checked::<4>,
];

fn replay() {
    fn list<T: std::str::FromStr, const N: usize>(text: &str) -> Vec<[T; N]> {
        let s = text.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
        if s.is_empty() {
            return vec![];
        }
        let mut values = s.split(',').map(|v| v.parse().ok().unwrap());
        let mut result = vec![];
        while values.clone().next().is_some() {
            result.push(std::array::from_fn(|_| values.next().unwrap()));
        }
        result
    }
    for line in include_str!("all.cases").lines() {
        let [g, e, d, u, x, y, p, _, n, a, b]: [&str; 11] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let (g, e, d, u) = (
            list::<u32, 1>(g),
            list::<u32, 1>(e),
            list::<u64, 1>(d),
            list::<u64, 1>(u),
        );
        macro_rules! public {
            ($name:ident) => {{
                let (mut xx, mut yy) = (list::<u64, 1>(x), list::<u64, 1>(y));
                let status = $name::checked(
                    g.as_flattened(),
                    e.as_flattened(),
                    d.as_flattened(),
                    u.as_flattened(),
                    xx.as_flattened_mut(),
                    yy.as_flattened_mut(),
                    p.parse().unwrap(),
                )
                .unwrap();
                assert_eq!(status, n.parse::<u64>().unwrap());
                assert_eq!(xx, list::<u64, 1>(a));
                assert_eq!(yy, list::<u64, 1>(b));
            }};
        }
        public!(public_both);
        public!(public_geometry);
        public!(public_scratch);
        public!(public_neither);
        #[cfg(feature = "validated")]
        {
            public!(portable_shared);
            public!(portable_repeat);
        }
    }
    for active in [1, 0] {
        inputs::observe(active);
        let cases = include_str!("accepted.cases");
        assert_eq!(cases.lines().count(), 703);
        for line in cases.lines() {
            let [g, e, d, u, x, y, limit, sep, n, a, b]: [&str; 11] = line
                .split_whitespace()
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            assert_eq!(sep, "=>");
            let graph = Graph {
                rows: list(g),
                edges: list(e),
                defs: list(d),
                uses: list(u),
            };
            assert_eq!([list::<u64, 4>(x), list(y)], graph.empty());
            let built = Built::import(graph).unwrap();
            let limit = limit.parse().unwrap();
            let expected: (u64, State) = (n.parse().unwrap(), [list(a), list(b)]);
            for (i, (_, rust, k)) in ARMS.into_iter().enumerate() {
                assert_eq!(built.start(rust, limit), expected);
                assert_eq!(built.start(k, limit), expected);
                if active == 1 {
                    assert_eq!(inputs::last(i), price(built.view(), limit, i))
                }
            }
            assert_eq!(built.start(inputs::priced, limit), expected);
            #[cfg(feature = "validated")]
            for (i, method) in CHECKED.into_iter().enumerate() {
                assert_eq!(built.start(method, limit), expected);
                if active == 1 && i < 2 {
                    assert_eq!(
                        inputs::checked_last(i),
                        price(built.view(), limit, [2, 0][i])
                    );
                }
            }
        }
    }
    let b = Built::import(graph(1)).unwrap();
    let mut wrong = [vec![[1; 4]], vec![]];
    assert!(b.clear(&mut wrong).is_none());
    assert_eq!(wrong[0], [[1; 4]]);
    let mut gap = graph(1);
    gap.edges.push([0, 1]);
    gap.rows[0][2..].fill(2);
    assert!(Built::import(gap).is_none());
    let mut target = graph(1);
    target.edges.push([4, 1]);
    target.rows[0][3] = 2;
    assert!(Built::import(target).is_none());
    let mut short = graph(1);
    short.uses.clear();
    assert!(Built::import(short).is_none());
    let mut malformed = graph(1);
    malformed.rows[0][0] = 4;
    assert!(Built::import(malformed).is_none());
    let mut malformed = graph(1);
    malformed.rows[0][2..].fill(2);
    assert!(Built::import(malformed).is_none());
}

fn prepared_rows(graphs: &[Built], method: Method) -> impl FnMut() + '_ {
    let mut states = graphs.iter().map(|g| g.view().empty()).collect::<Vec<_>>();
    move || {
        for (g, s) in black_box(graphs).iter().zip(&mut states) {
            let limit = g.view().budget();
            let n = method(g.clear(s).unwrap(), limit);
            assert!((1..=limit).contains(&n));
            black_box(&*s);
        }
    }
}

fn finish(f: &FuncAnalysis, method: Method) -> Output {
    let (g, map) = Built::build(f);
    let limit = g.view().budget();
    let (n, s) = g.start(method, limit);
    assert!((1..=limit).contains(&n));
    let [x, y] = s.map(convert::<false>);
    (x, y, map)
}

fn complete(funcs: &[FuncAnalysis], method: Method) -> impl FnMut() + '_ {
    move || {
        for f in black_box(funcs) {
            black_box(finish(f, method));
        }
    }
}

pub fn compare_construction() {
    replay();
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    for (app, arg) in args.enumerate() {
        let name = ["mini", "dashboard"][app];
        let data = std::fs::read(arg).unwrap();
        let module = ibex_bc::verify_module_header(&data).unwrap();
        let funcs = (0..module.header.num_functions)
            .map(|id| super::super::analyze_function(&module, id).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(funcs.len(), [66, 47][app]);
        let graphs = funcs.iter().map(|f| Built::build(f).0).collect::<Vec<_>>();
        let verify = || {
            for (g, f) in graphs.iter().zip(&funcs) {
                assert!(g.view().valid());
                let log = trace(f);
                let expected = isolated(f);
                let mut reused = g.view().empty();
                for (_, rust, k) in ARMS {
                    for method in [rust, k] {
                        for c in &mut reused {
                            c.fill([u64::MAX; 4]);
                        }
                        let n = method(g.clear(&mut reused).unwrap(), g.view().budget());
                        assert_eq!(n, log.len() as u64);
                        assert_eq!(&reused, log.last().unwrap());
                        assert_eq!(finish(f, method), expected);
                    }
                }
                assert_eq!(finish(f, inputs::priced), expected);
                #[cfg(feature = "validated")]
                for method in CHECKED {
                    let n = method(g.clear(&mut reused).unwrap(), g.view().budget());
                    assert_eq!(n, log.len() as u64);
                    assert_eq!(&reused, log.last().unwrap());
                    assert_eq!(finish(f, method), expected);
                }
                assert_eq!(fused::<true, false>(f), expected);
                assert_eq!(fused::<false, false>(f), expected);
                assert_eq!(full(f, flow::scheduled, false), expected);
            }
        };
        verify();
        if action == "check" {
            #[cfg(feature = "validated")]
            {
                // Reconstruct affordable's branch independently, outside timing.
                let scans = graphs.iter().filter(|built| {
                    let g = built.view();
                    let (r, e) = (g.rows.len() as u64, g.edges.len() as u64);
                    let p = g.budget().min(r + 2);
                    g.budget() > 2 && (r > 1024 || e > 1024 ||
                        42 + 41*r + 9*e + p*r*(61 + 30*e) > 10_000_000)
                }).count();
                eprintln!("full pass_limit scans {name} {scans}/{}", graphs.len());
            }
            continue;
        }
        let compare = |tag: &str, a: Method, b: Method| {
            pairs::pair(
                &action,
                name,
                &format!("rows_{tag}"),
                prepared_rows(&graphs, a),
                prepared_rows(&graphs, b),
            );
            pairs::pair(
                &action,
                name,
                &format!("live_{tag}"),
                complete(&funcs, a),
                complete(&funcs, b),
            );
        };
        let (_, rust, k) = ARMS[3];
        for (tag, left, right) in ARMS {
            compare(&format!("matched_{tag}"), left, right);
            if tag != "neither" {
                compare(&format!("k_{tag}"), right, k);
                compare(&format!("rust_{tag}"), left, rust);
            }
        }
        #[cfg(feature = "validated")]
        {
            let [shared, repeat, portable, priced, twice] = CHECKED;
            for (tag, other) in [
                ("repeat", repeat),
                ("previous", ARMS[0].2),
                ("prepared", ARMS[2].2),
                ("matched", ARMS[0].1),
                ("priced", priced),
                ("noise", shared),
                ("portable", portable),
                ("constructed", k),
            ] {
                compare(&format!("shared_{tag}"), other, shared);
            }
            compare("rust_repeat", twice, priced);
            pairs::pair(
                &action,
                name,
                "live_shared_specialized",
                integrated::<false, false>(&funcs),
                complete(&funcs, shared),
            );
            pairs::pair(
                &action,
                name,
                "live_shared_k_facts",
                integrated::<true, false>(&funcs),
                complete(&funcs, shared),
            );
            pairs::pair(
                &action,
                name,
                "live_shared_scheduled",
                live(&funcs, flow::scheduled, false),
                complete(&funcs, shared),
            );
            pairs::pair(
                &action,
                name,
                "live_shared_original",
                original(&funcs, false),
                complete(&funcs, shared),
            );
        }
        compare("noise", k, k);
        compare("priced", inputs::priced, k);
        compare("price_cost", rust, inputs::priced);
        #[cfg(not(feature = "memory"))]
        {
            separate(&action, name, "only_k", &graphs, ARMS[0].2, k);
            separate(&action, name, "only_rust", &graphs, ARMS[0].1, rust);
            separate(&action, name, "only_matched", &graphs, rust, k);
        }
        pairs::pair(
            &action,
            name,
            "live_scheduled",
            live(&funcs, flow::scheduled, false),
            complete(&funcs, k),
        );
        pairs::pair(
            &action,
            name,
            "live_k_facts",
            integrated::<true, false>(&funcs),
            complete(&funcs, k),
        );
        pairs::pair(
            &action,
            name,
            "live_rust_facts",
            integrated::<false, false>(&funcs),
            complete(&funcs, k),
        );
        pairs::pair(
            &action,
            name,
            "live_original",
            original(&funcs, false),
            complete(&funcs, k),
        );
        verify();
    }
}

// @ref LLP 0047.002#revised-boundary — time a batch of already
// cleared loans. Keep setup out of the timer and release every loan
// before observing its state. The main pairs still include clearing.
#[cfg(not(feature = "memory"))]
fn separate(action: &str, name: &str, case: &str, graphs: &[Built], a: Method, b: Method) {
    let mut states = graphs.iter().map(|g| g.view().empty()).collect::<Vec<_>>();
    let mut time = |method: Method| {
        let mut elapsed = 0;
        for _ in 0..12 {
            let mut jobs = graphs
                .iter()
                .zip(&mut states)
                .map(|(g, s)| (g.clear(s).unwrap(), g.view().budget()))
                .collect::<Vec<_>>();
            let start = std::time::Instant::now();
            for (fresh, limit) in black_box(&mut jobs).drain(..) {
                let n = method(fresh, limit);
                assert!((1..=limit).contains(&n));
            }
            elapsed += start.elapsed().as_nanos();
            drop(jobs);
            black_box(&states);
        }
        elapsed / 12
    };
    let process = action.parse().unwrap();
    time(a);
    time(b);
    for (i, first) in pairs::order(process).into_iter().enumerate() {
        let (l, r) = if first {
            (time(a), time(b))
        } else {
            let r = time(b);
            (time(a), r)
        };
        println!("ns {name} {case} {process} {i} {l} {r}");
    }
}
