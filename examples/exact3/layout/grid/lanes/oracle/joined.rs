// The scratch file contains the fixture functions above the first stock test.
include!(concat!(env!("GEOMETRY_WORK"), "/lane_fixture.rs"));

fn solve(
    k: bool,
    seed: usize,
    budget: u32,
) -> (CanonicalTree, LayoutSize, Vec<(LayoutPoint, LayoutSize)>) {
    let mut tree = SimpleTree::default();
    let mut container = lanes_container(vec![fr(1.); 4], 3., 2.);
    container.grid_container.flow_tolerance = match seed % 3 {
        0 => GridFlowTolerance::Infinite,
        1 => GridFlowTolerance::Normal,
        _ => GridFlowTolerance::Length(LengthValue::Px(0.)),
    };
    let root = tree.insert(None, container);
    for i in 0..16 {
        let mut style = lane_box((7 + (seed * 3 + i * 19) % 89) as f32);
        if i % 5 == 2 {
            style.grid_item.placement[0] = [GridLine::Span(2), GridLine::Auto];
        }
        if i == 10 {
            style.grid_item.placement[0] = [GridLine::Line(-3), GridLine::Span(2)];
        }
        tree.insert(Some(root), style);
    }
    let mut registry = SolverRegistry::new(|_, kind| Ok(Box::new(TestLeaf(kind.clone()))));
    if k {
        grid_with_geometry::register_grid(&mut registry);
    } else {
        exact_layout_grid::register_grid(&mut registry);
    }
    solve_once(tree, root, 410., None, budget, registry)
}

fn timed(k: bool, budget: u32) -> (u128, u64) {
    let mut hash = 0u64;
    let start = std::time::Instant::now();
    for i in 0..128 {
        let (canon, size, children) = solve(k, i, budget);
        std::hint::black_box(canon);
        hash = hash.wrapping_mul(31).wrapping_add(size.height.raw() as u64);
        for (p, s) in children {
            for value in [p.x, p.y, s.width, s.height] {
                hash = hash.wrapping_mul(31).wrapping_add(value.raw() as u64);
            }
        }
    }
    (start.elapsed().as_nanos(), hash)
}

fn main() {
    let budget = match std::env::args().nth(1).as_deref() {
        Some("compare") => {
            let mut passed = 0;
            for seed in 0..512 {
                for budget in [1, u32::MAX] {
                    assert_eq!(
                        mixed(false, seed, budget),
                        mixed(true, seed, budget),
                        "mixed seed {seed} budget {budget}"
                    );
                    passed += 1;
                }
            }
            println!("{passed}");
            return;
        }
        Some("lane-resume") => 1,
        Some("lane-cold") => u32::MAX,
        _ => unreachable!(),
    };
    if let Some(arm) = std::env::args().nth(2) {
        if arm == "sample-k" {
            let checksum = timed(true, budget).1;
            let mut nanos = 0;
            for _ in 0..5 {
                let (elapsed, answer) = timed(true, budget);
                assert_eq!(answer, checksum);
                nanos += elapsed;
            }
            println!("{nanos} {checksum}");
            return;
        }
        println!("{}", timed(arm == "k", budget).1);
        return;
    }
    for i in 0..128 {
        assert_eq!(
            solve(false, i, budget),
            solve(true, i, budget),
            "seed {i} budget {budget}"
        );
    }
    println!("pair,first,iterations,rust_ns,k_ns,rust_control_ns,checksum");
    for pair in 1..=15 {
        let k_first = pair % 2 == 0;
        let a = timed(k_first, budget);
        let b = timed(!k_first, budget);
        let control = timed(false, budget);
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, control.1);
        let (r, k, first) = if k_first { (b, a, "k") } else { (a, b, "rust") };
        println!("{pair},{first},128,{},{},{},{}", r.0, k.0, control.0, r.1);
    }
}

fn mixed(
    k: bool,
    seed: usize,
    budget: u32,
) -> (CanonicalTree, LayoutSize, Vec<(LayoutPoint, LayoutSize)>) {
    let axis = seed % 2;
    let n = [1, 2, 5, 63, 64, 65][(seed / 2) % 6];
    let tracks = (0..n)
        .map(|t| match (seed / 12) % 3 {
            0 => len(6. + (t % 3) as f32),
            1 => fr((1 + t % 3) as f32),
            _ => GridTrackSize::Auto,
        })
        .collect();
    let mut tree = SimpleTree::default();
    let mut s = lanes_container(vec![], (seed % 5) as f32, (seed % 7) as f32);
    if axis == 1 {
        s.size[1] = LengthValue::Px(510.);
        s.grid.rows = tracks;
    } else {
        s.grid.columns = tracks;
    }
    if seed % 11 == 2 {
        s.writing.direction = Direction::Rtl;
    }
    s.grid_container.flow_tolerance = match (seed / 36) % 3 {
        0 => GridFlowTolerance::Infinite,
        1 => GridFlowTolerance::Normal,
        _ => GridFlowTolerance::Length(LengthValue::Px(1.5)),
    };
    let root = tree.insert(None, s);
    for i in 0..[0, 1, 5, 31, 32, 33, 65][(seed / 7) % 7] {
        let mut child = BoxStyle::default();
        child.size[1 - axis] = LengthValue::Px((3 + (i * 31 + seed) % 91) as f32);
        if seed % 5 == 0 {
            child.order = ((i * 17) % 7) as i32 - 3;
        }
        if seed % 7 == 0 {
            child.margin[0] = LengthValue::Px(-2.);
        }
        match (i + seed) % 13 {
            0 => child.grid_item.placement[axis] = [GridLine::Span(3), GridLine::Line(-1)],
            1 => child.grid_item.placement[axis] = [GridLine::Auto, GridLine::Span(2)],
            2 => child.grid_item.placement[axis] = [GridLine::Line(3), GridLine::Line(1)],
            3 => child.grid_item.placement[axis] = [GridLine::Line(-2), GridLine::Span(42)],
            4 if seed % 3 == 0 => child.display = Display::None,
            5 if seed % 3 == 0 => {
                child.position = Position::Absolute;
                child.inset[3] = LengthValue::Px(-2.);
            }
            6 if seed % 3 == 1 => {
                child.position = Position::Relative;
                child.inset[0] = LengthValue::Px(4.);
            }
            _ => {}
        }
        let node = tree.insert(Some(root), child);
        tree.set_text(node, "abcdefgh".into());
    }
    let mut registry = SolverRegistry::new(|_, kind| Ok(Box::new(TestLeaf(kind.clone()))));
    if k {
        grid_with_geometry::register_grid(&mut registry);
    } else {
        exact_layout_grid::register_grid(&mut registry);
    }
    solve_once(
        tree,
        root,
        514.,
        (axis == 1).then_some(510.),
        budget,
        registry,
    )
}
