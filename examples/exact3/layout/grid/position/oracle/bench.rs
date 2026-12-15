use std::time::Instant;
include!(concat!(env!("GEOMETRY_WORK"), "/fixture.rs"));

fn sample(k: bool, n: usize) -> (u128, u64) {
    let mut total = 0u64;
    let mut elapsed = 0;
    for i in 0..n {
        let mut style = source(vec![length(42.); 4], vec![length(31.); 4]);
        style.position = Position::Relative;
        style.size = [LengthValue::Px(184.), LengthValue::Px(138.)];
        style.gap = [LengthValue::Px(4.); 2];
        if i % 2 == 1 {
            style.writing.direction = Direction::Rtl;
        }
        let mut tree = SimpleTree::default();
        let root = tree.insert(None, style);
        for j in 0..16 {
            let mut cs = BoxStyle {
                position: Position::Absolute,
                size: [LengthValue::Percent(0.5), LengthValue::Px(13.)],
                inset: [LengthValue::Px((j % 4) as f32); 4],
                ..Default::default()
            };
            if j % 2 == 1 {
                cs.inset[1] = LengthValue::Auto;
            }
            if j % 3 == 1 {
                cs.inset[0] = LengthValue::Auto;
                cs.inset[2] = LengthValue::Auto;
            }
            if j % 5 == 1 {
                cs.margin[3] = LengthValue::Auto;
            }
            cs.grid_item.justify_self = GridAlignment::Standard(
                [AlignSelf::Center, AlignSelf::End, AlignSelf::Normal][(i + j) % 3],
            );
            cs.grid_item.placement = [
                [GridLine::Line(1 + (j % 4) as i32), GridLine::Span(1)],
                [GridLine::Line(1 + (j / 4) as i32), GridLine::Span(1)],
            ];
            tree.insert(Some(root), cs);
        }
        let mut registry = SolverRegistry::new(|_, kind| Ok(Box::new(Leaf(kind.clone()))));
        if k {
            grid_with_geometry::register_grid(&mut registry);
        } else {
            exact_layout_grid::register_grid(&mut registry);
        }
        let mut job = LayoutReleases::default().into_job(1, 1, tree, registry);
        let start = Instant::now();
        let (id, credit, steps) = run(&mut job, root, 16);
        elapsed += start.elapsed().as_nanos();
        total = total.wrapping_add(credit).wrapping_add(steps as u64);
        let rects = geometry(&job, id);
        assert_eq!(rects.len(), 16);
        for (p, s) in rects {
            for x in [p.x, p.y, s.width, s.height] {
                total = total.wrapping_mul(31).wrapping_add(x.raw() as u64);
            }
        }
    }
    (elapsed, total)
}

fn main() {
    let iterations = 128;
    let run = |k| sample(k, iterations);
    if let Some(arm) = std::env::args().nth(2) {
        println!("{}", run(arm == "k").1);
        return;
    }
    assert_eq!(run(false).1, run(true).1);
    println!("pair,first,iterations,rust_ns,k_ns,rust_control_ns,checksum");
    for pair in 1..=15 {
        let k_first = pair % 2 == 0;
        let a = run(k_first);
        let b = run(!k_first);
        let control = run(false);
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, control.1);
        let (r, k, order) = if k_first { (b, a, "k") } else { (a, b, "rust") };
        println!(
            "{pair},{order},{iterations},{},{},{},{}",
            r.0, k.0, control.0, r.1
        );
    }
}
