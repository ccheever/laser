#[allow(dead_code)]
#[path = "perf/walk_bench.rs"]
mod k;
use std::{fs, hint::black_box, path::Path, time::Instant};

#[inline(never)]
fn rust(n: u32, paths: &mut [u32], visits: &mut [u32]) -> i32 {
    if n == 0 || n > 64 || paths.len() < n as usize {
        return -2;
    }
    let mut docs = [([0; 5], 0u32, 0u32, 0u32, 0u32, 0u32); 64];
    let mut uses = [[0; 4]; 64];
    for i in 0..n {
        docs[i as usize] = ([i, 0, 0, i, i], i, 0, i, u32::from(i + 1 < n), 0);
        uses[i as usize] = [i + 1, i, i + 1, i + 1];
    }
    let docs = black_box(&docs);
    let uses = black_box(&uses);
    let mut units = vec![docs[0].0];
    let mut edges = vec![[docs[0].1, u32::MAX, 0, docs[0].2, 1]];
    let mut active = vec![0u32];
    let mut frames = vec![(0u32, 0u32)];
    let mut written = 0;
    while let Some((index, cursor)) = frames.last_mut() {
        let doc = &docs[*index as usize];
        if doc.5 != 0 {
            return -3;
        }
        if *cursor == doc.4 {
            edges[active.pop().unwrap() as usize][4] = 2;
            frames.pop();
            continue;
        }
        let Some(&[id, step, folded, target]) = uses.get((doc.3 + *cursor) as usize) else {
            return -3;
        };
        *cursor += 1;
        let Some(child) = docs.get(id as usize) else {
            return -3;
        };
        for path in [folded, target] {
            if path != u32::MAX {
                if written >= visits.len() {
                    return -3;
                }
                visits[written] = path;
                written += 1;
            }
        }
        if let Some((i, e)) = edges
            .iter()
            .enumerate()
            .find(|(_, e)| e[0] == child.1 && e[4] != 0)
        {
            if e[4] == 1 || (units[i][1] != child.0[1] && (e[3] != 0 || child.2 != 0)) {
                return -3;
            }
            continue;
        }
        if child.0[4] == u32::MAX {
            return -3;
        }
        let parent = *active.last().unwrap();
        active.push(units.len() as u32);
        edges.push([child.1, parent, step, child.2, 1]);
        units.push(child.0);
        frames.push((id, 0));
    }
    if units.len() != n as usize {
        return -3;
    }
    for (dst, unit) in paths.iter_mut().zip(units) {
        *dst = unit[0]
    }
    written as i32
}

fn sample(n: u32, k: bool) -> u128 {
    let start = Instant::now();
    for _ in 0..1000 {
        let n = black_box(n);
        let mut paths = [u32::MAX; 64];
        let mut visits = [u32::MAX; 128];
        let count = if k {
            k::cli_graph_walk_bench(n, &mut paths, &mut visits).unwrap()
        } else {
            rust(n, &mut paths, &mut visits)
        };
        assert_eq!(count, 2 * (n as i32 - 1));
        assert!(paths[..n as usize].iter().copied().eq(0..n));
        assert!(
            visits[..count as usize]
                .iter()
                .copied()
                .eq((1..n).flat_map(|i| [i, i]))
        );
    }
    start.elapsed().as_nanos()
}

fn main() {
    let dir = Path::new("walk-app");
    fs::create_dir_all(dir).unwrap();
    let app = dir.join("app.contract");
    fs::write(
        &app,
        "use tag from \"./helper.contract\"\ncomponent App\n  view\n    text \"ok\"\n",
    )
    .unwrap();
    fs::write(dir.join("helper.contract"), "fn tag() -> number = 1\n").unwrap();
    println!("documents,pair,rust_ns,k_ns,repeat_ns,shipping_two_files_100_ns");
    for n in [3, 64] {
        for i in 0..21 {
            let (r, k) = if i % 2 == 0 {
                (sample(n, false), sample(n, true))
            } else {
                let k = sample(n, true);
                (sample(n, false), k)
            };
            let repeat = sample(n, false);
            let time = Instant::now();
            for _ in 0..100 {
                let graph = contract::source_graph_base(black_box(&app)).unwrap().tail();
                assert_eq!(graph.sources.len(), 2);
                assert!(graph.errors.is_empty());
            }
            println!("{n},{i},{r},{k},{repeat},{}", time.elapsed().as_nanos());
        }
    }
}
