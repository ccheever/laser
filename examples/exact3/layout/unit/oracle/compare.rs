use exact_layout_unit::*;
mod k {
    include!(concat!(env!("OUT_DIR"), "/lib.rs"));
}
// Seed stream from examples/unit/parity.rs.
struct Samples(u64);
impl Samples {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }
    fn integer(&mut self) -> i64 {
        match self.next() >> 60 {
            0 => i64::MIN,
            1 => i64::MAX,
            2 => -1,
            3 => 0,
            4 => 1,
            5 => i64::from(i32::MIN),
            6 => i64::from(i32::MAX),
            _ => self.next() as i64,
        }
    }
    fn factor(&mut self) -> f32 {
        match self.next() >> 60 {
            0 => -0.,
            1 => 0.,
            2 => f32::NAN,
            3 => f32::INFINITY,
            4 => f32::NEG_INFINITY,
            5 => 1048576.,
            6 => 1. / 1048576.,
            7 => f32::MIN_POSITIVE,
            8 => (self.next() >> 44) as f32 / 1048576.,
            9 => 1.,
            _ => f32::from_bits(self.next() as u32),
        }
    }
}

fn code(d: UnitDiagnostic) -> u32 {
    use UnitDiagnostic::*;
    match d {
        NanInput => 1,
        Saturated => 2,
        ZeroDenominator => 3,
        FactorClamped => 4,
        NeedsIntrinsicSize => 7,
    }
}
fn compare(v: Result<LayoutUnit, UnitDiagnostic>, got: k::LuResult) {
    match v {
        Ok(u) => assert_eq!((got.raw, got.diagnostic), (u.raw(), 0)),
        Err(e) => assert_eq!(got.diagnostic, code(e)),
    }
}
fn main() {
    arbitrary_and_fractional_weights();
    let mut src = Samples(221);
    for i in 0..50_000 {
        let x = src.integer();
        let a = x as i32;
        let b = src.integer() as i32;
        let n = src.integer();
        let d = src.integer();
        let p = src.factor();
        let v = if i % 4 == 0 {
            let center = (f64::from(a) + 0.5) / 64.;
            match (src.next() >> 62) as u32 {
                0 => center.next_up(),
                1 => center.next_down(),
                _ => center,
            }
        } else {
            f64::from_bits(src.next())
        };
        let u = LayoutUnit::from_raw(a);
        let w = LayoutUnit::from_raw(b);
        let pos = LayoutPos::from_raw(x);
        let sum = LayoutSum::from_raw(x);
        assert_eq!(k::lu_from_raw(a).unwrap(), a);
        assert_eq!(k::lu_raw(a).unwrap(), u.raw());
        assert_eq!(k::lu_pos_from_raw(x).unwrap(), x);
        assert_eq!(k::lu_pos_raw(x).unwrap(), pos.raw());
        assert_eq!(k::lu_sum_from_raw(x).unwrap(), x);
        assert_eq!(k::lu_sum_raw(x).unwrap(), sum.raw());
        assert_eq!(k::lu_add(a, b).unwrap(), (u + w).raw());
        assert_eq!(k::lu_sub(a, b).unwrap(), (u - w).raw());
        assert_eq!(k::lu_sum(x, b, false).unwrap(), sum.add_unit(w).raw());
        assert_eq!(k::lu_sum(x, b, true).unwrap(), sum.sub_unit(w).raw());
        assert_eq!(k::lu_narrow(x).unwrap(), sum.saturate_to_unit().raw());
        assert_eq!(k::lu_pixels(a).unwrap().to_bits(), u.to_f64().to_bits());
        assert_eq!(k::lu_fits(v, u.to_f64()).unwrap(), fits(v, u.to_f64()));
        let (px, got) = (percent_px(u, p), k::lu_percent(a, p).unwrap());
        assert!(px.to_bits() == got.to_bits() || px.is_nan() && got.is_nan());
        let (num, den) = (n.max(1), d.max(1));
        let span = k::lu_snap(x, b, num, den).unwrap();
        let edge = k::lu_snap_edge(x, num, den).unwrap();
        assert_eq!((span.valid, edge.valid), (1, 1));
        assert_eq!((span.origin, span.extent), snap_span(pos, w, num, den));
        assert_eq!(edge.origin, snap_edge(pos, num, den));
        use Rounding::*;
        for m in [Trunc, Floor, Ceil, NearestAway] {
            let t = m as u32;
            let (y, err) = mul_div(u, n, d, m);
            let z = k::lu_mul_div(a, n, d, t).unwrap();
            assert_eq!((z.raw, z.diagnostic), (y.raw(), err.map_or(0, code)));
            compare(LayoutUnit::from_f32(p, m), k::lu_quantize32(p, t).unwrap());
            compare(LayoutUnit::from_f64(v, m), k::lu_quantize(v, t).unwrap());
            compare(
                LayoutUnit::saturating_from_f64(v, m),
                k::lu_saturating(v, t).unwrap(),
            );
            compare(eval_calc_f64(v, m), k::lu_eval_calc(v, t).unwrap());
            compare(resolve_percent(u, p, m), k::lu_resolve(a, p, t).unwrap());
            if i < 30 {
                let (edge, sign) = if i < 15 {
                    (i32::MIN, -1.)
                } else {
                    (i32::MAX, 1.)
                };
                let center = (edge as f64 + sign * ((i % 15) / 3) as f64 / 4.) / 64.;
                let near = [center.next_down(), center, center.next_up()][i % 3];
                compare(
                    LayoutUnit::from_f64(near, m),
                    k::lu_quantize(near, t).unwrap(),
                );
                compare(
                    LayoutUnit::saturating_from_f64(near, m),
                    k::lu_saturating(near, t).unwrap(),
                );
            }
        }
    }
    for (n, d) in [(0, 1), (1, 0), (-1, 1), (1, -1)] {
        assert_eq!(k::lu_snap(0, 1, n, d).unwrap().valid, 0);
        assert_eq!(k::lu_snap_edge(0, n, d).unwrap().valid, 0);
    }
    for (index, row) in CONVERSION_TABLE.iter().enumerate() {
        let mut dst = [0xa5; 80];
        let r = k::lu_conversion(index as _, &mut dst).unwrap();
        assert_eq!(r.rounding, row.rounding as u32);
        let len = r.site as usize;
        assert_eq!(&dst[..len], row.site.as_bytes());
        assert_eq!(&dst[len..len + r.source as usize], row.source.as_bytes());
        let mut short = [42; 2];
        assert_eq!(
            k::lu_conversion(index as _, &mut short).unwrap().rounding,
            5
        );
        assert_eq!(short, [42; 2]);
    }
    assert_eq!(k::lu_conversion(11, &mut []).unwrap().rounding, 6);
    println!("50000 scalar cases, 120 rounding boundaries and 11 conversion rows matched");
}
fn arbitrary_and_fractional_weights() {
    let mut src = Samples(982);
    for case in 0..8_000 {
        let len = case % 37;
        let mut old = vec![];

        for _ in 0..len {
            let mut x = || src.integer() as i32;
            let (base, min, max) = (x(), x(), x());
            let (mut grow, mut shrink) = (src.factor(), src.factor());
            if case % 5 == 1 {
                grow = (src.next() >> 44) as f32 / 33554432.;
                shrink = (src.next() >> 44) as f32 / 33554432.;
            }
            let (min, max) = if case % 3 == 0 {
                (min, max)
            } else {
                (0, i32::MAX)
            };
            old.push(FlexItem {
                base: LayoutUnit::from_raw(base),
                min: LayoutUnit::from_raw(min),
                max: LayoutUnit::from_raw(max),
                grow,
                shrink,
            });
        }
        let offer = src.integer() as i32;
        check_vectors(offer, &old);
    }
    for n in [17, 63, 1025] {
        let row = FlexItem {
            base: LayoutUnit::MAX,
            min: LayoutUnit::ZERO,
            max: LayoutUnit::MAX,
            grow: 0.,
            shrink: 1048576.,
        };
        check_vectors(1000, &vec![row; n]);
    }
    let mut dst = [23; 3];
    assert_eq!(k::lu_distribute(7, &[1.], true, &mut dst), Ok(5));
    assert_eq!(
        k::lu_flex(7, &[1; 3], &[0; 3], &[8; 3], &[1.; 3], &[], true, &mut dst),
        Ok(5)
    );
    assert_eq!(dst, [23; 3]);
    assert_eq!(
        k::lu_flex(7, &[1; 3], &[0; 3], &[8; 3], &[1.; 3], &[1.; 3], true, &mut dst),
        Ok(0)
    );
    assert_eq!(dst, [2, 2, 3]);
    println!("8003 vector cases x 2 rules x 2 APIs matched, including dirty output retry");
}

