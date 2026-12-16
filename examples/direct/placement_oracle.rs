//! @ref LLP 0046.015#decision-test — original arguments remain live.
#[allow(dead_code)]
mod placement;
use placement as k;

fn difference(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64) -> u64 {
    (a.wrapping_sub(b).wrapping_mul(c).wrapping_sub(d) ^ e).wrapping_sub(f)
}

fn main() {
    let mut out = 123u64;
    if std::env::args().any(|a| a == "wrong") {
        assert_eq!(
            unsafe { k::ffi::laser_combine(1, 2, 3, 4, 5, 6, &mut out) },
            4
        );
        assert_eq!(out, 123);
        assert_eq!(unsafe { k::ffi::laser_choose(3, 1, 2, &mut out) }, 4);
        assert_eq!(out, 123);
        let mut bytes: Vec<u8> = (0..17).collect();
        bytes[14] = bytes[15];
        assert_eq!(k::sample(&bytes, 1).unwrap(), 15);
        let view = k::ffi::LaserSlice {
            ptr: bytes.as_ptr(),
            len: 17,
        };
        assert_eq!(unsafe { k::ffi::laser_sample(view, 2, &mut out) }, 4);
        assert_eq!(out, 123);
        return;
    }
    let mut state = 16u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state
    };
    for _ in 0..16384 {
        let (a, b, c, d, e, f) = (next(), next(), next(), next(), next(), next());
        let v = difference(a, b, c, d, e, f);
        let want = ((v.wrapping_add(a) ^ b).wrapping_add(c) ^ d).wrapping_add(e) ^ f;
        assert_eq!(k::combine(a, b, c, d, e, f).unwrap(), want);
        assert_eq!(k::repeated(a, b).unwrap(), difference(a, b, a, b, a, b));
        assert_eq!(k::repeated(a, a).unwrap(), difference(a, a, a, a, a, a));
        assert_eq!(k::retain(a, b).unwrap(), a ^ b);
        for rhs in [a, b] {
            let selected = if a < rhs { rhs } else { c };
            let want = (selected.wrapping_add(a) ^ rhs).wrapping_sub(c);
            assert_eq!(k::legacy(a, rhs, c).unwrap(), want);
        }
        let lo = a.min(b);
        let want = if a > c {
            lo.wrapping_add(c)
        } else {
            lo.wrapping_sub(c)
        };
        assert_eq!(k::choose(a, b, c).unwrap(), want);
    }
    let data = std::array::from_fn::<_, 96, _>(|i| (i * 113 + 11) as u8);
    for at in 0..16 {
        for n in 0..=64 {
            let bytes = &data[at..at + n];
            if n >= 16 {
                assert_eq!(k::head(bytes).unwrap(), u64::from(bytes[0]));
            } else {
                assert!(k::head(bytes).is_err());
            }
            let windows = n.saturating_sub(15);
            let sum = bytes.windows(16).map(|w| u64::from(w[15])).sum::<u64>();
            assert_eq!(k::sample(bytes, windows as u32).unwrap(), sum);
            let view = k::ffi::LaserSlice {
                ptr: bytes.as_ptr(),
                len: n as u32,
            };
            assert_eq!(
                unsafe { k::ffi::laser_sample(view, windows as u32 + 1, &mut out) },
                1
            );
            assert_eq!(out, 123);
        }
    }
}
