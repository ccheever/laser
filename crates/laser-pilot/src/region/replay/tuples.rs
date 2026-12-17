//! @ref LLP 0048.006#revision — compare each transfer separately.
//! A load followed by its inverse store would also hide a wrong map.
use super::super::{
    Labels, flow,
    isa::{self, VECTOR},
};
use super::*;

fn read(s: &str) -> Result<(Op, u32)> {
    isa::parse(s, 0, &Labels::new())
}

#[test]
fn tuple_shapes_match_llvm_and_the_byte_oracle() {
    let mut p = Param {
        name: "xs".into(),
        edit: true,
        bytes: 1,
        slice: true,
    };
    let mut forms = 0;
    for row in include_str!("../tests/tuples.txt").lines() {
        let (hex, tail) = row.split_once(' ').unwrap();
        let (bytes, text) = tail.split_once(' ').unwrap();
        let (op, word) = read(text).unwrap_or_else(|e| panic!("{text}: {e}"));
        let Op::Memory(m) = op else { panic!() };
        assert_eq!(word, u32::from_str_radix(hex, 16).unwrap(), "{text}");
        let count = text.matches('v').count();
        let first = VECTOR + 32 - count;
        let mask = ((1u64 << count) - 1) << first;
        let post = text.contains("], #");
        let writeback = u64::from(post);
        let load = text.starts_with("ld");
        let size = if post {
            text.rsplit_once('#').unwrap().1.parse().unwrap()
        } else {
            let suffix = text
                .split_once('.')
                .unwrap()
                .1
                .split([',', '}'])
                .next()
                .unwrap();
            count
                * if matches!(suffix, "8b" | "4h" | "2s" | "1d") {
                    8
                } else {
                    16
                }
        };
        assert_eq!(m.size(), size);
        let expected_effects = if load {
            (1, mask | writeback)
        } else {
            (1 | mask, writeback)
        };
        assert_eq!(flow::effects(op, 0), expected_effects, "{text}");
        let want = bytes
            .as_bytes()
            .chunks_exact(2)
            .map(|s| u8::from_str_radix(std::str::from_utf8(s).unwrap(), 16).unwrap())
            .collect::<Vec<_>>();
        let mut state = Machine {
            trace: [None; 16],
            bits: [u128::MAX; V + 1],
            origin: [None; 16],
            data: vec![vec![0x55; size + 1]],
            versions: vec![13],
        };
        state.origin[0] = Some(0);
        state.bits[0] = 1;
        if load {
            for (j, b) in state.data[0][1..].iter_mut().enumerate() {
                *b = j as u8
            }
        } else {
            for j in 0..count {
                state.bits[first + j] =
                    u128::from_le_bytes(std::array::from_fn(|k| (16 * j + k) as u8));
            }
            p.edit = false;
            assert!(
                state
                    .access(0, 0, m, std::slice::from_ref(&p), Some("xs"))
                    .is_err()
            );
            p.edit = true;
            assert_eq!(state.data[0], vec![0x55; size + 1]);
        }
        let saved = state.bits;
        let final_byte = state.data[0].pop().unwrap();
        let short = state.data[0].clone();
        let access = |s: &mut Machine| s.access(0, 0, m, std::slice::from_ref(&p), Some("xs"));
        assert!(access(&mut state).is_err(), "{text}");
        assert_eq!(state.data[0], short);
        assert_eq!(state.bits, saved);
        assert_eq!(state.versions, [13]);
        state.data[0].push(final_byte);
        state.bits[0] = u64::MAX as u128;
        assert!(access(&mut state).is_err());
        state.bits[0] = 1;
        access(&mut state).unwrap();
        assert_eq!(state.bits[0], if post { 1 + size as u128 } else { 1 });
        assert_eq!(state.data[0][0], 0x55);
        assert_eq!(state.versions, [if load { 13 } else { 14 }]);
        if load {
            let got = state.bits[first..VECTOR + 32]
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect::<Vec<_>>();
            assert_eq!(got, want, "{text}");
            assert_eq!(state.bits[1..first], saved[1..first]);
        } else {
            assert_eq!(state.data[0][1..], want, "{text}");
            assert_eq!(state.bits[1..], saved[1..]);
        }
        forms += 1;
    }
    assert_eq!(forms, 212);
}

#[test]
fn invalid_tuple_operands_are_never_truncated() {
    for s in [
        "ld1 v2.16b, [x0]",
        "ld3 {v0.8b,v1.8b}, [x0]",
        "ld1 {v0.8b,v1.8b,v2.8b,v3.8b,v4.8b}, [x0]",
        "ld4 {v0.16b,v1.16b,v2.16b,v3.16b}, [x0], #48",
        "ld4 {v0.8b,v1.8b,v2.8b,v3.8b}, [x0], x7",
        "st3 {v0.8b,v1.8b,v2.8b}, [x0,#24]!",
        "ld1 {v31.1d,v0.1d}, [x0]",
        "st4 {v5.4s,v6.4s,v7.4s,v8.4s}, [x0]",
        "st4 {v0.4s,v1.4s,v2.4s,v2.4s}, [x0]",
        "ld3 {v0.4s,v1.4s,v2.2s}, [x0]",
        "st3 {v0.4s,v1.8h,v2.4s}, [x0]",
        "ld3 {v0.1d,v1.1d,v2.1d}, [x0]",
        "st1 {v0.16b}, [w0]",
        "st4 {v0.16b,v1.16b,v3.16b,v2.16b}, [x0]",
    ] {
        assert!(read(s).is_err(), "{s}")
    }
}
