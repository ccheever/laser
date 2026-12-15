// Link the stock crate directly, without the instrumentation used for private state.
use exact_layout::*;
fn main() {
    let job=LayoutReleases::default().into_job(u64::MAX,22,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
    assert!(job.accepted_child_layout(NodeKey::default()).is_none());
    print!("{}",job.state_text());
}
