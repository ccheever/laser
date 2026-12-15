#![allow(dead_code)]
extern crate alloc;
use exact_layout::*;

// Private methods are not re-exported. Compile the exact source in this
// module too, so no change in visibility is needed in the reference.
mod placement {
    include!(concat!(env!("GRID_REF"), "/src/placement.rs"));

    include!("cells.rs");
    include!("phases.rs");

    pub fn extents() {
        for (first, end, start, span, limit) in [
            (0, 2, 2, 3, 5), (0, 2, 2, 3, 4), (-1, 2, -4, 1, 6),
            (-1, 2, -4, 1, 5), (0, 0, 0, 0, 0), (0, 0, 0, 1, 0),
            (0, 7, 2, 1, 7), (0, 0, 0, 4096, 4096), (0, 0, 0, 4097, 4096),
            (0, 0, 0, u32::MAX as i64, u32::MAX as usize),
            (i64::MAX-1, i64::MAX-1, i64::MAX-1, 1, 1),
            (i64::MIN, i64::MIN, i64::MIN, 1, 1),
            (0, 0, i64::MAX, 1, 4096), (0, 0, i64::MIN, -1, 4096),
            (i64::MIN, 0, 0, 0, 4096), (1, i64::MIN, 1, i64::MIN, 4096),
            (i64::MAX, -2, i64::MAX, i64::MIN, 4096),
        ] {
            let (tag, value) = match extent_after(first,end,start,span,limit) {
                Ok(high) => (1, high),
                Err(LayoutRefusal::GridTrackLimit {maximum}) => (3, maximum as i64),
                _ => unreachable!(),
            };
            println!("extent {first} {end} {start} {span} {limit} {tag} {value}");
        }
    }

    pub fn lines() {
        use GridLine::*;
        let mut p = Placement::new(
            [2, 2],
            Default::default(),
            BoxChildren::new(NodeKey::default()),
            0,
            None,
        )
        .unwrap();
        let show = |v| match v {
            Auto => (0, 0),
            Line(n) => (1, n as i64),
            Span(n) => (2, n as i64),
        };
        let report = |p: &Placement, a, b| {
            let [l, r] = p.positioned_lines(0, [a, b]);
            let (s, n) = placement([a, b], 2);
            let (t, x) = show(a);
            let (u, y) = show(b);
            println!(
                "line {} {} {t} {x} {u} {y} {} {} {} {} {} {n}",
                p.first[0],
                p.end[0],
                l.is_some() as u8 + 2 * r.is_some() as u8,
                l.unwrap_or_default(),
                r.unwrap_or_default(),
                s.is_some() as u8,
                s.unwrap_or_default()
            );
        };
        // absolute_grid_lines_define_the_inset_and_percentage_basis
        for (a, b) in [
            (Line(2), Line(3)),
            (Line(-2), Span(1)),
            (Line(2), Line(300)),
        ] {
            report(&p, a, b);
        }
        let edges = [
            Auto,
            Line(i32::MIN),
            Line(-3),
            Line(-1),
            Line(0),
            Line(1),
            Line(4),
            Line(i32::MAX),
            Span(0),
            Span(2),
            Span(u32::MAX),
        ];
        for a in edges {
            for b in edges {
                report(&p, a, b);
            }
        }
        p.first[0] = -7;
        p.end[0] = 11;
        let mut seed = 0x456defu32;
        for _ in 0..32 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            report(
                &p,
                Line((seed % 21) as i32 - 10),
                edges[(seed >> 8) as usize % edges.len()],
            );
        }
    }
}

include!("repeats.rs");
fn main() {
    assert_eq!(
        exact_layout_grid::MAX_GRID_TRACKS,
        placement::MAX_GRID_TRACKS
    );
    placement::lines();
    placement::extents();
    placement::cells();
    placement::phases();
    repeat::cases();
}
