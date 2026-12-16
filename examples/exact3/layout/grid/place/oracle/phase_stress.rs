// Exercise the adapter on both API child iterators. Keep the original
// Placement alive alongside K so that we can compare at every charge.
use super::*;

fn run(seed: u32, cases: u32) {
    use GridLine::*;
    let mut state = seed;
    let mut choose = |n: u32| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) % n
    };
    let (mut completed, mut refused, mut steps) = (0, 0, 0u64);
    for id in 0..cases {
        let mut tree = SimpleTree::default();
        let node = tree.insert(
            None,
            BoxStyle {
                display: Display::Grid,
                ..Default::default()
            },
        );
        let count = choose(49);
        let mut parent = node;
        for index in 0..count {
            let mut style = BoxStyle::default();
            style.order = if id % 7 == 0 {
                0
            } else {
                choose(15) as i32 - 7
            };
            if index % 11 == 0 {
                parent = node;
            }
            if index % 11 == 1 && id % 3 == 1 {
                style.display = Display::Contents;
                parent = tree.insert(Some(node), style);
                continue;
            }
            match choose(16) {
                0 => style.display = Display::None,
                1 => style.position = Position::Fixed,
                2 => style.position = Position::Absolute,
                _ => {}
            }
            for pair in &mut style.grid_item.placement {
                let a = Line(choose(30) as i32 - 16);
                let b = Line(choose(30) as i32 - 16);
                let s = Span(choose(8));
                *pair = match choose(11) {
                    0 => [a, b],
                    1 => [a, Auto],
                    2 => [Auto, b],
                    3 => [s, b],
                    4 => [a, s],
                    5 => [s, Auto],
                    6 => [Auto, s],
                    7 => [s, Span(2)],
                    _ => [Auto, Auto],
                };
            }
            tree.insert(Some(parent), style);
        }
        let mut flow = GridAutoFlow::default();
        if id & 1 != 0 {
            flow.axis = GridFlowAxis::Column;
        }
        if id & 2 != 0 {
            flow.packing = GridPacking::Dense;
        }
        let explicit = [choose(20) as usize, choose(20) as usize];
        let limit = if id % 5 == 0 { Some(choose(40)) } else { None };
        let walk = || {
            if id & 4 != 0 {
                BoxChildren::new(node)
            } else {
                BoxChildren::measured(node)
            }
        };
        let a = reference::Placement::new(explicit, flow, walk(), count as usize, limit);
        let b = candidate::Placement::new(explicit, flow, walk(), count as usize, limit);
        let (mut a, mut b) = match (a, b) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(left), Err(right)) => {
                assert_eq!(left, right, "constructor case {id}");
                refused += 1;
                continue;
            }
            _ => panic!("construction mismatch in case {id}"),
        };
        let arena = FragmentArena::default();
        let ctx = StepContext {
            prior: None,
            tree: &tree,
            arena: &arena,
            node,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        a.coverage = core::array::from_fn(|axis| (id & (8 << axis) != 0).then(Default::default));
        b.repeat_flags = (id >> 1) & 12;
        loop {
            let left = a.step(&ctx);
            let right = b.step(&ctx);
            steps += 1;
            assert_eq!(left, right, "case {id} step {steps}");
            assert_eq!(
                (a.first, a.end),
                (b.first, b.end),
                "bounds in case {id} step {steps}"
            );
            match left {
                Ok(false) => continue,
                Err(_) => refused += 1,
                Ok(true) => {
                    for axis in 0..2 {
                        let map = a.coverage[axis].as_ref();
                        for line in a.first[axis] - 1..=a.end[axis] + 1 {
                            let expected = map.and_then(|m| m.get(&line)).copied();
                            assert_eq!(
                                b.covered_line(axis, line),
                                expected,
                                "coverage mismatch at {axis}/{line}"
                            );
                        }
                    }
                    assert_eq!(a.out_of_flow, b.out_of_flow, "positioned keys in case {id}");
                    assert_eq!(a.items.len(), b.items.len(), "item count in case {id}");
                    for (x, y) in a.items.iter().zip(&b.items) {
                        assert_eq!(x.node, y.node, "order in case {id}");
                        for axis in 0..2 {
                            assert_eq!(
                                x.range(axis, a.first[axis]),
                                y.range(axis, b.first[axis]),
                                "range in case {id}"
                            );
                        }
                    }
                    completed += 1;
                }
            }
            break;
        }
        a.retire(&arena);
        b.retire(&arena);
    }
    assert_eq!(completed + refused, cases);
    println!("{completed} {refused} {steps}");
}

pub fn exercise() {
    run(0xa138_47b9, 4096);
}
