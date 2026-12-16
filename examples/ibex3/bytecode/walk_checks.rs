//! @ref LLP 0046.037#revision — propagate from uses to predecessors.
//! This oracle neither sweeps in order nor tests for a stable pass.
#[cfg(feature = "whole")]
use super::whole;
use super::{Graph, State, carry, exact, plain, portable, replay};
use std::collections::VecDeque;

fn closure(g: &Graph) -> State {
    let n = g.rows.len();
    let mut parents = vec![vec![]; n];
    for (i, &[a, b, start, end]) in g.rows.iter().enumerate() {
        for t in [a, b] {
            if t != u32::MAX {
                parents[t as usize / 4].push((i, g.defs[i]));
            }
        }
        for &[h, reg] in &g.edges[start as usize / 2..end as usize / 2] {
            let mut mask = [0u64; 4];
            if reg < 256 {
                mask[(reg >> 6) as usize] = 1 << (reg & 63);
            }
            parents[h as usize / 4].push((i, mask));
        }
    }
    let mut inside = g.uses.clone();
    let mut after = vec![[0; 4]; n];
    let mut q = (0..n).collect::<VecDeque<_>>();
    while let Some(target) = q.pop_front() {
        for &(i, kill) in &parents[target] {
            let old = inside[i];
            for j in 0..4 {
                after[i][j] |= inside[target][j] & !kill[j];
                inside[i][j] |= after[i][j];
            }
            if inside[i] != old {
                q.push_back(i);
            }
        }
    }
    [inside, after]
}

include!("walk_snapshots.rs");

pub fn check(g: &Graph, trace: Option<&[State]>) {
    let want = closure(g);
    let mut state = g.empty();
    let passes = super::flow::solve::<false, true>(g, &mut state, g.budget());
    assert!((1..=g.budget()).contains(&passes));
    assert_eq!(state, want);
    if let Some(log) = trace {
        assert_eq!(passes as usize, log.len());
        assert_eq!(log.last(), Some(&want));
    }
    for solver in super::SOLVERS {
        let mut actual = g.empty();
        let n = solver(g, &mut actual, g.budget());
        assert_eq!(n, passes);
        assert_eq!(actual, want);
        if let Some(log) = trace {
            for (p, snapshot) in log.iter().enumerate() {
                let mut x = g.empty();
                let k = solver(g, &mut x, p as u64 + 1);
                assert_eq!(k, if p + 1 == log.len() { passes } else { 0 });
                assert_eq!(&x, snapshot, "pass {}", p + 1);
            }
        }
    }
}

