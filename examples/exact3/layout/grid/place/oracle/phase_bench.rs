// Compare the same StepContext, real child walk and published results
// with and without the native placement adapter.
#![allow(dead_code, unused_imports)]
extern crate alloc;
use exact_layout::*;
use std::hint::black_box;
use std::time::Instant;

mod reference {
    include!(concat!(env!("GRID_REF"), "/src/placement.rs"));
}

mod candidate {
    include!("adapter/placement.rs");
    include!("adapter/occupancy.rs");
}

fn fixture() -> (SimpleTree, NodeKey) {
    use GridLine::*;
    let mut tree = SimpleTree::default();
    let node = tree.insert(
        None,
        BoxStyle {
            display: Display::Grid,
            ..Default::default()
        },
    );
    for i in 0..48 {
        let mut style = BoxStyle::default();
        style.order = (i % 7) - 3;
        style.grid_item.placement = match i % 5 {
            0 => [[Line(1 + i % 5), Span(1)], [Line(1 + i % 8), Span(2)]],
            1 => [[Auto, Auto], [Line(3), Span(2)]],
            2 => [[Line(-3), Span(2)], [Auto, Auto]],
            _ => [[Span(3), Auto], [Auto, Auto]],
        };
        if i % 13 == 0 {
            style.position = Position::Absolute;
        }
        tree.insert(Some(node), style);
    }
    (tree, node)
}

fn mix(sum: &mut u64, x: u64) {
    *sum = sum.wrapping_mul(0x100000001b3).wrapping_add(x);
}

macro_rules! enable {
    (reference, $p:ident) => {
        $p.coverage = core::array::from_fn(|_| Some(Default::default()))
    };
    (candidate, $p:ident) => {
        $p.repeat_flags = 12
    };
}

macro_rules! lookup {
    (reference, $p:ident, $axis:ident, $line:ident) => {
        $p.coverage[$axis].as_ref().unwrap().get(&$line).copied()
    };
    (candidate, $p:ident, $axis:ident, $line:ident) => {
        $p.covered_line($axis, $line)
    };
}

macro_rules! workload {
    ($module:ident,$ctx:expr,$flow:expr,$sum:expr) => {{
        let ctx = $ctx;
        let mut p =
            $module::Placement::new([12, 12], $flow, BoxChildren::measured(ctx.node), 48, None)
                .unwrap();
        enable!($module, p);
        let mut steps = 1;
        while !p.step(ctx).unwrap() {
            steps += 1;
        }
        mix($sum, steps);
        for axis in 0..2 {
            mix($sum, p.first[axis] as u64);
            mix($sum, p.end[axis] as u64);
            for item in &p.items {
                let range = item.range(axis, p.first[axis]);
                mix($sum, item.node.index as u64);
                mix($sum, range.start as u64);
                mix($sum, range.end as u64);
            }
            for line in p.first[axis]..=p.end[axis] {
                if let Some(delta) = lookup!($module, p, axis, line) {
                    mix($sum, line as u64);
                    mix($sum, delta as u64);
                }
            }
        }
        for node in &p.out_of_flow {
            mix($sum, node.index as u64);
        }
        p.retire(ctx.arena);
    }};
}

fn sample(tree: &SimpleTree, node: NodeKey, k: bool, iterations: u32) -> (u128, u64) {
    let mut hash = 0;
    let start = Instant::now();
    for i in 0..iterations {
        let arena = FragmentArena::default();
        let ctx = StepContext {
            prior: None,
            tree: black_box(tree),
            arena: &arena,
            node,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let mut flow = GridAutoFlow::default();
        if i & 1 != 0 {
            flow.axis = GridFlowAxis::Column;
        }
        if i & 2 != 0 {
            flow.packing = GridPacking::Dense;
        }
        if k {
            workload!(candidate, &ctx, flow, &mut hash);
        } else {
            workload!(reference, &ctx, flow, &mut hash);
        }
    }
    (start.elapsed().as_nanos(), black_box(hash))
}

mod phase_stress;

fn main() {
    if std::env::args().nth(1).as_deref() == Some("stress") {
        phase_stress::exercise();
        return;
    }
    let (tree, root) = fixture();
    let iterations = 512;
    let run = |k| sample(&tree, root, k, iterations);
    if let Some(arm) = std::env::args().nth(2) {
        println!("{}", run(arm == "k").1);
        return;
    }
    let hash = run(false).1;
    assert_eq!(hash, run(true).1);
    println!("pair,first,iterations,rust_ns,k_ns,rust_control_ns,checksum");
    for pair in 1..=15 {
        let k_first = pair % 2 == 0;
        let a = run(k_first);
        let b = run(!k_first);
        let c = run(false);
        for r in [a, b, c] {
            assert_eq!(r.1, hash);
        }
        let (r, k, arm) = if k_first {
            (b.0, a.0, "k")
        } else {
            (a.0, b.0, "rust")
        };
        println!("{pair},{arm},{iterations},{r},{k},{},{hash}", c.0);
    }
}
