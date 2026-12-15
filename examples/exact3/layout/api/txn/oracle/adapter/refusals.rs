#[path="common/mod.rs"]
mod common;
use exact_layout::*;

struct Refuse;
impl SolverFrame for Refuse {
    fn step(&mut self,_:&mut StepContext<'_>,_:&mut Budget)->FrameStep {
        FrameStep::Refuse(LayoutRefusal::UnsupportedSpace)
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    for case in 0..3 {
        let error=std::panic::catch_unwind(|| {
            let mut tree=SimpleTree::default();
            let mut root=tree.insert(None,BoxStyle::default());
            if case==0 {root.generation+=1;}
            let registry=if case==1 {
                SolverRegistry::new(|_,_|Err(LayoutRefusal::UnlinkedSolver("fixture")))
            } else {
                SolverRegistry::new(|_,_|Ok(Box::new(Refuse)))
            };
            common::run(tree,root,registry);
        }).unwrap_err();
        let text=error.downcast_ref::<&str>().copied()
            .or_else(||error.downcast_ref::<String>().map(String::as_str)).unwrap();
        println!("{case} {text}");
    }
}
