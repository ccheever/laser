// Compile the unmodified and experimental packages with distinct crate
// names. Compare their public APIs, including diagnostics and every size.
use candidate as k;
use reference as r;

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

#[test]
fn scalar_boundaries() {
    use k::Rounding as K;
    use r::Rounding as R;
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
        let (ra, ka) = (r::LayoutUnit::from_raw(a), k::LayoutUnit::from_raw(a));
        let (rb, kb) = (r::LayoutUnit::from_raw(b), k::LayoutUnit::from_raw(b));
        assert_eq!((ra + rb).raw(), (ka + kb).raw());
        assert_eq!((ra - rb).raw(), (ka - kb).raw());
        assert_eq!(ra.to_f64(), ka.to_f64());
        assert_eq!(r::fits(v, ra.to_f64()), k::fits(v, ka.to_f64()));
        let (rx, kx) = (r::LayoutSum::from_raw(x), k::LayoutSum::from_raw(x));
        assert_eq!(rx.add_unit(rb).raw(), kx.add_unit(kb).raw());
        assert_eq!(rx.sub_unit(rb).raw(), kx.sub_unit(kb).raw());
        assert_eq!(rx.saturate_to_unit().raw(), kx.saturate_to_unit().raw());
        let num = n.max(1);
        let den = d.max(1);
        let (ro, ko) = (r::LayoutPos::from_raw(x), k::LayoutPos::from_raw(x));
        assert_eq!(
            r::snap_span(ro, rb, num, den),
            k::snap_span(ko, kb, num, den)
        );
        assert_eq!(r::snap_edge(ro, num, den), k::snap_edge(ko, num, den));
        let (a_px, b_px) = (r::percent_px(ra, p), k::percent_px(ka, p));
        assert!(a_px.to_bits() == b_px.to_bits() || a_px.is_nan() && b_px.is_nan());
        for (m, t) in [
            (R::Trunc, K::Trunc),
            (R::Floor, K::Floor),
            (R::Ceil, K::Ceil),
            (R::NearestAway, K::NearestAway),
        ] {
            let (y, rd) = r::mul_div(ra, n, d, m);
            let (z, kd) = k::mul_div(ka, n, d, t);
            assert_eq!(
                (y.raw(), rd.map(|d| d as u8)),
                (z.raw(), kd.map(|d| d as u8)),
                "{a} {n} {d} {m:?}"
            );
            for (old, new) in [
                (r::LayoutUnit::from_f32(p, m), k::LayoutUnit::from_f32(p, t)),
                (r::eval_calc_f64(v, m), k::eval_calc_f64(v, t)),
                (
                    r::LayoutUnit::saturating_from_f64(v, m),
                    k::LayoutUnit::saturating_from_f64(v, t),
                ),
                (r::resolve_percent(ra, p, m), k::resolve_percent(ka, p, t)),
            ] {
                assert_eq!(
                    old.map(|v| v.raw()).map_err(|d| d as u8),
                    new.map(|v| v.raw()).map_err(|d| d as u8),
                    "{p:?} {v:?} {m:?}"
                );
            }
        }
    }
}

#[test]
fn arbitrary_and_fractional_weights() {
    let mut src = Samples(982);
    for case in 0..8_000 {
        let len = case % 37;
        let mut factors = vec![];
        let mut old = vec![];
        let mut new = vec![];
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
            factors.push(grow);
            old.push(r::FlexItem {
                base: r::LayoutUnit::from_raw(base),
                min: r::LayoutUnit::from_raw(min),
                max: r::LayoutUnit::from_raw(max),
                grow,
                shrink,
            });
            new.push(k::FlexItem {
                base: k::LayoutUnit::from_raw(base),
                min: k::LayoutUnit::from_raw(min),
                max: k::LayoutUnit::from_raw(max),
                grow,
                shrink,
            });
        }
        let offer = src.integer() as i32;
        let (x, y) = (
            r::LayoutUnit::from_raw(offer),
            k::LayoutUnit::from_raw(offer),
        );
        use k::DistributionRule as K;
        use r::DistributionRule as R;
        for (m, t) in [
            (R::PerItemTrunc, K::PerItemTrunc),
            (R::CumulativeFloor, K::CumulativeFloor),
        ] {
            for ((a, da), (b, db)) in [
                (
                    r::distribute_phase(x, &factors, m),
                    k::distribute_phase(y, &factors, t),
                ),
                (
                    r::resolve_flexible_lengths(x, &old, m),
                    k::resolve_flexible_lengths(y, &new, t),
                ),
            ] {
                assert_eq!(da.map(|v| v as u8), db.map(|v| v as u8));
                assert_eq!(a.len(), b.len());
                for (j, (s, h)) in a.iter().zip(&b).enumerate() {
                    assert_eq!(s.raw(), h.raw(), "{case} {offer} {m:?} {j} {old:?}");
                }
            }
        }
    }
}

