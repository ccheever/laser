// Both versions use the same Rust registry and tree API, with one budget
// unit per poll. Time includes frame creation and destruction.
use exact_layout::*;
use std::hint::black_box;
#[path = "adapter/lib.rs"]
#[allow(dead_code)]
mod bridge;
fn main() {
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, BoxStyle::default());
    for _ in 0..64 {
        tree.insert(
            Some(root),
            BoxStyle {
                display: Display::Block,
                ..Default::default()
            },
        );
    }
    let arena = FragmentArena::default();
    let mut ctx = StepContext {
        prior: None,
        tree: &tree,
        arena: &arena,
        node: root,
        key: None,
        child: None,
        child_proof: None,
        provisional: None,
        shaping: &[],
        inline_cache: None,
    };
    let mut registry = SolverRegistry::new(exact_layout_block::block_factory);
    match std::env::args().nth(1).as_deref() {
        Some("rust") => exact_layout_columns::register_columns(&mut registry),
        Some("k") => bridge::register_columns(&mut registry),
        _ => panic!(),
    }
    let q = QuestionKind::Intrinsic(Default::default());
    let start = std::time::Instant::now();
    let mut steps = 0;
    for _ in 0..40000 {
        let mut frame = black_box(registry.columns)(root, &q).unwrap();
        loop {
            let mut b = Budget::new(1);
            let step = black_box(frame.step(&mut ctx, &mut b));
            steps += b.spent;
            match step {
                FrameStep::Continue => (),
                FrameStep::Ask(q) if q.solver == Solver::Block => break,
                _ => panic!(),
            }
        }
    }
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(steps, 40000 * 64);
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let rss = status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    println!("{elapsed} {rss} {steps}");
}
