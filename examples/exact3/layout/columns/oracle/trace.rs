use exact_layout::*;
use exact_layout_columns::columns_factory;

fn admission(count: u32, restart: bool, span: Option<u32>, credit: u32) {
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, BoxStyle::default());
    for i in 0..count {
        let mut style = BoxStyle {
            display: Display::Block,
            ..Default::default()
        };
        style.column_style_mut().spans_all = span == Some(i);
        tree.insert(Some(root), style);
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
    let frame = || columns_factory(root, &QuestionKind::Intrinsic(Default::default())).unwrap();
    let mut probe = frame();
    let mut at = 0;
    for i in 0..count + 3 {
        if i == 1 && restart {
            probe = frame();
            at = 0;
        }
        let units = if i == 0 { credit } else { 1 };
        let mut b = Budget::new(units);
        let tag = match probe.step(&mut ctx, &mut b) {
            FrameStep::Continue => 0,
            FrameStep::Ask(q) if q.solver == Solver::Block => 1,
            FrameStep::Refuse(LayoutRefusal::UnsupportedFragmentation(
                "intrinsic size of a column spanner",
            )) => 2,
            _ => panic!("unexpected admission"),
        };
        println!(
            "{at} {count} {} {units} {tag} {} {}",
            if span == Some(at) { 9 } else { 8 },
            b.remaining,
            b.spent
        );
        at += b.spent;
        if tag != 0 {
            return;
        }
    }
    panic!("failed to terminate")
}

fn main() {
    for count in [8, 64] {
        for restart in [false, true] {
            admission(count, restart, None, 1);
        }
    }
    admission(0, false, None, 0);
    let mut seed = 1349u32;
    for count in 1..13 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        admission(count, false, Some(seed % count), 0);
    }
}