#[test]
fn loans_reject_shape_mismatch_and_reuse_dirty_storage() {
    let item = laser_unit::UnitFlex {
        base: 10,
        lower: 0,
        upper: 500,
        grow: 1.,
        shrink: 1.,
    };
    let items = [item; 3];
    let mut sizes = [17; 5];
    let mut state = [45; 5];
    assert_eq!(
        laser_unit::lu_flex(92, &items, true, &mut sizes[1..4], &mut state[1..3]),
        Ok(5)
    );
    assert_eq!(
        laser_unit::lu_flex(92, &items, true, &mut sizes[1..3], &mut state[1..4]),
        Ok(5)
    );
    assert_eq!(
        laser_unit::lu_distribute(26, &[1., 1.], true, &mut sizes[1..4]),
        Ok(5)
    );
    assert_eq!(sizes, [17; 5]);
    assert_eq!(state, [45; 5]);
    assert_eq!(
        laser_unit::lu_flex(92, &items, true, &mut sizes[1..4], &mut state[1..4]),
        Ok(0)
    );
    assert_eq!(sizes, [17, 30, 31, 31, 17]);
    assert_eq!(state, [45, 1, 1, 1, 45]);
    assert_eq!(
        laser_unit::lu_flex(20, &items, true, &mut sizes[1..4], &mut state[1..4]),
        Ok(0)
    );
    assert_eq!(sizes, [17, 6, 7, 7, 17]);
    for (num, den) in [(0, 1), (1, 0), (-1, 2), (2, -1)] {
        assert_eq!(laser_unit::lu_snap(1, 0, num, den).unwrap().valid, 0);
        assert!(
            std::panic::catch_unwind(|| k::snap_edge(k::LayoutPos::default(), num, den)).is_err()
        );
    }
}

#[test]
fn private_rounding_mode_cannot_be_selected_through_the_public_abi() {
    for mode in [4, 5, 99, u32::MAX] {
        for rejected in [
            laser_unit::lu_quantize(12.34, mode),
            laser_unit::lu_quantize(f64::NAN, mode),
            laser_unit::lu_quantize32(-1.0, mode),
            laser_unit::lu_resolve(-77, 0.75, mode),
            laser_unit::lu_mul_div(3, 1, 2, mode),
            laser_unit::lu_mul_div(3, 1, 0, mode),
        ] {
            let value = rejected.unwrap();
            assert_eq!((value.raw, value.diagnostic), (0, 6));
        }
    }
    assert_eq!(laser_unit::lu_snap(-32, 0, 1, 1).unwrap().origin, 0);
    assert_eq!(laser_unit::lu_snap(32, 0, 1, 1).unwrap().origin, 1);
}

#[test]
fn const_methods_and_runtime_operators_agree() {
    use k::LayoutUnit as U;
    const STEP: U = U::from_raw(1);
    const HIGH: U = U::MAX.add(STEP);
    const LOW: U = U::MIN.sub(STEP);
    const ZERO: U = LOW.add(HIGH).add(STEP);
    assert_eq!(HIGH, U::MAX + STEP);
    assert_eq!(LOW, U::MIN - STEP);
    assert_eq!(ZERO, U::ZERO);
    assert_eq!(ZERO, LOW + HIGH + STEP);
}

#[test]
fn half_ties_and_quantization_just_outside_the_integer_range() {
    use k::Rounding as K;
    use r::Rounding as R;
    for (m, t) in [
        (R::Trunc, K::Trunc),
        (R::Floor, K::Floor),
        (R::Ceil, K::Ceil),
        (R::NearestAway, K::NearestAway),
    ] {
        for (edge, direction) in [(i32::MIN, -1.), (i32::MAX, 1.)] {
            for displacement in [0., 0.25, 0.5, 0.75, 1.] {
                let v = (f64::from(edge) + displacement * direction) / 64.;
                for px in [v.next_down(), v, v.next_up()] {
                    let a = r::LayoutUnit::from_f64(px, m);
                    let b = k::LayoutUnit::from_f64(px, t);
                    assert_eq!(
                        a.map(|x| x.raw()).map_err(|d| d as u8),
                        b.map(|x| x.raw()).map_err(|d| d as u8),
                        "{px:?} {m:?}"
                    );
                    assert_eq!(
                        r::LayoutUnit::saturating_from_f64(px, m).unwrap().raw(),
                        k::LayoutUnit::saturating_from_f64(px, t).unwrap().raw(),
                    );
                }
            }
        }
        for raw in -256..=256 {
            let a = r::LayoutUnit::from_raw(raw);
            let b = k::LayoutUnit::from_raw(raw);
            for (n, d) in [(1, 2), (3, 2), (16, 9), (7, 4), (2, 3), (5, 8)] {
                let (old, od) = r::mul_div(a, n, d, m);
                let (new, nd) = k::mul_div(b, n, d, t);
                assert_eq!(
                    (old.raw(), od.map(|x| x as u8)),
                    (new.raw(), nd.map(|x| x as u8))
                );
                for start in [i64::from(raw), i64::MIN, i64::MAX] {
                    assert_eq!(
                        r::snap_span(r::LayoutPos::from_raw(start), a, n, d),
                        k::snap_span(k::LayoutPos::from_raw(start), b, n, d),
                    );
                }
            }
        }
    }
    for (start, delta) in [(i64::MIN, 64), (i64::MAX, -64)] {
        assert_eq!(
            r::snap_span(
                r::LayoutPos::from_raw(start),
                r::LayoutUnit::from_raw(delta),
                i64::MAX,
                1
            ),
            k::snap_span(
                k::LayoutPos::from_raw(start),
                k::LayoutUnit::from_raw(delta),
                i64::MAX,
                1
            ),
        );
    }
}
