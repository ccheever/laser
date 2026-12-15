#![allow(dead_code, unused_imports)]
extern crate alloc;
use exact_layout::*;
use std::hint::black_box;

mod placement {
    include!(concat!(env!("GRID_REF"), "/src/placement.rs"));
}
mod k {
    include!(env!("GD_ABI"));
}

fn main() {
    // Measure just the mixed line workload, outside the two timed loops.
    if std::env::args_os().nth(1).is_none() {
        let mut time = std::process::Command::new("time");
        if cfg!(target_os = "macos") {
            time.arg("-l");
        } else {
            time.args(["-f", "%M maximum resident set size"]);
        }
        let output = time
            .arg(std::env::current_exe().unwrap())
            .arg("pairs")
            .output()
            .unwrap();
        let stats = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stats}");
        let line = stats
            .lines()
            .find(|s| s.contains("maximum resident set size"))
            .unwrap();
        let rss: u64 = line.split_whitespace().next().unwrap().parse().unwrap();
        let bytes = if cfg!(target_os = "macos") {
            rss
        } else {
            rss * 1024
        };
        print!("{}", String::from_utf8(output.stdout).unwrap());
        println!("# Peak RSS bytes,{bytes}");
        return;
    }
    use GridLine::*;
    let p = placement::Placement::new(
        [2, 2],
        Default::default(),
        BoxChildren::new(NodeKey::default()),
        0,
        None,
    )
    .unwrap();
    let decode = |tag, value| match tag {
        1 => Line(value as i32),
        2 => Span(value as u32),
        _ => Auto,
    };
    let mut cases = Vec::new();
    for row in include_str!("vectors.txt").lines() {
        let mut words = row.split_whitespace();
        if words.next() != Some("line") {
            continue;
        }
        let v: Vec<i64> = words.map(|s| s.parse().unwrap()).collect();
        if v[0] != 0 {
            continue;
        }
        cases.push((
            [decode(v[2], v[3]), decode(v[4], v[5])],
            (v[2] as u32, v[3], v[4] as u32, v[5]),
            (v[6] as u32, [v[7] as u64, v[8] as u64]),
        ));
    }
    let measure = |native: bool| {
        let t = std::time::Instant::now();
        for _ in 0..8000 {
            for &(pair, (a, x, b, y), expected) in &cases {
                let got = if native {
                    let mut dst = [0; 2];
                    let mask = k::gd_absolute_edges(2, 0, 2, a, x, b, y, &mut dst).unwrap();
                    (mask, dst)
                } else {
                    let [l, r] = black_box(&p).positioned_lines(0, pair);
                    (
                        l.is_some() as u32 + 2 * r.is_some() as u32,
                        [l.unwrap_or_default() as u64, r.unwrap_or_default() as u64],
                    )
                };
                assert_eq!(got, expected);
            }
        }
        t.elapsed().as_nanos()
    };
    println!("calls,rust_ns,k_ns");
    for i in 0..10 {
        let a = measure(i % 2 == 0);
        let b = measure(i % 2 == 1);
        let (r, k) = if i % 2 == 0 { (b, a) } else { (a, b) };
        println!("{},{r},{k}", cases.len() * 8000);
    }
}
