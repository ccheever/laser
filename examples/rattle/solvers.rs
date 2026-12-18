// @ref LLP 0050.001.000#two-independent-solver-answers
use super::{exact, forced, guard, portable, scheduled};
use control::analyze::flow::{Graph, Row, State};
include!("closure.rs");

struct Slices<'a> {
    rows: &'a [[u32; 4]],
    edges: &'a [[u32; 2]],
    defs: &'a [Row],
    uses: &'a [Row],
}
include!("adjacent_rust.rs");

#[cfg(feature = "followup")]
use super::{delta, delta_forced, unrolled};
#[cfg(feature = "followup")]
include!("delta_rust.rs");

pub type Worker = fn(&Graph, &mut State, u64) -> u64;
pub fn rust<const CHECK: bool>(g: &Graph, s: &mut State, limit: u64) -> u64 {
    if CHECK && !g.valid() {
        return u64::MAX;
    }
    expert(
        &Slices {
            rows: &g.rows,
            edges: &g.edges,
            defs: &g.defs,
            uses: &g.uses,
        },
        s,
        limit,
    )
}

#[cfg(feature = "followup")]
pub fn masked<const CHECK: bool>(g: &Graph, s: &mut State, limit: u64) -> u64 {
    if CHECK && !g.valid() {
        return u64::MAX;
    }
    incoming_only(
        &Slices {
            rows: &g.rows,
            edges: &g.edges,
            defs: &g.defs,
            uses: &g.uses,
        },
        s,
        limit,
    )
}

