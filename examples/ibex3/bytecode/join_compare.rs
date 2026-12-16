//! @ref LLP 0046.043#revision — same layout and guards for safe Rust,
//! Rust calling hand code and Rust calling Clang vector code.
#[cfg(not(feature = "region_cases"))]
use super::{exact, portable, replay};
unsafe extern "C" {
    fn apply_join(
        defs: *const u64,
        uses: *const u64,
        incoming: *mut u64,
        after: *mut u64,
        graph: *const u32,
        rows: u64,
        base: *const u64,
        capacity: u64,
        state: *mut u64,
        hand: u32,
    );
}

pub fn run<const MODE: u8>(
    defs: &[u64],
    uses: &[u64],
    incoming: &mut [u64],
    after: &mut [u64],
    graph: &[u32],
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
        || hi > graph.len()
        || (hi - lo) % 4 != 0
        || state.len() != 8
    {
        return 0;
    }
    if MODE == 0 {
        let mut i = hi;
        for (((d, u), row), a) in defs[lo..hi]
            .rchunks_exact(4)
            .zip(uses[lo..hi].rchunks_exact(4))
            .zip(graph[lo..hi].rchunks_exact(4))
            .zip(after[lo..hi].rchunks_exact_mut(4))
        {
            i -= 4;
            let t = (row[0] >> 2) as usize;
            if row[1] != u32::MAX
                && let Some(other) = incoming.as_chunks::<4>().0.get(t)
            {
                for (x, y) in state[..4].iter_mut().zip(other) {
                    *x |= *y;
                }
            }
            let dest = &mut incoming[i..i + 4];
            for j in 0..4 {
                let b = state[j] & !d[j];
                state[j] = u[j] | b;
                state[j + 4] |= a[j] ^ b;
                a[j] = b;
                dest[j] = state[j];
            }
        }
    } else {
        let cap = (incoming.len() / 4) as u64;
        let base = incoming.as_mut_ptr();
        // SAFETY: checked ranges have complete rows. Both incoming
        // pointers derive from one edit. The arm reads before stores.
        unsafe {
            apply_join(
                defs.as_ptr().add(hi),
                uses.as_ptr().add(hi),
                base.add(hi),
                after.as_mut_ptr().add(hi),
                graph.as_ptr().add(hi),
                ((hi - lo) / 4) as u64,
                base,
                cap,
                state.as_mut_ptr(),
                u32::from(MODE == 1),
            );
        }
    }
    1
}

#[cfg(not(feature = "region_cases"))]
pub fn cases() {
    // Six adjacent joins. The high non-fallthrough row seeds carry.
    // Each pass observes the new suffix, old self and old prefix.
    for lane in 0..4 {
        let mut g = super::Graph {
            rows: vec![
                [4, u32::MAX, 0, 0],
                [28, 8, 0, 0],
                [8, 12, 0, 0],
                [0, 16, 0, 0],
                [4, 20, 0, 0],
                [4, 24, 0, 0],
                [0, 28, 0, 0],
                [32, u32::MAX, 0, 0],
                [0, u32::MAX, 0, 0],
            ],
            edges: vec![],
            uses: vec![[0; 4]; 9],
            defs: vec![[0; 4]; 9],
        };
        g.uses[0][lane] = 1 << 63;
        g.uses[7][lane] = 1;
        g.defs[3][lane] = 1 << 63;
        let mut trace = vec![];
        for limit in 1..=g.budget() {
            let mut s = g.empty();
            let n = super::flow::solve::<false, true>(&g, &mut s, limit);
            trace.push(s);
            if n > 0 {
                assert_eq!(limit, n);
                break;
            }
        }
        assert!(trace.len() >= 3);
        super::walk_checks::check(&g, Some(&trace));
    }
    // Prefix, suffix, self and straddling rows. Offset NONE, both
    // boundary values and all low bits. Entire buffers include canaries.
    for n in [0usize, 1, 3, 4, 5, 8, 9, 15, 16, 19, 32, 67, 128] {
        let words = (0..n + 2)
            .map(|j| (j as u64 + 19).wrapping_mul(0x83934bbd1135ab77))
            .collect::<Vec<_>>();
        for salt in 0..9 {
            let graph = (0..n)
                .map(|i| match (i + salt) % 9 {
                    0 => u32::MAX,
                    1 => 0,
                    2 => n as u32,
                    3 => i as u32,
                    4 => n.saturating_sub(1) as u32,
                    5 => n.saturating_sub(4) as u32,
                    6 => 1,
                    7 => 3,
                    _ => i.saturating_sub(4) as u32,
                })
                .collect::<Vec<_>>();
            for lo in [0, 1, 2, 3, 4, n / 2, n, n + 1] {
                for hi in (0..=n + 1).chain([u32::MAX as usize]) {
                    let test = |mode| {
                        let mut x = words.iter().map(|w| w.rotate_left(21)).collect::<Vec<_>>();
                        let mut y = words.clone();
                        let mut s = [1, 2, 4, 8, 16, 32, 64, 128];
                        let (d, u, c, a, g, l, h, state) = (
                            &words[..n],
                            &words[1..=n],
                            &mut x[1..=n],
                            &mut y[1..=n],
                            graph.as_slice(),
                            lo as u32,
                            hi as u32,
                            &mut s[..],
                        );
                        let ok = match mode {
                            0 => run::<0>(d, u, c, a, g, l, h, state),
                            1 => run::<1>(d, u, c, a, g, l, h, state),
                            2 => run::<2>(d, u, c, a, g, l, h, state),
                            3 => exact::try_rows(d, u, c, a, g, l, h, state).unwrap(),
                            4 => portable::try_rows(d, u, c, a, g, l, h, state).unwrap(),
                            _ => replay::try_rows(d, u, c, a, g, l, h, state).unwrap(),
                        };
                        (ok, x, y, s)
                    };
                    let want = test(0);
                    for m in 1..6 {
                        assert_eq!(test(m), want, "mode {m} n {n} {lo} {hi} salt {salt}");
                    }
                }
            }
        }
    }
}
