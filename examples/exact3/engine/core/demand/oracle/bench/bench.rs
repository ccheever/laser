// Demand baseline: the same program over stock exact-core and over the K adapter.
// Workloads, fixed before measuring:
//   tree:   64 sources, a balanced Add tree over them (63 bodies), the root retained
//           for settlement; 2,000 turns each write one source and read the root.
//   fan:    one source, 512 Read bodies over it, each retained; 400 turns each write
//           the source, so every body recomputes at settlement.
//   define: a fresh session defines 20,000 sources and 20,000 Read bodies.
// Timing rule: one process runs each workload once to warm up, then 15 timed rounds;
// each round times every workload once. Raw nanoseconds per round are printed. The
// digest of every read value must match between the two builds.
use exact_core::demand::{CellId, DemandValue, Expr, RootKind};
use exact_core::CoreSession;
use std::{hint::black_box, time::Instant};

fn int(v: DemandValue) -> i64 {
    match v {
        DemandValue::Int(i) => i,
        DemandValue::Bool(b) => b as i64,
    }
}

fn tree() -> i64 {
    let mut s = CoreSession::new(1);
    let mut layer: Vec<CellId> = (0..64).map(|i| s.source(DemandValue::Int(i)).unwrap()).collect();
    let leaves = layer.clone();
    while layer.len() > 1 {
        layer = layer.chunks(2).map(|p| s.derive(Expr::Add(p[0], p[1])).unwrap()).collect();
    }
    let root = layer[0];
    s.turn(|t| t.retain(root, RootKind::Settlement)).unwrap();
    let mut digest = 0i64;
    for k in 0..2000i64 {
        let cell = leaves[(k as usize * 7) % 64];
        let v = s
            .turn(|t| {
                t.write_cell(cell, DemandValue::Int(k))?;
                t.read_cell(root)
            })
            .unwrap();
        digest = digest.wrapping_mul(31).wrapping_add(int(v));
    }
    digest
}

fn fan() -> i64 {
    let mut s = CoreSession::new(2);
    let src = s.source(DemandValue::Int(0)).unwrap();
    let bodies: Vec<CellId> = (0..512).map(|_| s.derive(Expr::Read(src)).unwrap()).collect();
    s.turn(|t| {
        for &b in &bodies {
            t.retain(b, RootKind::Settlement)?;
        }
        Ok(())
    })
    .unwrap();
    let mut digest = 0i64;
    for k in 0..400i64 {
        s.turn(|t| t.write_cell(src, DemandValue::Int(k))).unwrap();
        let v = s.turn(|t| t.read_cell(bodies[(k as usize) % 512])).unwrap();
        digest = digest.wrapping_mul(31).wrapping_add(int(v));
    }
    digest
}

fn define() -> i64 {
    let mut s = CoreSession::new(3);
    let mut last = CellId(0);
    for i in 0..20000i64 {
        let a = s.source(DemandValue::Int(i)).unwrap();
        last = s.derive(Expr::Read(a)).unwrap();
    }
    last.0 as i64
}

fn main() {
    let work: [(&str, fn() -> i64); 3] = [("tree", tree), ("fan", fan), ("define", define)];
    for (name, f) in work {
        println!("digest,{name},{}", black_box(f()));
    }
    println!("round,workload,ns");
    for round in 0..15 {
        for (name, f) in work {
            let start = Instant::now();
            black_box(f());
            println!("{round},{name},{}", start.elapsed().as_nanos());
        }
    }
}