pub fn cases() {
    for width in [2, 4] {
        let last = (u32::MAX / width) as usize;
        assert_eq!(super::flow::words(last, width), Some((last as u32) * width));
        assert_eq!(super::flow::words(last + 1, width), None);
        assert_eq!(super::flow::words(usize::MAX, width), None);
    }
    unusual(|g, log| check(g, Some(log)));
    check(&graph(4), None);
    let mut self_edge = graph(1);
    self_edge.rows[0][0] = 0;
    self_edge.uses[0][3] = 1 << 63;
    let high = self_edge.uses.clone();
    check(
        &self_edge,
        Some(&[
            [high.clone(), vec![[0; 4]]],
            [high.clone(), high.clone()],
            [high.clone(), high],
        ]),
    );
    let mut g = graph(3);
    g.rows = vec![[4, 4, 0, 4], [0, 8, 4, 6], [8, u32::MAX, 6, 6]];
    g.edges = vec![[8, 255], [4, 256], [0, 65535]];
    g.defs[0] = [u64::MAX; 4];
    g.uses[2] = [1, 2, 3, 1 << 63];
    g.uses[1] = [0, 4, 5, 1 << 63];
    check(&g, Some(&snapshots(&g)));
    let mut joins = graph(3);
    joins.rows = vec![[4, 0, 0, 4], [8, 4, 4, 6], [u32::MAX, u32::MAX, 6, 10]];
    joins.edges = vec![[0, 63], [0, 64], [4, 64], [0, 255], [8, 256]];
    joins.uses[0] = [1 << 63, 1, 0, 1 << 63];
    joins.uses[2][3] = 1 << 63;
    joins.defs[0] = [u64::MAX; 4];
    check(&joins, Some(&snapshots(&joins)));
    for solve in super::SOLVERS {
        let mut s = g.empty();
        assert_eq!(solve(&g, &mut s, u64::MAX), u64::MAX);
        assert_eq!(s, g.empty());
        assert_eq!(solve(&g, &mut s, 0), 0);
        assert_eq!(s, g.empty());
        for col in 0..2 {
            let mut malformed = g.empty();
            malformed[col][2][3] = 1;
            let initial = malformed.clone();
            assert_eq!(solve(&g, &mut malformed, g.budget()), u64::MAX);
            assert_eq!(malformed, initial);
        }
        for col in 0..2 {
            let mut short = g.empty();
            short[col].pop();
            assert_eq!(solve(&g, &mut short, g.budget()), u64::MAX);
            assert_eq!(short[col], vec![[0; 4]; 2]);
            assert_eq!(short[1 - col], vec![[0; 4]; 3]);
        }
    }
    for i in 0..12 {
        let mut bad = graph(3);
        bad.rows.clone_from(&g.rows);
        bad.edges.clone_from(&g.edges);
        bad.uses.clone_from(&g.uses);
        match i {
            0 => bad.rows[0][0] = 12,
            1 => bad.rows[2][1] = 1,
            2 => bad.rows[1][2] = 2,
            3 => bad.rows[2][3] = 8,
            4 => bad.rows[1][3] = 5,
            5 => bad.edges[2][0] = u32::MAX - 3,
            6 => bad.edges[0][0] = 3,
            7 => {
                bad.defs.pop();
            }
            8 => {
                bad.uses.pop();
            }
            9 => bad.edges.push([0, 0]),
            10 => bad.rows[1][3] = 2,
            _ => bad.rows[2][0] = u32::MAX - 1,
        }
        for solve in super::SOLVERS {
            let mut state = bad.empty();
            assert_eq!(solve(&bad, &mut state, 0), u64::MAX);
            assert_eq!(solve(&bad, &mut state, bad.budget()), u64::MAX);
            assert_eq!(state, bad.empty());
        }
    }
    macro_rules! malformed {
        ($m:ident) => {{
            let target = $m::solve;
            assert_eq!(
                target(&[0; 7], &[], &[0; 7], &[0; 7], &mut [0; 7], &mut [0; 7], 4).unwrap(),
                u64::MAX
            );
            let mut x = [0u64; 8];
            let mut y = [0u64; 8];
            for (rows, edges) in [(&[0u32; 7][..], &[][..]), (&[0; 8], &[0][..])] {
                assert_eq!(
                    target(rows, edges, &[0; 8], &[1; 8], &mut x, &mut y, 4).unwrap(),
                    u64::MAX
                );
                assert_eq!((x, y), ([0; 8], [0; 8]));
            }
        }};
    }
    malformed!(plain);
    malformed!(carry);
    malformed!(portable);
    malformed!(exact);
    malformed!(replay);
    #[cfg(feature = "whole")]
    malformed!(whole);
    let mut seed = 37u64;
    let mut random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 17
    };
    for n in (1..=48).chain([4096]) {
        let mut x = graph(n);
        for i in 0..n {
            let target = |r: u64| 4 * (r % (n as u64)) as u32;
            x.uses[i][(random() % 4) as usize] = 1 << (random() % 64);
            x.defs[i][(random() % 4) as usize] = random();
            x.rows[i][0] = target(random());
            if random() % 3 == 0 {
                x.rows[i][1] = target(random());
            }
            x.rows[i][2] = 2 * x.edges.len() as u32;
            if random() % 5 == 0 {
                for _ in 0..=random() % 3 {
                    x.edges.push([target(random()), (random() % 270) as u32]);
                }
            }
            x.rows[i][3] = 2 * x.edges.len() as u32;
        }
        check(&x, None);
    }
}
