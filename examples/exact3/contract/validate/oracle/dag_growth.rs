// Audit G2: building and reading N nodes through the public DagArena.
// Run in a stock workspace and in the adapter workspace from
// oracle/adapter/run.py prepare: cargo run --release --example dag_growth.
// oracle/dag_growth.txt has two runs of each, compiler 3214567e, a host
// at load average 165 to 190.
use contract_validate::dag::{DagArena, DagNode, NodeId};
use std::time::Instant;
fn main() {
    for sharing in [true, false] {
        for n in [1000usize, 4000, 16000, 64000, 256000] {
            let t = Instant::now();
            let mut a = DagArena::new(sharing);
            let mut last = NodeId(0);
            for i in 0..n {
                last = a.mk(if i % 2 == 0 { DagNode::Number(i as u64) } else { DagNode::Some(last) });
            }
            let built = t.elapsed().as_secs_f64();
            let mut sum = 0u64;
            for i in 0..n {
                if let DagNode::Number(x) = a.node(NodeId(i)) { sum += *x }
            }
            println!("sharing={sharing} n={n} mk={built:.4}s total={:.4}s created={} sum={sum}", t.elapsed().as_secs_f64(), a.created);
        }
    }
}
