// Exercise the registry and walk used by contract/cli/src/bake/layout.rs.
use exact_layout::*;
use std::rc::Rc;
fn points(v: f64) -> LayoutUnit {
    LayoutUnit::saturating_from_f64(v, Rounding::NearestAway).unwrap()
}
fn walk(arena: &FragmentArena, id: FragmentId, x: f32, y: f32) {
    let f = arena.get(id);
    println!("{} {} {} {} {} {}", f.node.index, f.node.generation,
        x.to_bits(), y.to_bits(), (f.size.width.to_f64() as f32).to_bits(),
        (f.size.height.to_f64() as f32).to_bits());
    for e in f.children.iter() {
        walk(arena, e.fragment, x + e.offset.x.to_f64() as f32, y + e.offset.y.to_f64() as f32);
    }
}
fn main() {
    for (display, solver) in [(Display::Block, Solver::Block), (Display::Flex, Solver::Flex), (Display::Grid, Solver::Grid)] {
        let mut tree=SimpleTree::default();
        let root=tree.insert(None, BoxStyle {display, ..Default::default()});
        for (w,h) in [(13.5, 6.25), (9., 12.75)] {
            let child=tree.insert(Some(root), BoxStyle {display: Display::Block,
                leaf_sizing: LeafSizing::Replaced {ratio_from_host: true}, ..Default::default()});
            tree.set_measured_leaf(child, tree.epoch(child),
                Some(Rc::new(LeafMetrics { baseline: Some(points(h)), ..LeafMetrics::fixed([points(w),points(h)]) }))).unwrap();
        }
        let mut r=SolverRegistry::new(exact_layout_block::block_factory_with_measured_leaves);
        r.flex=exact_layout_flex::measured_flex_factory;
        exact_layout_grid::register_grid(&mut r);
        r.register_measured_leaves();
        let mut job=LayoutReleases::default().into_job(1,1,tree,r);
        let space=ConstraintSpace::root([Available::Definite(points(180.)), Available::MaxContent], EnvRevision(1));
        job.start(root,space,solver).unwrap();
        loop {
            match job.step(&mut Budget::new(100_000)) {
                Poll::Done(a)=>{walk(job.arena(),a.root,0.,0.);break;}
                Poll::Yielded=>(),
                Poll::Refused(e)=>panic!("{e:?}"),
                Poll::NeedsShaping(_)=>panic!("unexpected shaping for a fixed leaf"),
            }
        }
    }
}
