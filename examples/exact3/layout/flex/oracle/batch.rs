// The stock module is unchanged except for moving the inner doc comment
// to include! form. Observation methods have no writes.
#![allow(dead_code)]
mod k {
    include!(concat!(env!("TMPDIR"), "/flex.rs"));
}
mod geometry {
    pub type U = exact_layout_unit::LayoutUnit;
    pub const ZERO: U = U::ZERO;
}
mod stock {
    include!(concat!(env!("TMPDIR"), "/stock.rs"));
    use super::k;

    impl Resolution {
        pub fn check(&self, s: k::FxResolution, n: u32, done: bool) {
            let phase = if done { 4 } else { self.pass as u32 };
            let mut i = self.index as u32;
            if phase == 2 && i < n {
                i = n - 1 - i;
            }
            assert_eq!(
                s,
                k::FxResolution {
                    capacity: self.capacity,
                    initial: self.initial,
                    free: self.free,
                    remaining: self.shares.remaining,
                    violations: self.violations,
                    factors: self.factors.to_bits(),
                    weights: self.weights.to_bits(),
                    active: self.active as u32,
                    index: i,
                    phase,
                    growing: self.growing as u32,
                }
            );
        }
    }
    impl Target {
        pub fn check(&self, t: &k::FxTarget) {
            assert_eq!(
                (t.base, t.low, t.high),
                (self.css.base.raw(), self.css.min.raw(), self.css.max.raw())
            );
            assert_eq!(
                (t.grow, t.shrink),
                (self.css.grow.to_bits(), self.css.shrink.to_bits())
            );
            assert_eq!(
                (t.size, t.through),
                (self.size.raw(), self.through.to_bits())
            );
            assert_eq!(
                (t.frozen, t.sign),
                (self.frozen as u32, self.violation.signum() as i32)
            );
        }
    }
}

use exact_layout_unit::FlexItem;
use geometry::U;
use k::*;

fn call(s: &mut FxResolution, rows: &mut [FxTarget], budget: u32) -> (u32, u32) {
    let mut p = FxProgress { paid: u32::MAX };
    let code = fx_run(s, rows, budget, &mut p).unwrap();
    (code, p.paid)
}

fn misuse() {
    let good = fx_target(1, 0, i32::MAX, 1f32.to_bits(), 0).unwrap();
    let mut rows = [good, good];
    let mut s = fx_start(10, true).unwrap();
    s.active = 3;
    assert_eq!(call(&mut s, &mut rows, 4), (0, 0));
    s = fx_start(10, true).unwrap();
    s.index = 3;
    assert_eq!(call(&mut s, &mut rows, 4), (0, 0));
    s = fx_start(10, true).unwrap();
    s.phase = 1;
    s.active = 1;
    assert_eq!(call(&mut s, &mut rows, 4), (0, 2));
    assert_eq!(s.index, 1);
    assert_eq!(rows[1], good);
    let mut rows = [good, good];
    s = fx_start(i64::MIN + 1, true).unwrap();
    assert_eq!(call(&mut s, &mut rows, 8), (3, 2));
    assert_eq!(s.index, 1);
    s = fx_start(i64::MAX, true).unwrap();
    assert_eq!(call(&mut s, &mut rows[..1], 8), (3, 5));
    assert_eq!(s.index, 0);
    // Neither an incomplete draft nor either rejected draft can be published.
    rows = [good, good];
    s = fx_start(10, true).unwrap();
    assert_eq!(call(&mut s, &mut rows, 15), (2, 9));
    assert_eq!(rows.map(|r| r.size), [5, 5]);
}

fn main() {
    misuse();
    let bytes = std::fs::read("lines.bin").unwrap();
    let mut rest = &bytes[..];
    let mut lines = 0;
    let mut credits = 0u64;
    let mut splits = 0;
    while !rest.is_empty() {
        let word = |i| u32::from_le_bytes(rest[i..i + 4].try_into().unwrap());
        let wide = |i| u64::from_le_bytes(rest[i..i + 8].try_into().unwrap());
        let cap = wide(0) as i64;
        let grow = word(8) != 0;
        let n = word(12);
        let steps = word(16);
        let mut refs = Vec::new();
        let mut input = Vec::new();
        for j in 0..n as usize {
            let b = 32 + j * 40;
            let css = FlexItem {
                base: U::from_raw(word(b) as i32),
                min: U::from_raw(word(b + 4) as i32),
                max: U::from_raw(word(b + 8) as i32),
                grow: f32::from_bits(word(b + 12)),
                shrink: f32::from_bits(word(b + 16)),
            };
            let mut t = stock::Target::new(css);
            let mut row = fx_target(
                css.base.raw(),
                css.min.raw(),
                css.max.raw(),
                word(b + 12),
                word(b + 16),
            )
            .unwrap();
            t.check(&row);
            row.through = wide(b + 24);
            t.through = f64::from_bits(row.through);
            refs.push(t);
            input.push(row);
        }
        let start = fx_start(cap, grow).unwrap();
        let mut s = start;
        let mut rows = input.clone();
        let mut reference = stock::Resolution::new(cap, grow);
        for i in 1..=steps {
            let done = reference.step(&mut refs);
            assert_eq!(done, i == steps);
            let code = if done { 2 } else { 1 };
            assert_eq!(call(&mut s, &mut rows, 1), (code, 1));
            reference.check(s, n, done);
            for (t, r) in refs.iter().zip(&rows) {
                t.check(r);
            }
        }
        let end = s;
        assert_eq!(call(&mut s, &mut rows, 100), (2, 0));
        assert_eq!(s, end);
        // Exhaust all split points on short jobs. Longer cases also get
        // boundary, interior and completed cuts and a relocated continuation.
        for cut in 0..=steps {
            if steps > 48 && ![0, 1, n, n + 1, steps / 2, steps - 1, steps].contains(&cut) {
                continue;
            }
            let mut state = start;
            let mut draft = input.clone();
            let pause = if cut < steps { 1 } else { 2 };
            assert_eq!(call(&mut state, &mut draft, cut), (pause, cut));
            let mut moved = draft.clone();
            let mut resumed = state;
            assert_eq!(call(&mut state, &mut draft, 0), (pause, 0));
            assert_eq!(draft, moved);
            assert_eq!(state, resumed);
            drop(draft);
            assert_eq!(call(&mut resumed, &mut moved, steps + 1), (2, steps - cut));
            assert_eq!(resumed, end);
            assert_eq!(moved, rows);
            splits += 1;
        }
        credits += u64::from(steps);
        lines += 1;
        rest = &rest[32 + n as usize * 40..];
    }
    println!(
        "{{\"lines\":{lines},\"credits\":{credits},\"splits\":{splits},\"misuse_and_retry\":6}}"
    );
}
