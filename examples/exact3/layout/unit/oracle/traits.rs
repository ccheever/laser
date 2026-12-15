// Compare the real Rust derives with the adapter in one process.
// Collect exactly the primitive writes made by the stock Hash derives.
use std::{fmt::Debug, hash::{Hash, Hasher}};
use adapter as k;
use reference as r;

#[derive(Default)]
struct Fields(Vec<i64>);
impl Hasher for Fields {
    fn write(&mut self, _: &[u8]) { panic!("unexpected byte write") }
    fn write_i32(&mut self, x: i32) { self.0.push(x.into()) }
    fn write_i64(&mut self, x: i64) { self.0.push(x) }
    fn write_isize(&mut self, x: isize) { self.0.push(x as i64) }
    fn finish(&self) -> u64 {
        assert!((1..=4).contains(&self.0.len()));
        let mut key = [0; 4];
        key[..self.0.len()].copy_from_slice(&self.0);
        key.into_iter().fold(0, |s, v| (s ^ v as u64).wrapping_mul(1099511628211))
    }
}

#[derive(Default)]
struct Digest(Option<u64>);
impl Hasher for Digest {
    fn write(&mut self, _: &[u8]) { panic!("expected one digest") }
    fn write_u64(&mut self, x: u64) { assert!(self.0.replace(x).is_none()) }
    fn finish(&self) -> u64 { self.0.unwrap() }
}

fn compare<R: Eq + Debug, K: Eq + Debug>(values: &[(R, K)]) {
    for (a, x) in values {
        assert_eq!(format!("{a:?}"), format!("{x:?}"));
        assert_eq!(format!("{a:#?}"), format!("{x:#?}"));
        for (b, y) in values { assert_eq!(a == b, x == y); }
    }
}
fn keys<R: Eq + Debug + Hash + Default, K: Eq + Debug + Hash + Default>(mut v: Vec<(R, K)>) {
    v.push((R::default(), K::default()));
    compare(&v);
    for (a, x) in v {
        let mut fields = Fields::default();
        let mut digest = Digest::default();
        a.hash(&mut fields);
        x.hash(&mut digest);
        assert_eq!(fields.finish(), digest.finish(), "{a:?}");
    }
}

macro_rules! scalar {
    ($test:ident, $ty:ident, $raw:ty) => {
        #[test]
        fn $test() {
            let v = [<$raw>::MIN, -1, 0, 1, <$raw>::MAX]
                .map(|n| (r::$ty::from_raw(n), k::$ty::from_raw(n)));
            for (a, x) in v {
                for (b, y) in v {
                    assert_eq!(a.cmp(&b), x.cmp(&y));
                    assert_eq!(a.partial_cmp(&b), x.partial_cmp(&y));
                }
            }
            keys(v.to_vec());
        }
    };
}
scalar!(unit, LayoutUnit, i32);
scalar!(sum, LayoutSum, i64);
scalar!(position, LayoutPos, i64);

macro_rules! geometry {
    ($test:ident, $ty:ident, $($field:ident => $i:literal),+) => {
        #[test]
        fn $test() {
            let mut v = vec![];
            for i in 0..5 {
                let mut a = [i32::MIN, -8, 5, i32::MAX];
                if i < 4 { a[i] = 1; }
                v.push((r::$ty { $($field: r::LayoutUnit::from_raw(a[$i])),+ },
                        k::$ty { $($field: k::LayoutUnit::from_raw(a[$i])),+ }));
            }
            keys(v);
        }
    };
}
geometry!(size, LayoutSize, width=>0, height=>1);
geometry!(point, LayoutPoint, x=>0, y=>1);
geometry!(rect, LayoutRect, x=>0, y=>1, width=>2, height=>3);
geometry!(sides, LayoutSides, top=>0, right=>1, bottom=>2, left=>3);

#[test]
fn available() {
    let mut v = vec![(r::Available::MinContent, k::Available::MinContent),
                     (r::Available::MaxContent, k::Available::MaxContent)];
    for n in [-1, 0, 1] {
        v.push((r::Available::Definite(r::LayoutUnit::from_raw(n)),
                k::Available::Definite(k::LayoutUnit::from_raw(n))));
    }
    keys(v);
}

#[test]
fn tags() {
    macro_rules! tags {
        ($ty:ident, $($name:ident),+) => {compare(&[$((r::$ty::$name, k::$ty::$name)),+])};
    }
    tags!(Rounding, Trunc, Floor, Ceil, NearestAway);
    tags!(UnitDiagnostic, NanInput, ZeroDenominator, Saturated, FactorClamped, NeedsIntrinsicSize);
    tags!(DistributionRule, PerItemTrunc, CumulativeFloor);
}
