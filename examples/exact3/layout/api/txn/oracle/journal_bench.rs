// Run the same release example in the stock and adapted scratch crates.
// Time only repeated turns. Peak RSS covers the entire process.
use exact_layout::*;
use std::{hint::black_box, num::NonZeroU32, time::Instant};

fn main() {
    let mut tree = SimpleTree::default();
    let parent = tree.insert(None, BoxStyle::default());
    let middle = tree.insert(Some(parent), BoxStyle::default());
    let keys: Vec<_> = (0..2048)
        .map(|_| tree.insert(Some(middle), BoxStyle::default()))
        .collect();
    let mut job = LayoutReleases::default().into_job(
        1, 1, tree, SolverRegistry::new(|_, _| unreachable!()),
    );
    let mut start = Instant::now();
    let mut polls = 0;
    let mut spent = 0u64;
    for pass in 0..=32 {
        if pass == 1 {
            start = Instant::now();
            polls = 0;
            spent = 0;
        }
        job.begin_txn();
        for &k in black_box(&keys) {
            job.txn_set_paragraph_limit(k, NonZeroU32::new(pass + 1));
        }
        job.txn_remove_begin(middle);
        while !job.txn_remove_step() {
            polls += 1;
        }
        polls += 1;
        let replacement = job.txn_insert(Some(parent), BoxStyle::default());
        assert_eq!(replacement.index, middle.index);
        loop {
            let mut b = Budget::new(2);
            let result = job.rollback_txn(&mut b);
            spent += u64::from(b.spent);
            polls += 1;
            if result.is_some() { break; }
        }
        assert_eq!(job.tree().children(parent), &[middle]);
        assert_eq!(job.tree().children(middle), keys);
        for &k in &keys {
            assert_eq!(job.tree().parent(k), Some(middle));
            assert_eq!(job.tree().paragraph_limit(k), None);
        }
    }
    println!("{} {polls} {spent}", start.elapsed().as_nanos());
}
