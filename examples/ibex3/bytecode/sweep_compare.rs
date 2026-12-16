//! @ref LLP 0046.041#trial — validated, identically split Rust solver.
use super::{Graph, State, exact, portable, replay};

#[cfg(feature = "indexed")]
use super::join_compare::run;

#[cfg(not(feature = "indexed"))]
unsafe extern "C" {
    fn apply_run(
        defs: *const u64,
        uses: *const u64,
        incoming: *mut u64,
        after: *mut u64,
        rows: u64,
        words: *mut u64,
        hand: u32,
    );
}

#[cfg(not(feature = "indexed"))]
pub fn run<const MODE: u8>(
    defs: &[u64],
    uses: &[u64],
    incoming: &mut [u64],
    after: &mut [u64],
    lo: u32,
    hi: u32,
    state: &mut [u64],
) -> u64 {
    let (lo, hi) = (lo as usize, hi as usize);
    if lo > hi
        || hi > defs.len()
        || hi > uses.len()
        || hi > incoming.len()
        || hi > after.len()
        || (hi - lo) % 4 != 0
        || state.len() != 8
    {
        return 0;
    }
    if MODE == 0 {
        for (((d, u), dst), a) in defs[lo..hi]
            .rchunks_exact(4)
            .zip(uses[lo..hi].rchunks_exact(4))
            .zip(incoming[lo..hi].rchunks_exact_mut(4))
            .zip(after[lo..hi].rchunks_exact_mut(4))
        {
            for j in 0..4 {
                let b = state[j] & !d[j];
                state[j] = u[j] | b;
                state[j + 4] |= a[j] ^ b;
                a[j] = b;
                dst[j] = state[j];
            }
        }
    } else {
        // SAFETY: the checks above establish whole 32-byte rows before
        // each end cursor. The three edits borrow separate storage. The
        // C adapter returns exactly eight initialized state words.
        unsafe {
            apply_run(
                defs[..hi].as_ptr_range().end,
                uses[..hi].as_ptr_range().end,
                incoming[..hi].as_mut_ptr_range().end,
                after[..hi].as_mut_ptr_range().end,
                ((hi - lo) / 4) as u64,
                state.as_mut_ptr(),
                u32::from(MODE == 1),
            );
        }
    }
    1
}

pub fn solve<const MODE: u8>(g: &Graph, out: &mut State, limit: u64) -> u64 {
    let n = g.rows.len();
    if limit == u64::MAX || !g.valid() || out.iter().any(|s| s.len() != n) {
        return u64::MAX;
    }
    let [incoming, after] = out;
    let mut first = 0;
    for ((u, a), b) in g
        .uses
        .as_flattened()
        .iter()
        .zip(incoming.as_flattened())
        .zip(after.as_flattened())
    {
        first |= u;
        if a | b != 0 {
            return u64::MAX;
        }
    }
    for pass in 1..=limit {
        let mut state = [0u64; 8];
        state[4] = first;
        first = 0;
        let mut i = n;
        while i > 0 {
            let end = i;
            i -= 1;
            let [a, b, lo, hi] = g.rows[i];
            let adj = |k: usize| {
                let [a, b, l, h] = g.rows[k];
                let next = 4 * (k + 1);
                l == h
                    && ((a as usize == next && b == u32::MAX)
                        || (cfg!(feature = "indexed") && a != u32::MAX && b as usize == next))
            };
            if adj(i) {
                while i > 0 && adj(i - 1) {
                    i -= 1;
                }
                let ok = run::<MODE>(
                    g.defs.as_flattened(),
                    g.uses.as_flattened(),
                    incoming.as_flattened_mut(),
                    after.as_flattened_mut(),
                    #[cfg(feature = "indexed")]
                    g.rows.as_flattened(),
                    4 * i as u32,
                    4 * end as u32,
                    &mut state,
                );
                assert_eq!(ok, 1);
                continue;
            }
            let mut row = if a as usize == 4 * (i + 1) {
                state[..4].try_into().unwrap()
            } else if a == u32::MAX {
                [0; 4]
            } else {
                incoming[a as usize / 4]
            };
            for j in 0..4 {
                if b != u32::MAX {
                    row[j] |= incoming[b as usize / 4][j];
                }
                row[j] &= !g.defs[i][j];
            }
            for &[t, r] in &g.edges[lo as usize / 2..hi as usize / 2] {
                let mut x = incoming[t as usize / 4];
                if r < 256 {
                    x[(r / 64) as usize] &= !(1 << (r % 64));
                }
                for j in 0..4 {
                    row[j] |= x[j];
                }
            }
            for j in 0..4 {
                state[j] = row[j] | g.uses[i][j];
                state[j + 4] |= after[i][j] ^ row[j];
                incoming[i][j] = state[j];
            }
            after[i] = row;
        }
        if state[4..] == [0; 4] {
            return pass;
        }
    }
    0
}

