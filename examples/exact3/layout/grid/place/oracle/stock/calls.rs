// Exercise the same forwarding methods as the solver, including refusals
// with more than one possible cause. All expectations come from the pin.
#![allow(dead_code, unused_imports)]
extern crate alloc;
use exact_layout::*;
use std::collections::BTreeMap;

mod style {
    include!(concat!(env!("GRID_REF"), "/src/style.rs"));
}
mod tracks {
    include!(concat!(env!("GRID_REF"), "/src/tracks.rs"));
}
mod geometry {
    include!(concat!(env!("GRID_REF"), "/src/geometry.rs"));
}
use geometry::BoxGeometry;
use placement::MAX_GRID_TRACKS;
use style::{as_self, resolve_alignment, ContentAlign};

mod placement {
    include!(concat!(env!("GRID_REF"), "/src/placement.rs"));
    pub fn extent(
        first: i64,
        end: i64,
        start: i64,
        span: i64,
        max: usize,
    ) -> Result<i64, LayoutRefusal> {
        extent_after(first, end, start, span, max)
    }
    pub fn pair(input: [GridLine; 2], explicit: i64) -> (Option<i64>, i64) {
        placement(input, explicit)
    }
}
mod repeat {
    include!(concat!(env!("GRID_REF"), "/src/repeat.rs"));
}
mod candidate {
    include!("../adapter/placement.rs");
    include!("../adapter/occupancy.rs");
    pub fn retired(p: &Placement) -> bool {
        p.occupied.session.is_none()
    }
    pub fn probe_batch() {
        let mut p = Placement::new(
            [65, 1],
            Default::default(),
            BoxChildren::new(NodeKey::default()),
            0,
            None,
        )
        .unwrap();
        p.group = 2;
        for i in 0..65 {
            p.occupied.set([i, 0]);
        }
        let item = Item {
            node: NodeKey::default(),
            definite: [None; 2],
            start: [0; 2],
            span: [1; 2],
        };
        let Phase::Probe(c) = p.probe(Candidate::new([0, 0]), item).unwrap() else {
            panic!("expected probe");
        };
        assert_eq!(c.start, [64, 0]);
    }
}
mod plan {
    include!("../adapter/repeat.rs");
}

fn repeats() -> usize {
    use GridTrackSize::Length;
    use LengthValue::Px;
    let calc = CalcTable::default();
    let mut space = ConstraintSpace::default();
    space.fixed[0] = Some((LayoutUnit::from_raw(64 * 105), Definite(true)));
    let kind = QuestionKind::Layout(space);
    let mut cases = 0;
    for (fixed, at, n, invalid) in [
        (2, 1, 2, false),
        (0, 0, 1, false),
        (0, 0, 0, true),
        (4097, 4098, 1, true),
        (4097, 0, 0, true),
        (4097, 0, 1, true),
        (4096, 0, 1, true),
        (4095, 0, 1, true),
        (4095, 4095, 1, false),
        (4095, 4095, 2, true),
        (1, usize::MAX, 1, false),
    ] {
        let mut s = BoxStyle {
            display: Display::Grid,
            ..Default::default()
        };
        s.grid.columns = vec![Length(Px(10.)); fixed];
        s.gap[0] = Px(if invalid { f32::NAN } else { 1. });
        s.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
            at,
            tracks: vec![Length(Px(12.)); n],
            fit: true,
        });
        for axis in [0, 1, 2, usize::MAX] {
            let expected = exact_layout_grid::auto_repeat_count(&s, axis, &kind, &calc);
            let actual = plan::auto_repeat_count(&s, axis, &kind, &calc);
            assert_eq!(expected, actual, "fixed={fixed} at={at} n={n} axis={axis}");
            cases += 1;
        }
        let geo = BoxGeometry::new(&s, &kind, &calc).unwrap();
        let mut a = repeat::RepeatPlan::default();
        let mut b = plan::RepeatPlan::default();
        let r = s.grid_container.auto_repeat[0].as_ref();
        loop {
            let expected = a.step(&s, 0, &geo, &calc);
            assert_eq!(expected, b.step(&s, 0, &geo, &calc));
            match expected {
                Err(_) => break,
                Ok(false) => continue,
                Ok(true) => {
                    let end = a.count(fixed);
                    assert_eq!(end, b.count(fixed));
                    assert_eq!(a.fit_range(r), b.fit_range(r));
                    for i in [-1, 0, 1, 2, end as i64 - 1, end as i64, i64::MAX] {
                        let lhs = a.track(i, &s.grid.columns, r);
                        let rhs = b.track(i, &s.grid.columns, r);
                        assert_eq!(lhs.map(std::ptr::from_ref), rhs.map(std::ptr::from_ref));
                    }
                    break;
                }
            }
        }
    }
    cases
}

