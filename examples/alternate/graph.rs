// @ref LLP 0049#additional-falsifiers-before-the-challenger-freeze — run the full K reference.
include!("reference.rs");

unsafe extern "C" {
    #[link_name = "pass_limit"]
    fn tide_cap(g: *const u32, n: u32, e: *const u32, m: u32, limit: u64) -> u64;
}

fn cap(graph: &[u32], edges: &[u32], limit: u64) -> u64 {
    // Independent geometry check. Each end must equal the next start
    // (or the total edge count), including jumps over empty ranges.
    if limit == u64::MAX || graph.len() % 4 != 0 || edges.len() % 2 != 0 {
        return limit;
    }
    if graph.is_empty() {
        return if edges.is_empty() {
            limit.min(2)
        } else {
            limit
        };
    }
    if graph[2] != 0 {
        return limit;
    }
    let mut count = 2;
    for (index, row) in graph.chunks_exact(4).enumerate() {
        let a = row[2] as usize;
        let b = row[3] as usize;
        if a % 2 != 0
            || b % 2 != 0
            || b != graph
                .get(4 * index + 6)
                .map_or(edges.len(), |x| *x as usize)
        {
            return limit;
        }
        let Some(interval) = edges.get(a..b) else {
            return limit;
        };
        let smallest = row[..2]
            .iter()
            .chain(interval.iter().step_by(2))
            .min()
            .unwrap();
        count += u64::from(*smallest as usize <= 4 * index);
    }
    count.min(limit)
}

fn compare(graph: &[u32], edges: &[u32], limit: u64) {
    let expected = cap(graph, edges, limit);
    assert_eq!(ffi::pass_limit(graph, edges, limit).unwrap(), expected);
    // Both slices live through this call and were made in this test driver.
    let got = unsafe {
        tide_cap(
            graph.as_ptr(),
            graph.len().try_into().unwrap(),
            edges.as_ptr(),
            edges.len().try_into().unwrap(),
            limit,
        )
    };
    assert_eq!(got, expected, "{graph:?} {edges:?} {limit}");
}

fn parse<T: std::str::FromStr>(s: &str) -> Vec<T> {
    s[1..s.len() - 1]
        .split_terminator(',')
        .map(|v| v.parse().ok().unwrap())
        .collect()
}

fn main() {
    let mut count = 0;
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let (left, right) = line.split_once(" => ").unwrap();
        let args = left.split_whitespace().collect::<Vec<_>>();
        let answer = right.split_whitespace().collect::<Vec<_>>();
        let (g, e, d, u) = (
            parse(args[0]),
            parse(args[1]),
            parse(args[2]),
            parse(args[3]),
        );
        let limit = args[6].parse().unwrap();
        compare(&g, &e, limit);
        for run in [ffi::solve, ffi::limited] {
            let (mut x, mut y) = (parse(args[4]), parse(args[5]));
            assert_eq!(
                run(&g, &e, &d, &u, &mut x, &mut y, limit).unwrap(),
                answer[0].parse().unwrap()
            );
            assert_eq!(x, parse::<u64>(answer[1]));
            assert_eq!(y, parse::<u64>(answer[2]));
        }
        count += 1;
    }
    assert_eq!(count, 176);
    let mut cases = 0;
    let none = u32::MAX;
    for n in 0..=96 {
        let mut g = vec![];
        let mut e = vec![];
        for i in 0..n {
            let start = e.len() as u32;
            if i % 3 != 0 {
                e.extend([4 * i + 4, 0, if i % 5 == 0 { 0 } else { none }, 256]);
            }
            g.extend([
                if i % 7 == 0 { 4 * i } else { none },
                none,
                start,
                e.len() as u32,
            ]);
        }
        for limit in [0, 1, 2, 3, 7, 9999, u64::MAX] {
            compare(&g, &e, limit);
            compare(&g, &[none, 0], limit);
            compare(&g, &[1], limit);
            cases += 3;
            if n > 0 {
                compare(&g[1..], &e, limit);
                cases += 1;
                for i in [2, 3, g.len() - 2, g.len() - 1] {
                    for change in [1, 2, none] {
                        let mut bad = g.clone();
                        bad[i] ^= change;
                        compare(&bad, &e, limit);
                        cases += 1;
                    }
                }
            }
        }
    }
    eprintln!("graph {count} tight cases, {cases} additional cap comparisons");
}
