// The reference encodes the typed value directly, including NaN
// canonicalization. Feed the original raw bytes back on decode too.
fn compare_codec(seed: &mut Seed, i: usize) {
    use data::DecodeError::*;
    fn status<T>(result: Result<T, data::DecodeError>) -> u64 {
        match result {
            Ok(_) => 0,
            Err(End { at }) => ((at as u64) << 32) | 1,
            Err(Invalid { at, what: "a bool" }) => ((at as u64) << 32) | 2,
            Err(Invalid {
                at,
                what: "the end of the value",
            }) => ((at as u64) << 32) | 3,
            _ => unreachable!(),
        }
    }
    let raw = [seed.next(), seed.next(), seed.next(), seed.next()];
    let other = seed.next();
    macro_rules! compare {
        ($tag:expr, $ty:ty, $make:expr, $bits:expr) => {{
            let array: [$ty; 4] = raw.map($make);
            let input = array.map($bits);
            let mut wire = [0u8; 33];
            let n = std::mem::size_of_val(&array);
            assert!(gc::gc_looks_encode($tag, true, &input, &mut wire[..n]).unwrap());
            assert_eq!(wire[..n], data::encode(&array));
            let mut dst = [0; 4];
            assert_eq!(
                gc::gc_looks_decode($tag, true, &wire[..n], &mut dst).unwrap(),
                0
            );
            let want: [$ty; 4] = data::decode(&wire[..n]).unwrap();
            assert_eq!(dst, want.map($bits));
            for chunk in wire[..n].chunks_mut(4) {
                chunk.copy_from_slice(&other.to_le_bytes());
            }
            let len = match (i / 11) % 3 {
                0 => n,
                1 => n + 1,
                _ => other as usize % n,
            };
            let decoded = data::decode::<[$ty; 4]>(&wire[..len]);
            let got = gc::gc_looks_decode($tag, true, &wire[..len], &mut dst).unwrap();
            if let Ok(value) = decoded {
                assert_eq!(dst, value.map($bits));
            }
            assert_eq!(got, status(decoded));
            let k = n / 4;
            assert!(gc::gc_looks_encode($tag, false, &input[..1], &mut wire[..k]).unwrap());
            assert_eq!(wire[..k], data::encode(&array[0]));
            assert_eq!(
                gc::gc_looks_decode($tag, false, &wire[..k], &mut dst[..1]).unwrap(),
                0
            );
            let want: $ty = data::decode(&wire[..k]).unwrap();
            assert_eq!(dst[0], ($bits)(want));
        }};
    }
    let pair = |n: u32| (n as u64) << 32 | other as u64;
    match i % 11 {
        0 => compare!(0, bool, |v| v & 1 != 0, |v: bool| v as u64),
        1 => compare!(1, u8, |v| v as u8, |v: u8| v as u64),
        2 => compare!(2, u16, |v| v as u16, |v: u16| v as u64),
        3 => compare!(3, u32, |v| v, |v: u32| v as u64),
        4 => compare!(4, u64, pair, |v: u64| v),
        5 => compare!(5, i8, |v| v as i8, |v: i8| v as u8 as u64),
        6 => compare!(6, i16, |v| v as i16, |v: i16| v as u16 as u64),
        7 => compare!(7, i32, |v| v as i32, |v: i32| v as u32 as u64),
        8 => compare!(8, i64, |v| pair(v) as i64, |v: i64| v as u64),
        9 => compare!(9, f32, f32::from_bits, |v: f32| v.to_bits() as u64),
        _ => compare!(10, f64, |v| f64::from_bits(pair(v)), f64::to_bits),
    }
}
