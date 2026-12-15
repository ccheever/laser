#![forbid(unsafe_code)]
mod common;
use exact_layout::*;
fn main() {
    let mut program = txn_k::la_txn_product_program(PRODUCT).unwrap();
    let mut registry: Option<SolverRegistry> = None;
    let mut tree: Option<(SimpleTree,NodeKey)> = None;
    loop {
        let op = program & 255;
        program >>= 8;
        match op {
            1 => registry = Some(common::registry()),
            3 => {
                let mut t = SimpleTree::default();
                let root = t.insert(None, BoxStyle::default());
                tree = Some((t, root));
            }
            // begin seed
            4 => {
                let (_,root) = tree.as_ref().unwrap();
                let mut extra = [0;3];
                assert!(txn_k::la_txn_seed_lookup(root.index,root.generation,
                    std::env::args().count().try_into().unwrap(),&mut extra).unwrap());
                if extra[0]!=0 {
                    let metrics = LeafMetrics::fixed([LayoutUnit::from_raw(extra[1] as i32),
                                                      LayoutUnit::from_raw(extra[2] as i32)]);
                    let source: std::rc::Rc<dyn MeasureLeaf> = std::rc::Rc::new(metrics);
                    println!("{:?}", source.measure([None;2]).map(|m|m.size));
                }
            }
            // end seed
            // begin measured
            2 => registry.as_mut().unwrap().register_measured_leaves(),
            5 => {
                let (t,root) = tree.as_mut().unwrap();
                let size = txn_k::la_txn_product_metrics().unwrap();
                let metrics = LeafMetrics::fixed([LayoutUnit::from_raw((size>>32) as i32),
                                                  LayoutUnit::from_raw(size as i32)]);
                t.set_measured_leaf(*root,t.epoch(*root),Some(std::rc::Rc::new(metrics))).unwrap();
            }
            // end measured
            6 => {
                let (t, root) = tree.take().unwrap();
                return common::run(t, root, registry.take().unwrap());
            }
            _ => unreachable!(),
        }
    }
}
