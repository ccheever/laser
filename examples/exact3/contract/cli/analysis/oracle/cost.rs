// Use the raw bindings so attribution and fault injection stay out of timing.
#![allow(dead_code)]
#[path = "abi/entries.rs"]
mod entries;
#[path = "abi/holes.rs"]
mod holes;
#[path = "abi/ranking.rs"]
mod ranking;
#[path = "abi/reply.rs"]
mod reply;
use std::{hint::black_box, time::Instant};
struct Point {
    source_id: u32,
    line: u32,
    col: u32,
    end_col: u32,
}
struct CompileError {
    id: String,
}
include!("original.rs");
include!("rank.rs");

fn sample<T: std::fmt::Debug + Eq>(name: &str, iterations: usize, call: impl Fn(bool) -> T) {
    let expected = call(false);
    assert_eq!(expected, call(true));
    let time = |laser| {
        let start = Instant::now();
        for _ in 0..iterations {
            black_box(call(black_box(laser)));
        }
        start.elapsed().as_nanos()
    };
    time(false);
    time(true);
    for i in 0..21 {
        let a = time(i % 2 == 1);
        let b = time(i % 2 == 0);
        let (rust, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        println!("{name},{i},{iterations},{rust},{k},{}", time(false));
    }
}

fn main() {
    println!("section,pair,calls,rust_ns,k_ns,control_ns");
    for (name, n, iters) in [("holes64", 64, 1000), ("holes512", 512, 30)] {
        let rows: Vec<_> = (0..n).rev().map(|i| [0, i / 2, 1, 2]).collect();
        sample(name, iters, |laser| {
            let keys = black_box(rows.as_slice());
            if laser {
                let [s, l, c, e]: [Vec<_>; 4] =
                    std::array::from_fn(|j| keys.iter().map(|k| k[j]).collect());
                let mut ids = vec![0; keys.len()];
                let len = holes::cli_hole_index(&s, &l, &c, &e, &mut ids).unwrap();
                ids.truncate(len.try_into().unwrap());
                ids
            } else {
                let points = keys
                    .iter()
                    .enumerate()
                    .map(|(i, &[source_id, line, col, end_col])| {
                        (
                            Point {
                                source_id,
                                line,
                                col,
                                end_col,
                            },
                            i as u32,
                        )
                    })
                    .collect();
                original_holes(points).into_values().collect()
            }
        });
    }
    let rows: Vec<_> = [
        ("lower-symbol-platform", " ships web (x), where it is blank"),
        ("lower-symbol-alias", ""),
        ("lower-round-button-label", ""),
        ("other", "π"),
    ]
    .into_iter()
    .cycle()
    .take(64)
    .collect();
    sample("rank64", 2000, |laser| {
        let rows = black_box(rows.as_slice());
        if laser {
            let mut data = Vec::new();
            let mut ends = Vec::new();
            for (id, msg) in rows {
                for item in [id, msg] {
                    data.extend_from_slice(item.as_bytes());
                    ends.push(data.len() as u32);
                }
            }
            let mut ranks = vec![0; rows.len()];
            assert_eq!(
                ranking::cli_advice_ranks(&data, &ends, &mut ranks).unwrap(),
                rows.len() as i64
            );
            ranks
        } else {
            rows.iter().map(|(id, msg)| rank(id, msg)).collect()
        }
    });
    let flags: Vec<_> = (0..64).map(|i| i % 4).collect();
    sample("entries64", 5000, |laser| {
        let flags = black_box(flags.as_slice());
        let n = flags.len() as u32;
        let errors = black_box(3);
        if laser {
            let mut rows = vec![0; flags.len()];
            let mut failed = vec![0; flags.len() + errors as usize];
            let len = entries::cli_entry_table(flags, errors, &mut rows, &mut failed).unwrap();
            failed.truncate(len.try_into().unwrap());
            (rows, failed)
        } else {
            let rows = (0..n).collect::<Vec<u32>>();
            let failed = (0..n)
                .filter(|&i| flags[i as usize] == 1)
                .chain(n..n + errors)
                .collect();
            (rows, failed)
        }
    });
    sample("text", 20000, |laser| {
        let (code, kind, name) = black_box((2, "widget", "π–a"));
        if laser {
            let mut buf = vec![0; kind.len() + name.len() + 160];
            let len =
                entries::cli_entry_text(code, kind.as_bytes(), name.as_bytes(), &mut buf).unwrap();
            buf.truncate(len.try_into().unwrap());
            String::from_utf8(buf).unwrap()
        } else {
            original_text(code, kind, name)
        }
    });
    sample("reply", 100000, |laser| {
        let count = black_box(8);
        let mut errors = (0..count).collect::<Vec<_>>();
        if laser {
            let mut reply = [0; 4];
            let status =
                reply::cli_collection_reply(1, 0, 2, count, false, false, &mut reply).unwrap();
            assert_eq!(status, 1);
            errors.truncate(reply[1] as usize);
        }
        original_first(errors)
    });
}
