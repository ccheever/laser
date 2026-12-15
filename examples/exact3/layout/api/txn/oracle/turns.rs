use exact_layout::*;

fn main() {
    let mut seed = 0x9182_7364u32;
    let mut lengths = vec![0, 1, 2, 29, 30, 31, 32, 33, 62, 63, 64, 65, 127, 128];
    for _ in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        lengths.push(seed % 180);
    }
    for commit in [false, true] {
        for &count in &lengths {
            let mut tree = SimpleTree::default();
            let root = tree.insert(None, BoxStyle::default());
            let parent = tree.insert(Some(root), BoxStyle::default());
            let child = tree.insert(Some(parent), BoxStyle::default());
            let mut job = LayoutReleases::default().into_job(1, 1, tree,
                SolverRegistry::new(|_, _| unreachable!()));
            let parent_epoch = job.tree().epoch(parent);
            job.begin_txn();
            for i in 0..count {
                let limit = std::num::NonZeroU32::new(i+2);
                job.txn_set_paragraph_limit(child, limit);
                job.txn_set_paragraph_limit(child, limit);
            }
            assert_eq!(job.tree().epoch(parent), parent_epoch);
            for units in [0, 1, 2, 1, 64] {
                let mut budget = Budget::new(units);
                let result = if commit {
                    job.commit_txn(&mut budget).then_some(0)
                } else { job.rollback_txn(&mut budget) };
                println!("{} {count} {units} {} {} {} {}", commit as u8, budget.spent,
                    budget.remaining, result.map_or(-1, |n|n as i64),
                    job.tree().paragraph_limit(child).map_or(0, |n|n.get()));
                if result.is_some() { break; }
            }
        }
    }
}