pub fn cases() {
    // A difference generated above the run must survive an unchanged
    // row. At limit two this graph has not yet reached the stable pass.
    for j in 0..4 {
        let mut g = Graph {
            rows: vec![
                [u32::MAX, u32::MAX, 0, 2],
                [8, u32::MAX, 2, 2],
                [0, 4, 2, 2],
            ],
            edges: vec![[4, 256]],
            uses: vec![[0; 4]; 3],
            defs: vec![[0; 4]; 3],
        };
        g.uses[0][j] = 1 << 63;
        g.defs[1][j] = 1 << 63;
        let mut s = g.empty();
        s[0][0][j] = 1 << 63;
        let mut t = s.clone();
        t[1][2][j] = 1 << 63;
        t[0][2][j] = 1 << 63;
        super::walk_checks::check(&g, Some(&[s, t.clone(), t]));
    }
    #[cfg(feature = "indexed")]
    super::join_compare::cases();
    #[cfg(not(feature = "indexed"))]
    for n in [
        0usize, 1, 2, 3, 4, 5, 7, 8, 15, 16, 19, 32, 67, 128, 511, 1025,
    ] {
        let data = (0..n + 1)
            .map(|v| (v as u64 + 1).wrapping_mul(0x3177c0096789abcd))
            .collect::<Vec<_>>();
        for lo in [0, 1, 2, 3, 4, n / 2, n, n + 1] {
            for hi in (0..=n + 1).chain([u32::MAX as usize]) {
                let initial = || {
                    [
                        vec![19; n + 2],
                        vec![0xfee907bddece1142; n + 2],
                        vec![1, 2, 4, 8, 16, 32, 64, 128],
                    ]
                };
                let tests = |[x, y, s]: &mut [Vec<u64>; 3], mode| {
                    let args = (
                        &data[..n],
                        &data[1..],
                        &mut x[1..=n],
                        &mut y[1..=n],
                        lo as u32,
                        hi as u32,
                        s.as_mut_slice(),
                    );
                    let (a, b, c, d, l, h, state) = args;
                    match mode {
                        0 => run::<0>(a, b, c, d, l, h, state),
                        1 => run::<1>(a, b, c, d, l, h, state),
                        2 => run::<2>(a, b, c, d, l, h, state),
                        3 => exact::try_rows(a, b, c, d, l, h, state).unwrap(),
                        4 => portable::try_rows(a, b, c, d, l, h, state).unwrap(),
                        #[cfg(feature = "proved_reverse")]
                        6 => super::prior::try_rows(a, b, c, d, l, h, state).unwrap(),
                        _ => replay::try_rows(a, b, c, d, l, h, state).unwrap(),
                    }
                };
                let mut want = initial();
                let ret = tests(&mut want, 0);
                let implementations = if cfg!(feature = "proved_reverse") {
                    6
                } else {
                    5
                };
                for mode in 1..=implementations {
                    let mut actual = initial();
                    assert_eq!(tests(&mut actual, mode), ret);
                    assert_eq!(actual, want, "{mode} {lo} {hi}");
                }
            }
        }
    }
}