macro_rules! wrap {
    ($arm:ident) => {
        pub fn $arm(g: &Graph, s: &mut State, limit: u64) -> u64 {
            let [x, y] = s;
            $arm::solve(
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
#[cfg(feature = "followup")]
wrap!(unrolled);
#[cfg(feature = "followup")]
wrap!(delta);
#[cfg(feature = "followup")]
wrap!(delta_forced);
wrap!(scheduled);
wrap!(forced);
wrap!(exact);
wrap!(guard);
wrap!(portable);

const WORKERS: &[Worker] = &[
    rust::<true>,
    scheduled,
    forced,
    exact,
    guard,
    portable,
    #[cfg(feature = "followup")]
    unrolled,
    #[cfg(feature = "followup")]
    delta,
    #[cfg(feature = "followup")]
    delta_forced,
    #[cfg(feature = "followup")]
    masked::<true>,
    #[cfg(feature = "control_c")]
    checked_c,
];
const N: u32 = u32::MAX;

// Use the lane equations directly. Retain a complete pre-pass snapshot so
// that a change in after alone still adds one to the convergence count.
fn snapshots(g: &Graph) -> Vec<State> {
    assert!(g.valid());
    let mut s = g.empty();
    let mut log = vec![];
    for _ in 0..g.budget() {
        let old = s.clone();
        for (i, &[a, b, lo, hi]) in g.rows.iter().enumerate().rev() {
            for j in 0..4 {
                let mut bits = 0;
                for next in [a, b] {
                    if next != N {
                        bits |= s[0][next as usize / 4][j];
                    }
                }
                bits &= !g.defs[i][j];
                for &[h, reg] in &g.edges[lo as usize / 2..hi as usize / 2] {
                    let mask = if reg / 64 == j as u32 {
                        1u64 << (reg % 64)
                    } else {
                        0
                    };
                    bits |= s[0][h as usize / 4][j] & !mask;
                }
                s[1][i][j] = bits;
                s[0][i][j] = bits | g.uses[i][j];
            }
        }
        log.push(s.clone());
        if old == s {
            return log;
        }
    }
    panic!("failed to converge")
}

pub fn check(g: &Graph, shipping: Option<Vec<State>>) -> usize {
    let log = snapshots(g);
    assert_eq!(log.last().unwrap(), &closure(g));
    if let Some(trace) = shipping {
        assert_eq!(log, trace);
    }
    for &call in WORKERS {
        for limit in 0..=log.len() + 1 {
            let mut s = g.empty();
            let reply = call(g, &mut s, limit as u64);
            assert_eq!(
                reply,
                if limit < log.len() {
                    0
                } else {
                    log.len() as u64
                }
            );
            if limit == 0 {
                assert_eq!(s, g.empty());
            } else {
                assert_eq!(s, log[limit.min(log.len()) - 1]);
            }
        }
        for side in 0..2 {
            let mut s = g.empty();
            if let Some(row) = s[side].last_mut() {
                row[3] = 17;
                let original = s.clone();
                assert_eq!(call(g, &mut s, 0), u64::MAX);
                assert_eq!(s, original);
            }
        }
        let mut s = g.empty();
        assert_eq!(call(g, &mut s, u64::MAX), u64::MAX);
        assert_eq!(s, g.empty());
    }
    log.len()
}

pub fn fixtures() {
    for count in 0..=4 {
        let mut g = Graph {
            rows: vec![[N, N, 0, 0]; count],
            edges: vec![],
            defs: vec![[0; 4]; count],
            uses: vec![[0; 4]; count],
        };
        assert_eq!(check(&g, None), 1);
        if count == 0 {
            continue;
        }
        g.uses[0][0] = 1;
        g.rows[0][0] = 0;
        assert_eq!(check(&g, None), 3);
        let mut invalid = g;
        invalid.edges.push([0, 0]);
        for &worker in WORKERS {
            let mut s = invalid.empty();
            assert_eq!(worker(&invalid, &mut s, 0), u64::MAX);
            assert_eq!(s, invalid.empty());
        }
    }
    for pair in [[4, 8], [8, 4], [4, N], [N, 4]] {
        let g = Graph {
            rows: vec![[pair[0], pair[1], 0, 0], [8, N, 0, 0], [N, N, 0, 0]],
            edges: vec![],
            defs: vec![[0; 4]; 3],
            uses: vec![[0; 4], [1, 0, 0, 0], [0; 4]],
        };
        assert_eq!(check(&g, None), 2);
    }
    for reg in [0, 63, 64, 127, 128, 191, 192, 255, 256, N] {
        let g = Graph {
            rows: vec![[N, N, 0, 2], [N, N, 2, 2]],
            edges: vec![[4, reg]],
            defs: vec![[u64::MAX; 4]; 2],
            uses: vec![[0; 4], [u64::MAX; 4]],
        };
        assert_eq!(check(&g, None), 2);
    }
    // Generate combinations with cycles, joins, duplicate edges and handlers.
    let mut seed = 17u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 16
    };
    for n in 1..=12 {
        for _ in 0..40 {
            let mut g = Graph {
                rows: vec![],
                edges: vec![],
                defs: vec![],
                uses: vec![],
            };
            for _ in 0..n {
                let [a, b] = std::array::from_fn(|_| match next() % (n + 1) {
                    k if k == n => N,
                    k => k as u32 * 4,
                });
                let lo = g.edges.len() as u32 * 2;
                for _ in 0..next() % 3 {
                    g.edges
                        .push([(next() % n) as u32 * 4, (next() % 300) as u32]);
                }
                g.rows.push([a, b, lo, g.edges.len() as u32 * 2]);
                g.defs.push(std::array::from_fn(|_| next().rotate_left(32)));
                g.uses.push(std::array::from_fn(|_| next() & next()));
            }
            check(&g, None);
        }
    }
    println!("solver controls and 480 seeded graphs passed");
}

// @ref LLP 0050.001.002#price-the-same-boundary
#[cfg(feature = "control_c")]
pub fn checked_c(g: &Graph, state: &mut State, limit: u64) -> u64 {
    unsafe extern "C" {
        fn worker(
            n: usize,
            rows: *const u32,
            edges: *const u32,
            defs: *const u64,
            uses: *const u64,
            x: *mut u64,
            y: *mut u64,
            limit: u64,
        ) -> u64;
    }
    let n = g.rows.len();
    let [x, y] = state;
    if !g.valid()
        || x.len() != n
        || y.len() != n
        || u32::try_from(n * 4).is_err()
        || u32::try_from(g.edges.len() * 2).is_err()
    {
        return u64::MAX;
    }
    // SAFETY: The vectors are initialized and stay borrowed until return.
    // valid() checks alignment, every target, the entire edge partition
    // and both input lengths. Exclusive mutable borrows prove disjointness.
    // Empty vectors are never dereferenced. The worker retains no pointers.
    unsafe {
        worker(
            n * 4,
            g.rows.as_flattened().as_ptr(),
            g.edges.as_flattened().as_ptr(),
            g.defs.as_flattened().as_ptr(),
            g.uses.as_flattened().as_ptr(),
            x.as_flattened_mut().as_mut_ptr(),
            y.as_flattened_mut().as_mut_ptr(),
            limit,
        )
    }
}
