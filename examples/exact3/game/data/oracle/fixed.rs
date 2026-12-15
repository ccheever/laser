use super::{k, r};
use r::refusal::*;
#[test]
fn fixed() {
    for s in ["", "abc", "a😀", "éét", "😀"] {
        let mut dst = [99; 4];
        let v = k::gd_fixed_str(&mut dst, s.as_bytes()).unwrap();
        match r::Str::<4>::new(s) {
            Ok(x) => {
                assert_eq!(v.code, 0);
                assert_eq!(&dst[..v.pos as usize], x.as_str().as_bytes());
            }
            Err(r::DecodeError::TooLong { capacity, len }) => {
                assert_eq!((v.code, v.at, v.why), (6, capacity as u32, len as u32));
                assert_eq!(dst, [99; 4]);
            }
            _ => unreachable!(),
        }
    }
}
#[test]
fn refused() {
    use Argument::*;
    for (id, code, args) in [
        (10, "E0010", vec![Float(33), Float(45)]),
        (11, "E0011", vec![Float64(33), Float64(45)]),
        (12, "E0012", vec![Unsigned(33)]),
        (1201, "E1201", vec![Unsigned(33)]),
        (1202, "E1202", vec![Unsigned(33)]),
        (1203, "E1203", vec![Text("é")]),
        (1204, "E1204", vec![Owned("é".into())]),
        (1205, "E1205", vec![]),
    ] {
        let mut out = vec![];
        Refusal {
            code,
            arguments: args,
        }
        .write(|b| {
            out.extend_from_slice(b);
            Ok::<_, ()>(())
        })
        .unwrap();
        let mut buf = [0; 1024];
        let n = k::gd_raise(&mut buf, id, 33, 45, "é".as_bytes()).unwrap();
        assert_eq!(out, &buf[..n as usize]);
    }
    let mut s = 559u64;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    for _ in 0..10000 {
        let (a, b, c) = (next(), next(), next());
        let (x, l, h) = (f64::from_bits(a), f64::from_bits(b), f64::from_bits(c));
        let v = k::gd_clamp64(a, b, c).unwrap();
        if l <= h {
            assert_eq!(v.code, 0);
            let expected = clamp_f64(x, l, h);
            if expected.is_nan() {
                assert!(f64::from_bits(v.bits as u64).is_nan());
            } else {
                assert_eq!(v.bits, u64::from(expected.to_bits()));
            }
        } else {
            assert_eq!(v.code, 11)
        }
        let (x, l, h) = (
            f32::from_bits(a as u32),
            f32::from_bits(b as u32),
            f32::from_bits(c as u32),
        );
        let v = k::gd_clamp32(a as u32, b as u32, c as u32).unwrap();
        if l <= h {
            assert_eq!(v.code, 0);
            let expected = clamp_f32(x, l, h);
            if expected.is_nan() {
                assert!(f32::from_bits(v.bits as u32).is_nan());
            } else {
                assert_eq!(v.bits, u64::from(expected.to_bits()));
            }
        } else {
            assert_eq!(v.code, 10)
        }
    }
}
