//! @ref LLP 0048.003#revision — LLVM MC words, aliasing and lane boundaries.
use super::*;

fn parse(s: &str) -> Result<(Op, u32)> {
    isa::parse(s, 0, &Labels::new())
}

#[test]
fn independently_assembled_forms() {
    let mut count = 0;
    for line in include_str!("lanes.txt").lines() {
        let (hex, s) = line.split_once(' ').unwrap();
        let (_, word) = parse(s).unwrap_or_else(|e| panic!("{s}: {e}"));
        assert_eq!(word, u32::from_str_radix(hex, 16).unwrap(), "{s}");
        count += 1;
    }
    assert_eq!(count, 140);
    assert_eq!(parse("ldr d0, [x0, #8]").unwrap().1, 0xfd400400);
}

#[test]
fn malformed_vectors() {
    for bad in [
        "uaddlp v1.8h, v2.8b",
        "uadalp v0.2d, v1.2d",
        "uaddl v0.8h, v1.16b, v2.16b",
        "uaddl2 v0.8h, v1.8b, v2.8b",
        "ssubw2 v1.4s, v0.8h, v2.8h",
        "saddw v2.2d, v2.2d, v15.2s",
        "rshrn v1.8b, v0.8h, #0",
        "rshrn v0.8b, v1.8h, #9",
        "shrn2 v1.8b, v0.8h, #1",
        "shrn v0.2s, v2.2d, #33",
        "ldr d1, [x2, #4]",
        "ldr q8, [x0]",
        "str d15, [x1]",
        "strb q0, [x1]",
        "ldr q0, [x3, #8]",
        "ld2 {v31.8h, v0.8h}, [x1]",
        "ld2 {v7.8h, v8.8h}, [x1]",
        "st2 {v0.4s, v2.4s}, [x3]",
        "ld2 {v0.8b, v1.8b}, [x3], #32",
        "ld2 {v0.8b, v1.8b}, [x3], x4",
        "st2 {v0.1d, v1.1d}, [x2]",
        "ld2 {v0.4s, v1.8h}, [x2]",
        "ld2 {v0.4s, v1.4s}, [w2]",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

fn eval(s: &str, inputs: [u128; 3]) -> u128 {
    let (Op::Lanes(lanes), _) = parse(s).unwrap() else {
        panic!()
    };
    let mut bits = [0; 48];
    bits[16..19].copy_from_slice(&inputs);
    lanes.eval(&bits).1
}

#[test]
fn snapshot_aliases_and_rounding_carry() {
    let mut x = 0x123456789abcdef0_1122334455667788u128;
    for i in 0..=256 {
        x = if i == 0 {
            u128::MAX
        } else {
            x.wrapping_mul(0x9137425985d7fd).wrapping_add(12345)
        };
        let pair = eval("sadalp v0.4s, v0.8h", [x, 0, 0]).to_le_bytes();
        let narrow = eval("rshrn2 v0.16b, v0.8h, #1", [x, 0, 0]).to_le_bytes();
        let low = eval("shrn v0.4h, v0.4s, #16", [x, 0, 0]);
        let sub = eval("ssubw2 v0.2d, v0.2d, v0.4s", [x, 0, 0]);
        let bytes = x.to_le_bytes();
        assert_eq!(&narrow[..8], &bytes[..8]);
        assert_eq!(low >> 64, 0);
        for k in 0..8 {
            let word = (x >> (16 * k)) as u16;
            assert_eq!(narrow[8 + k], (u32::from(word).div_ceil(2)) as u8);
        }
        for k in 0..4 {
            let old = (x >> (32 * k)) as u32;
            let expected =
                old.wrapping_add_signed(i32::from(old as i16) + i32::from((old >> 16) as i16));
            assert_eq!(pair[k * 4..k * 4 + 4], expected.to_le_bytes());
            assert_eq!((low >> (k * 16)) as u16, (old >> 16) as u16);
        }
        for k in 0..2 {
            let old = (x >> (64 * k)) as u64;
            let source = (x >> (64 + 32 * k)) as i32;
            assert_eq!(
                (sub >> (64 * k)) as u64,
                old.wrapping_sub_signed(i64::from(source))
            );
        }
    }
    assert_eq!(
        eval("uaddlp v0.2s, v0.4h", [u128::MAX, 0, 0]),
        0x0001fffe0001fffe
    );
    assert_eq!(eval("rshrn v0.2s, v0.2d, #32", [u128::MAX, 0, 0]), 0);
}

#[test]
fn destination_is_an_input_only_when_required() {
    let src = include_str!("../../../../../examples/direct/box/candidate.lsrk");
    let listing = include_str!("../../../../../examples/direct/box/pairwise.lsrm");
    let m = checked(src);
    let g = good(&m, listing);
    let reads = |name: &str| {
        g.report
            .instructions
            .iter()
            .find(|x| x.text.starts_with(name))
            .unwrap()
            .reads
            .clone()
    };
    assert_eq!(reads("uadalp"), ["v0", "v2"]);
    assert_eq!(reads("rshrn2"), ["v0", "v1"]);
    for bad in [
        listing.replace("uadalp v0.", "uadalp v6."),
        listing.replace("rshrn2 v0.", "rshrn2 v6."),
    ] {
        let g = Region::parse(&m, &bad).unwrap();
        assert!(
            g.report
                .diagnostics
                .iter()
                .any(|x| x.contains("undefined") && x.contains("v6")),
            "{:?}",
            g.report.diagnostics
        );
    }
}

#[test]
fn pilot_narrow_shifts_match_wide_arithmetic() {
    // Same corpus as the hardware probe in the CLI. Compute the reference
    // with division in a wider type, including carries past a 64-bit lane.
    for (bits, d, a) in [(8, "8b", "8h"), (16, "4h", "4s"), (32, "2s", "2d")] {
        for shift in 1..=bits {
            let divisor = 1u128 << shift;
            for (op, bias) in [("shrn", 0), ("rshrn", divisor / 2)] {
                let text = format!("{op} v2.{d}, v0.{a}, #{shift}");
                let (Op::Lanes(lanes), _) = parse(&text).unwrap() else {
                    panic!()
                };
                for j in 0..259 {
                    let mut state = [0; 48];
                    state[16] = u128::from_le_bytes(std::array::from_fn(|i| {
                        if j < 256 { j as u8 } else { (i * 73 + j) as u8 }
                    }));
                    state[18] = u128::MAX;
                    let mut want = 0;
                    for k in 0..64 / bits {
                        let x = (state[16] >> (2 * k * bits)) % (1u128 << (2 * bits));
                        let y = ((x + bias) / divisor) % (1u128 << bits);
                        want |= y << (k * bits);
                    }
                    assert_eq!(lanes.eval(&state).1, want, "{text}, pattern {j}");
                }
            }
        }
    }
}
