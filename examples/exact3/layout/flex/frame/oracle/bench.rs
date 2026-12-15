use exact_layout::*;
use exact_layout_flex::*;
use std::hint::black_box;

fn main(){
    let mut tree=SimpleTree::default();
    let node=tree.insert(None,BoxStyle{display:Display::Flex,..Default::default()});
    let q=[QuestionKind::Measure(ConstraintSpace::default()),
           QuestionKind::Layout(ConstraintSpace::default()),
           QuestionKind::Intrinsic(IntrinsicInput{epoch:tree.epoch(node),..Default::default()})];
    let factories:[SolverFactory;5]=[flex_factory,measured_flex_factory,row_factory,
        measured_row_factory,general_flex_factory];
    let mut hash=0u64;
    for factory in factories{
        let mut frame=black_box(factory)(node,&q[0]).unwrap();
        for j in 0..24_000{
            let pooled=frame.prepare_for_pool();
            let reused=frame.recycle(node,black_box(&q[j%3]));
            let fast=frame.allows_cold_inline_dispatch();
            hash=hash.wrapping_mul(41).wrapping_add((pooled as u64)*4+(reused as u64)*2+fast as u64);
        }
    }
    if std::env::args().nth(1).as_deref()==Some("check"){println!("{hash}");}
    black_box(hash);
}
