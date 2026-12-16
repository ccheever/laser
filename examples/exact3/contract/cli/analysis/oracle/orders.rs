// Project the inputs of the private Rust passes to IDs, keeping their
// ordering expressions verbatim in the include files.
use std::collections::{BTreeMap, BTreeSet};
struct View {
    tag: usize,
    package: usize,
}
struct Sources {
    views: BTreeMap<usize, View>,
    linked_locals: BTreeSet<usize>,
}
struct Warning {
    id: &'static str,
    key: usize,
    rank: u8,
}
fn warning_rank(w: &Warning) -> u8 {
    w.rank
}

fn main() {
    let mut seed = 191u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 39) as usize
    };
    for i in 0..12 {
        let n = next() % 12;
        let m = next() % 12;
        let views: Vec<_> = (0..n).map(|tag| View { tag, package: tag }).collect();
        let sources = Sources {
            views: (n..n + m)
                .map(|tag| (tag, View { tag, package: tag }))
                .collect(),
            linked_locals: (n..n + m).filter(|_| next() % 2 == 1).collect(),
        };
        let placed: BTreeSet<_> = (0..n + m).filter(|_| next() % 2 == 1).collect();
        let declared: Vec<_> = (0..n).map(|j| u8::from(placed.contains(&j))).collect();
        let graph: Vec<_> = (n..n + m)
            .map(|j| {
                u8::from(placed.contains(&j)) | u8::from(sources.linked_locals.contains(&j)) << 1
            })
            .collect();
        let mut order = vec![];
        include!("view_order.rs");
        println!("lowered\t{i}\t{declared:?}\t{graph:?}\t{order:?}");
        let mut warnings: Vec<_> = (0..m)
            .map(|key| Warning {
                id: "other",
                key,
                rank: (next() % 4) as u8,
            })
            .collect();
        let ranks: Vec<_> = warnings.iter().map(warning_rank).collect();
        include!("rank_order.rs");
        let permutation: Vec<_> = warnings.iter().map(|w| w.key).collect();
        println!("build_advice\t{i}\t{ranks:?}\t{permutation:?}");
        let first = next() % (n + 1);
        let warning = |key, tag| Warning {
            key,
            id: if tag == 0 {
                "other"
            } else {
                "lower-termination-bound"
            },
            rank: 0,
        };
        let mut out: Vec<_> = declared
            .iter()
            .enumerate()
            .map(|(j, &tag)| warning(j, tag))
            .collect();
        let mapped: Vec<_> = graph
            .iter()
            .enumerate()
            .map(|(j, &tag)| warning(n + j, tag))
            .collect();
        let termination = |w: &Warning| w.id == "lower-termination-bound";
        include!("retry_order.rs");
        let gather: Vec<_> = out.iter().map(|w| w.key).collect();
        println!("placement\t{i}\t{first}\t{declared:?}\t{graph:?}\t{gather:?}");
    }
}