fn placements() -> usize {
    use GridLine::*;
    let mut tree = SimpleTree::default();
    let node = tree.insert(None, BoxStyle::default());
    for i in 0..13 {
        let mut s = BoxStyle {
            order: 1,
            ..Default::default()
        };
        if i == 12 {
            s.position = Position::Absolute;
        }
        s.grid_item.placement = [[Line(i + 1), Span(1)], [Line(1), Span(2)]];
        tree.insert(Some(node), s);
    }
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
    let mut cases = 0;
    for (width, limit) in [
        (12, None),
        (0, Some(0)),
        (12, Some(12)),
        (13, Some(12)),
        (4096, None),
        (4097, None),
        (u32::MAX as usize, Some(u32::MAX)),
        (u32::MAX as usize + 1, Some(u32::MAX)),
        (usize::MAX, None),
    ] {
        let make = || BoxChildren::new(node);
        let a = placement::Placement::new([width, 1], Default::default(), make(), 0, limit);
        let b = candidate::Placement::new([width, 1], Default::default(), make(), 0, limit);
        cases += 1;
        let (mut a, mut b) = match (a, b) {
            (Err(a), Err(b)) => {
                assert_eq!(a, b);
                continue;
            }
            (Ok(a), Ok(b)) => (a, b),
            _ => panic!("different constructor result"),
        };
        a.coverage = [Some(BTreeMap::new()), None];
        b.repeat_flags = 4;
        loop {
            let done = a.step(&ctx);
            assert_eq!(done, b.step(&ctx));
            assert_eq!((a.first, a.end), (b.first, b.end));
            if done == Ok(false) {
                continue;
            }
            if done.is_ok() {
                assert_eq!(a.out_of_flow, b.out_of_flow);
                for axis in 0..2 {
                    let map = a.coverage[axis].as_ref();
                    let check = |line| {
                        let expected = map.and_then(|m| m.get(&line)).copied();
                        assert_eq!(
                            b.covered_line(axis, line),
                            expected,
                            "coverage mismatch at {axis}/{line}"
                        );
                    };
                    let first = a.first[axis];
                    let end = a.end[axis];
                    if end - first <= placement::MAX_GRID_TRACKS as i64 {
                        (first - 1..=end + 1).for_each(check);
                    } else {
                        // The u32::MAX override is sparse. Visit every endpoint
                        // and the gaps on both sides, including the grid limits.
                        for line in [first, end]
                            .into_iter()
                            .chain(map.into_iter().flat_map(|m| m.keys().copied()))
                        {
                            (line - 1..=line + 1).for_each(check);
                        }
                    }
                }
                assert_eq!(a.items.len(), b.items.len());
                for (x, y) in a.items.iter().zip(&b.items) {
                    assert_eq!(x.node, y.node);
                    assert_eq!(x.range(0, a.first[0]), y.range(0, b.first[0]));
                }
                let edges = [Line(1), Line(3)];
                assert_eq!(a.positioned_lines(0, edges), b.positioned_lines(0, edges));
            }
            break;
        }
        let left = FragmentArena::default();
        let right = FragmentArena::default();
        a.retire(&left);
        b.retire(&right);
        assert!(candidate::retired(&b));
        assert_eq!(
            left.release_queue().drain(256),
            right.release_queue().drain(256)
        );
    }
    candidate::probe_batch();
    cases
}

fn lifecycle() {
    // Cleanup and stale handle checks cannot be observed in the solvers'
    // published layout. Include an early return in each binding here too.
    let mut session = gd_place::cells::host::Session::new(1).unwrap();
    session.create(0).unwrap();
    assert!(session.set(0, 65, 2).unwrap());
    assert!(!session.clear_step(0).unwrap());
    assert!(session.clear_step(0).unwrap());
    session.destroy(0).unwrap();
    assert!(session.clear_step(0).is_err());

    // A wide word keeps one release live even after the session freezes.
    session.create(0).unwrap();
    assert_eq!(session.init(0, 100, 4, 4096, false, false).unwrap(), 0);
    assert!(session.set(0, 65, 2).unwrap());
    let mut sizes = [0; 5];
    assert!(session.retire(0, &mut sizes).unwrap());
    assert_eq!(sizes, [0, 1, 0, 0, 0]);
    assert!(session.release(0, 1).unwrap());
    assert!(!session.release(0, 1).unwrap());
    session.destroy(0).unwrap();
}

fn main() {
    lifecycle();
    let mut count = repeats() + placements();
    let a = repeat::RepeatPlan::default();
    let b = plan::RepeatPlan::default();
    for n in [u32::MAX as usize, u32::MAX as usize + 1, usize::MAX] {
        assert_eq!(a.count(n), b.count(n));
        count += 1;
    }
    let e = placement::extent(0, 1, 3, 1, 4).unwrap();
    let v = gd_place::gd_extent_after(0, 1, 3, 1, 4).unwrap();
    assert_eq!((v.tag, v.value), (1, e));
    let p = placement::pair([GridLine::Line(2), GridLine::Span(3)], 2);
    let v = gd_place::gd_in_flow_pair(2, 1, 2, 2, 3).unwrap();
    assert_eq!(p, ((v.first_tag == 1).then_some(v.first), v.last));
    println!("{}", count + 3);
}
