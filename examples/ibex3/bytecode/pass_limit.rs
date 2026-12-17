//! @ref LLP 0046.044.003#pass-experiment — Rust host for the generated ABI.
//! Each line retains its original limit, answer and both expected columns.
include!("capped.rs");

fn words<T: std::str::FromStr>(s: &str) -> Vec<T> {
    let body = s.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
    if body.is_empty() {
        return vec![];
    }
    body.split(',').map(|s| s.parse().ok().unwrap()).collect()
}

fn main() {
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let (left, right) = line.split_once(" => ").unwrap();
        let [g, e, d, u, i, a, p]: [&str; 7] = left
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let [answer, expected_in, expected_after]: [&str; 3] = right
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let graph = words::<u32>(g);
        let edges = words::<u32>(e);
        let defs = words::<u64>(d);
        let uses = words::<u64>(u);
        let limit = p.parse::<u64>().unwrap();
        for solver in [ffi::solve, ffi::limited] {
            let mut incoming = words::<u64>(i);
            let mut after = words::<u64>(a);
            let status = solver(
                &graph,
                &edges,
                &defs,
                &uses,
                &mut incoming,
                &mut after,
                limit,
            )
            .unwrap();
            assert_eq!(status, answer.parse::<u64>().unwrap());
            assert_eq!(incoming, words::<u64>(expected_in));
            assert_eq!(after, words::<u64>(expected_after));
        }
        let cap = ffi::pass_limit(&graph, &edges, limit).unwrap();
        if limit == u64::MAX {
            assert_eq!(cap, limit);
        }
        println!("{cap}");
    }
}
