//! @ref LLP 0046.044.009#composition-test — independent scatter
//! oracle over logical successors, before packing offsets for K.
use ibex_aot::analyze::*;
use ibex_bc::ExceptionHandler;
use std::collections::BTreeMap;
mod walk_graph;
include!("succ.rs");

fn line<T: std::fmt::Debug>(a: &[T]) -> String {
    format!("{a:?}").replace(' ', "")
}

fn main() {
    let mut functions = 0;
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(path).unwrap();
        let m = ibex_bc::verify_module_header(&bytes).unwrap();
        for id in 0..m.header.num_functions {
            let f = analyze_function(&m, id).unwrap();
            let n = f.insts.len();
            let (g, _) = walk_graph::prepare(&f.insts, &f.handlers, f.meta.num_regs).unwrap();
            let mut links = vec![];
            for &[a, b, _, _] in &g.rows {
                for j in [a, b] {
                    links.push(if j == u32::MAX { j } else { j / 2 });
                }
            }
            for lane in 0..4 {
                let mask = g.uses.iter().map(|u| u[lane]).collect::<Vec<_>>();
                let mut counts = vec![0u32; n];
                let mut combined = vec![0u64; n];
                let mut total = 0u64;
                for (i, inst) in f.insts.iter().enumerate() {
                    for j in op_normal_succs(inst.op, i, n, &f.pc_to_idx)
                        .into_iter()
                        .flatten()
                    {
                        counts[j] += 1;
                        combined[j] |= mask[i];
                        total += 1;
                    }
                }
                let blank = line(&vec![0; n]);
                let answer = format!(
                    "{} {blank} {blank} => {total} {} {}",
                    line(&mask),
                    line(&counts),
                    line(&combined)
                );
                println!("{} {answer}", line(&links));
                println!("{} {answer}", line(g.rows.as_flattened()));
            }
            functions += 1;
        }
    }
    assert_eq!(functions, 113);
}
