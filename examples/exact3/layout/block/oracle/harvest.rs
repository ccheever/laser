// Link the stock crate. Its band index is private, so compile that module
// verbatim too, with the two names it takes from its parent.
extern crate alloc;
mod geometry {
    pub type U = exact_layout::LayoutUnit;
    pub const Z: U = U::ZERO;
}
mod bands {
    include!(concat!(env!("TMPDIR"), "/bands_source.rs"));

    pub(super) struct Trace(Bands);

    impl Default for Trace {
        fn default() -> Self {
            println!("reset");
            Self(Bands::default())
        }
    }

    impl core::ops::Deref for Trace {
        type Target = Bands;
        fn deref(&self) -> &Bands {
            &self.0
        }
    }

    impl Trace {
        pub fn add(&mut self, e: ExclusionRect) {
            self.0.add(e);
            let r = e.rect;
            println!("add {} {} {} {} {} {}", e.side as u32, r.x.raw(), r.y.raw(),
                     r.width.raw(), r.height.raw(), self.using_tree as u8);
        }

        pub fn free(&self, o: LayoutPoint, t: U, b: U, w: U, dir: Direction) -> Vec<(U, U)> {
            let v = self.0.free(o, t, b, w, dir);
            assert_eq!(v.len(), 1);
            let [l, r] = self.0.edges(o.y + t, o.y + b);
            let next = self.0.next_bottom(t);
            println!("query {} {} {} {} {} {} {} {} {} {} {} {}", o.x.raw(), o.y.raw(),
                t.raw(), b.raw(), w.raw(), dir as u32,
                l.unwrap_or(U::MIN).raw(), r.unwrap_or(U::MAX).raw(),
                v[0].0.raw(), v[0].1.raw(), next.is_some() as u8,
                next.unwrap_or(Z).raw());
            v
        }
    }

    include!(concat!(env!("TMPDIR"), "/bands_fixture.rs"));
}

use bands::Trace;
use exact_layout::*;

fn main() {
    assert!(!exact_layout_block::positioned(&BoxStyle::default()));
    bands::tests::small_vec_and_promoted_band_arena_match_naive_scan();
    let mut seed: u32 = 0x3678_1234;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as i32
    };
    let u = LayoutUnit::from_raw;
    let (min, max) = (i32::MIN, i32::MAX);
    for n in [0, 1, 16, 17, 64] {
        let mut bands = Trace::default();
        for i in 0..n + 6 {
            let (x, y, w, h) = match i {
                0 => (0, 0, 0, 1),
                1 => (max, max, 1, 1),
                2 => (min, min, 1, -1),
                3 => (0, 0, -1, 12),
                4 => (max, -8, 5, 8),
                5 => (max, max - 2, max, 10),
                6 => (min, min, max, max),
                7 => (10, -8, 7, 8),
                _ => (rand(), rand(), rand() & max, rand() & max),
            };
            let side = match i % 7 {
                0 => FloatSide::InlineStart,
                1 => FloatSide::InlineEnd,
                2 => FloatSide::None,
                3 | 4 => FloatSide::Left,
                _ => FloatSide::Right,
            };
            bands.add(ExclusionRect {
                side, rect: LayoutRect { x: u(x), y: u(y), width: u(w), height: u(h) },
            });
        }
        for j in 0..55 {
            let (ox, oy, t, b, w) = match j {
                0 => (0, 0, min, max, max),
                1 => (0, 0, -9, -8, 7),
                2 => (12, 0, -8, 0, 0),
                3 => (3, 0, 0, 8, 8),
                4 => (min, max, 1, 2, -5),
                5 => (max, 0, max - 1, max, 0),
                6 => (0, 0, max, min, 123),
                7 => (0, 0, -1, -1, 123),
                8 => (0, 0, min, min + 1, 1),
                _ => (rand(), rand(), rand(), rand(), rand()),
            };
            for dir in [Direction::Ltr, Direction::Rtl] {
                bands.free(LayoutPoint { x: u(ox), y: u(oy) }, u(t), u(b), u(w), dir);
            }
        }
    }
}
