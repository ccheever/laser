//! The transaction journal through the public session, stock Rust against
//! the K log (build-k.sh). Three workloads, named before measuring:
//! commit: a turn that sets the text of 64 standing nodes and commits
//!         (64 first touches; ns per turn);
//! refuse: the same turn refused, so its 64 node records replay (ns per turn);
//! create: a turn that creates 16 nodes and is refused: heads, meta and
//!         node records, pages among them, replayed (ns per turn).
//! Seven rounds; the first is warm-up. A sink defeats dead-code removal.
use exact_core::{CoreFault, CoreSession};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let mut s = CoreSession::new(1);
    let ids = s
        .turn(|t| (0..64).map(|_| t.create_text("a")).collect::<Result<Vec<_>, _>>())
        .unwrap();
    s.take_revision();
    let texts = ["x", "y"];
    for round in 0..7 {
        let mut sink = 0u64;
        let n = 2_000;
        let t = Instant::now();
        for i in 0..n {
            let text = texts[black_box(i) % 2];
            s.turn(|t| ids.iter().try_for_each(|&id| t.set_text(id, text)))
                .unwrap();
            sink += s.take_revision().is_some() as u64;
        }
        let commit = t.elapsed().as_nanos() as f64 / n as f64;
        let t = Instant::now();
        for i in 0..n {
            let text = texts[black_box(i + 1) % 2];
            let r = s.turn(|t| {
                ids.iter().try_for_each(|&id| t.set_text(id, text))?;
                Err::<(), _>(CoreFault::DivByZero)
            });
            sink += r.is_err() as u64;
        }
        let refuse = t.elapsed().as_nanos() as f64 / n as f64;
        let t = Instant::now();
        for _ in 0..n {
            let r = s.turn(|t| {
                for _ in 0..16 {
                    t.create_text("c")?;
                }
                Err::<(), _>(CoreFault::DivByZero)
            });
            sink += r.is_err() as u64;
        }
        let create = t.elapsed().as_nanos() as f64 / n as f64;
        println!(
            "round {round} commit {commit:.1} refuse {refuse:.1} create {create:.1} sink {}",
            black_box(sink)
        );
    }
}
