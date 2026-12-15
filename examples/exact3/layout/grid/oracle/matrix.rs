// Use the leaf and fixture helpers of the grid solver suite. Compare
// every suspension, the exact refusal, or the published fragment tree.
#![allow(dead_code)]
include!(concat!(env!("GEOMETRY_WORK"), "/fixture.rs"));

fn tracks(seed: usize, n: usize) -> Vec<GridTrackSize> {
    use GridTrackSize::*;
    (0..n)
        .map(|i| match (i * 5 + seed) % 8 {
            0 => Auto,
            1 => MinContent,
            2 => MaxContent,
            3 => Fr(0.5),
            4 => MinMax(Box::new((length(3.), Fr(1.)))),
            5 => FitContent(LengthValue::Px(47.)),
            6 => Length(LengthValue::Percent(0.125)),
            _ => length(19.5),
        })
        .collect()
}

fn compare_job(
    k: bool,
    seed: usize,
    units: u32,
) -> (Vec<(u32, u32)>, Result<CanonicalTree, LayoutRefusal>) {
    let mut style = source(tracks(seed, 1 + seed % 6), tracks(seed / 5, seed / 7 % 4));
    style.grid_container.auto_flow = GridAutoFlow {
        axis: if seed % 2 == 0 {
            GridFlowAxis::Column
        } else {
            GridFlowAxis::Row
        },
        packing: if seed % 4 < 2 {
            GridPacking::Dense
        } else {
            GridPacking::Sparse
        },
    };
    style.gap = [LengthValue::Px(2.5), LengthValue::Px(1.25)];
    style.grid_container.align_items = GridAlignment::Standard(
        [
            AlignSelf::Baseline,
            AlignSelf::LastBaseline,
            AlignSelf::Center,
            AlignSelf::Stretch,
        ][seed / 3 % 4],
    );
    if seed % 7 == 0 {
        style.grid_container.track_limit = Some(3);
    }
    if seed % 11 == 0 {
        style.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
            at: 0,
            tracks: vec![length(37.)],
            fit: seed % 2 == 0,
        });
    }
    if seed % 5 == 1 {
        style.writing.direction = Direction::Rtl;
    }
    if seed % 13 == 2 {
        style.writing.mode = WritingMode::VerticalRl;
    }
    let writing = style.writing;
    let (mut tree, root, children) = fixture(style, [0, 1, 2, 5, 13, 16, 23, 29][seed / 2 % 8]);
    for (i, node) in children.into_iter().enumerate() {
        let mut child = BoxStyle::default();
        child.order = ((seed + i * 7) % 5) as i32 - 2;
        if (i + seed) % 6 == 0 {
            child.margin[3] = LengthValue::Px(-1.25);
        }
        if (i + seed) % 8 == 0 {
            child.writing.mode = WritingMode::VerticalLr;
        }
        match (seed + 3 * i) % 11 {
            0 => child.position = Position::Absolute,
            1 => child.display = Display::None,
            2 => child.grid_item.placement[0] = [GridLine::Line(-2), GridLine::Span(3)],
            3 => child.grid_item.placement[1] = [GridLine::Line(1), GridLine::Line(4)],
            4 => child.grid_item.placement[0] = [GridLine::Auto, GridLine::Span(2)],
            5 => child.size[1] = LengthValue::Px(13.5),
            6 => child.grid_item.align_self = GridAlignment::Safe(AlignSelf::End),
            7 => child.position = Position::Relative,
            _ => {}
        }
        tree.set_style(node, child);
        tree.set_text(node, ["", "a bb", "ccc d e", "longword"][i % 4].into());
    }
    let mut registry = SolverRegistry::new(|_, kind| Ok(Box::new(Leaf(kind.clone()))));
    if k {
        grid_with_geometry::register_grid(&mut registry);
    } else {
        exact_layout_grid::register_grid(&mut registry);
    }
    let mut job = LayoutReleases::default().into_job(1, 1, tree, registry);
    let w = px((59 + seed % 259) as i32);
    let space = ConstraintSpace {
        writing,
        available: [Available::Definite(w), Available::MaxContent],
        percent_basis: [Some(w), None],
        ..Default::default()
    };
    let mut trace = Vec::new();
    if let Err(e) = job.start(root, space, Solver::Grid) {
        return (trace, Err(e));
    }
    loop {
        let mut budget = Budget::new(units);
        let result = job.step(&mut budget);
        trace.push((budget.spent, budget.remaining));
        match result {
            Poll::Yielded => assert!(budget.spent > 0 && trace.len() < 1_000_000, "seed {seed}"),
            Poll::Done(answer) => {
                return (
                    trace,
                    Ok(canonicalize_fragment_tree(job.arena(), answer.root)),
                )
            }
            Poll::Refused(e) => return (trace, Err(e)),
            Poll::NeedsShaping(_) => panic!("unexpected shaping for seed {seed}"),
        }
    }
}

fn main() {
    let (mut passed, mut refused, mut polls) = (0, 0, 0);
    for seed in 0..512 {
        for units in [1, 17, u32::MAX] {
            let r = compare_job(false, seed, units);
            let k = compare_job(true, seed, units);
            assert_eq!(r.0, k.0, "credit seed {seed}, budget {units}");
            assert_eq!(r.1, k.1, "tree or refusal seed {seed}, budget {units}");
            polls += r.0.len();
            if r.1.is_ok() {
                passed += 1;
            } else {
                refused += 1;
            }
        }
    }
    println!("{passed} {refused} {polls}");
}