fn check_vectors(offer: i32, old: &[FlexItem]) {
    let col =
        |get: fn(&FlexItem) -> LayoutUnit| old.iter().map(|r| get(r).raw()).collect::<Vec<_>>();
    let (base, lo, hi) = (col(|r| r.base), col(|r| r.min), col(|r| r.max));
    let grow = old.iter().map(|r| r.grow).collect::<Vec<_>>();
    let shrink = old.iter().map(|r| r.shrink).collect::<Vec<_>>();
    let mut buf = vec![17; old.len() + 2];
    let x = LayoutUnit::from_raw(offer);
    use DistributionRule::*;
    for (m, c) in [(PerItemTrunc, false), (CumulativeFloor, true)] {
        for flex in [false, true] {
            let dst = &mut buf[1..old.len() + 1];
            let ((v, d), got) = if flex {
                (
                    resolve_flexible_lengths(x, old, m),
                    k::lu_flex(offer, &base, &lo, &hi, &grow, &shrink, c, dst),
                )
            } else {
                (
                    distribute_phase(x, &grow, m),
                    k::lu_distribute(offer, &grow, c, dst),
                )
            };
            assert_eq!(got, Ok(d.map_or(0, code)));
            assert_eq!(v.len(), dst.len());
            assert!(
                v.iter().zip(dst).all(|(a, b)| a.raw() == *b),
                "{offer} {old:?} {m:?}"
            );
            assert_eq!((buf[0], buf[old.len() + 1]), (17, 17));
        }
    }
}
