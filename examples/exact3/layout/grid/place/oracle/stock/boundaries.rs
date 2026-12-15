#![allow(dead_code)]
extern crate alloc;
use exact_layout::*;

mod style {
    include!(concat!(env!("GRID_REF"), "/src/style.rs"));
}
mod tracks {
    include!(concat!(env!("GRID_REF"), "/src/tracks.rs"));
}
mod geometry {
    include!(concat!(env!("GRID_REF"), "/src/geometry.rs"));
}
mod placement {
    include!(concat!(env!("GRID_REF"), "/src/placement.rs"));
    pub(crate) fn minimum_extents() {
        // At positive low the smallest reachable difference is i64::MIN.
        // Include both adjacent spans, a failing sum, and low on either side of zero.
        for (start, span) in [
            (-1, i64::MIN),
            (0, i64::MIN),
            (1, i64::MIN),
            (1, i64::MIN + 1),
            (2, i64::MIN + 1),
        ] {
            let end = i64::MIN;
            let (tag, result) = match extent_after(start, end, start, span, 1) {
                Ok(high) => (1, high),
                Err(LayoutRefusal::GridTrackLimit { maximum }) => (3, maximum as i64),
                other => panic!("unexpected extent result {other:?}"),
            };
            print_case("extent", vec![start, end, start, span, 1, tag, result]);
        }
    }

    pub(crate) fn print_case(kind: &str, v: Vec<i64>) {
        println!(
            "{} {}",
            kind,
            v.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
}
use geometry::BoxGeometry;
use placement::MAX_GRID_TRACKS;
use style::{as_self, resolve_alignment, ContentAlign};

mod repeat {
    include!(concat!(env!("GRID_REF"), "/src/repeat.rs"));
    include!("repeat.rs");
}

fn main() {
    use GridTrackSize::Length;
    use LengthValue::Px;
    let calc = CalcTable::default();
    let kind = QuestionKind::Layout(ConstraintSpace::default());
    // An indefinite axis still checks the number of tracks and resolves
    // the gap. A malformed repeat wins over room and gap errors.
    for (fixed, at, tracks, invalid) in [
        (4094, 4094, 1, false),
        (4095, 4095, 1, false),
        (4096, 4096, 1, false),
        (4095, 4095, 1, true),
        (4095, 4095, 2, true),
        (4096, 4096, 1, true),
        (4097, 4097, 0, true),
        (4097, 4098, 1, true),
        (0, 0, 4096, false),
        (0, 0, 4097, false),
        (1, 2, 1, true),
    ] {
        let mut s = BoxStyle {
            display: Display::Grid,
            ..Default::default()
        };
        s.grid.columns = vec![Length(Px(1.)); fixed];
        s.gap[0] = Px(if invalid { f32::NAN } else { 0. });
        s.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
            at,
            tracks: vec![Length(Px(1.)); tracks],
            fit: true,
        });
        let geo = BoxGeometry::new(&s, &kind, &calc).unwrap();
        repeat::RepeatPlan::default().observe(&s, 0, &geo, &calc);
    }

    // Private geometry inputs on both sides of zero. The public geometry
    // constructor clamps negative minima, so identify these separately.
    let mut s = BoxStyle::default();
    s.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
        at: 0,
        tracks: vec![Length(Px(1.))],
        fit: false,
    });
    let mut geo = BoxGeometry::new(&s, &kind, &calc).unwrap();
    geo.basis[0] = None;
    for raw in [-1, 0, 1] {
        geo.limits[0] = [LayoutUnit::from_raw(raw), LayoutUnit::MAX];
        repeat::RepeatPlan::default().observe(&s, 0, &geo, &calc);
    }
    placement::minimum_extents();
}
