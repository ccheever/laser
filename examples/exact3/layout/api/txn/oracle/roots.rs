use exact_layout::*;
#[path="common.rs"]
mod common;
fn main() {
    for n in [0,1,2,3,7,8,31,32,33,65] {
        let mut tree=SimpleTree::default();
        let mut keys=Vec::new();
        for _ in 0..n {keys.push(tree.insert(None,BoxStyle::default()));}
        let mut state=0x9e3779b9u32;
        for j in 1..n {
            state=state.wrapping_mul(1664525).wrapping_add(1013904223);
            keys.swap(j,state as usize%(j+1));
        }
        let mut roots: Vec<_>=keys.iter().map(|&k|(k,ConstraintSpace::default(),Solver::Block)).collect();
        if n>2 {roots.push(roots[0].clone());}
        let mut job=LayoutReleases::default().into_job(1,1,tree,common::registry());
        for repeat in 0..2 {
            job.begin_txn();
            let slices=LayoutCheckpoints::default();
            let mut task=job.txn_revalidate_roots(&roots,&slices);
            let mut budget=Budget::new(65535);
            let result=slices.run_to_completion(task.as_mut(),&mut budget).unwrap();
            drop(task);
            print!("{n} {repeat} {} {} {} {} {} {} {}",result.full_roots,result.short_circuits,
                result.nodes_revalidated,result.spent,result.child_questions,budget.spent,roots.len());
            for (key,_,_) in &roots { print!(" {}",key.index); }
            for (key,full,_) in result.receipts {assert!(full);print!(" {}",key.index);}
            println!();
            while !job.commit_txn(&mut Budget::new(1)) {}
        }
    }
}
