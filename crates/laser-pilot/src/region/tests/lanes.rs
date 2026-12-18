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
    assert_eq!(count, 156);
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

// @ref LLP 0048.005#revision — all 78 routing encodings and 36
// halving forms. MC assembled the native spelling. The fixture uses
// byte i*71+93, so every input byte, including in the upper halves,
// is distinguishable. Each answer includes the whole 128-bit result.
#[test]
fn complete_routing_and_halving_corpus() {
    let source: [u8; 32] = std::array::from_fn(|i| (i * 71 + 93) as u8);
    let inputs = [
        u128::from_le_bytes(source[..16].try_into().unwrap()),
        u128::from_le_bytes(source[16..].try_into().unwrap()),
        u128::MAX,
    ];
    let mut count = 0;
    for row in include_str!("routes.txt").lines() {
        let (code, rest) = row.split_once(' ').unwrap();
        let (bytes, s) = rest.split_once(' ').unwrap();
        let wanted = u128::from_str_radix(bytes, 16).unwrap().swap_bytes();
        let (_, word) = parse(s).unwrap_or_else(|e| panic!("{s}: {e}"));
        assert_eq!(word, u32::from_str_radix(code, 16).unwrap(), "{s}");
        assert_eq!(eval(s, inputs), wanted, "{s}");
        if let Some((request, _)) = s.split_once("#0x") {
            let (Op::Lanes(map), _) = parse(s).unwrap() else {
                panic!()
            };
            let asm = map.text();
            let mnemonic = asm.split_whitespace().next().unwrap();
            let named = format!("{request}#{mnemonic}");
            let choices = parse(&format!("{request}#?")).unwrap_err();
            let code = s.strip_prefix(request).unwrap();
            assert!(
                choices.contains(&format!("#{mnemonic} or {code}")),
                "{s}: {choices}"
            );
            assert_eq!(parse(&named).unwrap().1, word, "{named}");
            assert_eq!(eval(&named, inputs), wanted, "{named}");
        }
        for d in ["v0.", "v1."] {
            let alias = s.replacen("v2.", d, 1);
            assert_eq!(eval(&alias, inputs), wanted, "{alias}");
        }
        count += 1;
    }
    assert_eq!(count, 114);
}

#[test]
fn exhaustive_eight_bit_halving() {
    for (name, sub, round) in [
        ("hadd", false, false),
        ("hsub", true, false),
        ("rhadd", false, true),
    ] {
        for signed in [false, true] {
            let op = format!(
                "{}{name} v2.16b, v0.16b, v1.16b",
                if signed { "s" } else { "u" }
            );
            let (Op::Lanes(instr), _) = parse(&op).unwrap() else {
                panic!()
            };
            let value = |x: u8| {
                if signed {
                    i32::from(x as i8)
                } else {
                    i32::from(x)
                }
            };
            let mut regs = [0; 48];
            for a in 0..=255 {
                regs[16] = u128::from_le_bytes([a; 16]);
                for group in 0..16 {
                    let b = std::array::from_fn(|i| group * 16 + i as u8);
                    regs[17] = u128::from_le_bytes(b);
                    let want = b.map(|x| {
                        let sum = value(a) + if sub { -value(x) } else { value(x) };
                        (sum + i32::from(round)).div_euclid(2) as u8
                    });
                    assert_eq!(instr.eval(&regs).1.to_le_bytes(), want, "{op} {a} {b:?}");
                }
            }
        }
    }
}

#[test]
fn maps_require_exact_arrangement_arity_and_opcode() {
    for invalid in [
        "perm v0.8h, v1.8h, [1 0 2 3 4 5 6 7], #0x6e600800",
        "perm v0.8h, v1.8h, [1 0 3 2 5 4 7 6], #rev16",
        "perm v0.2d, v1.2d, v2.2d, [0 2], #zip2",
        "perm v0.2d, v1.2d, v2.2d, [0 2], #zip",
        "perm v0.2d, v1.2d, v2.2d, [0 2], zip1",
        "perm v0.8b, v1.8b, v2.8b, [1 2 3 4 5 6 7 9], #ext",
        "perm v0.8b, v1.8b, v2.8b, [8 9 10 11 12 13 14 15], #ext",
        "perm v0.8h, v1.8h, [1 0 3 2 5 4 7 6], #0x6e600801",
        "perm v0.8h, v1.8h, [1 0 3 2 5 4 7 6], #0x6e600820",
        "perm v0.8h, v1.8h, [1 0 3 2 5 4 7 6], #0x6e200800",
        "perm v0.8h, v1.4h, [1 0 3 2 5 4 7 6], #0x6e600800",
        "perm v0.4s, v1.4s, [0 1 2 3], #0x6ea00800",
        "perm v0.2s, v1.2s, v2.2s, [0 2], #0x0e813800",
        "perm v0.2s, v1.2s, v2.2s, [0 2], #0x2e000000",
        "perm v0.8b, v1.8b, v2.8b, [8 9 10 11 12 13 14 15], #0x2e004000",
        "perm v0.8b, v1.8b, v2.8b, [0 1 2], #0x2e000000",
        "perm v0.8b, v1.8b, v2.8b, [0 1 2 3 4 5 6 7 8], #0x2e000000",
        "perm v0.1d, v1.1d, v2.1d, [0], #0x0ec03800",
        "perm v0.2d, v1.2d, v2.2d, [0 9], #0x4ec03800",
        "shsub v2.2d, v1.2d, v2.2d",
        "shadd v2.8b, v1.16b, v2.8b",
        "urhsub v2.8b, v1.8b, v2.8b",
    ] {
        assert!(parse(invalid).is_err(), "{invalid}");
    }
    for w in [0x4ec01800, 0x4ec02800, 0x4ec03800] {
        let s = format!("perm v0.2d, v1.2d, v1.2d, [0 2], #0x{w:08x}");
        assert_eq!(parse(&s).unwrap().1, w + 0x10020);
    }
}

#[test]
fn discover_maps_without_choosing_one() {
    let query = |s| parse(s).unwrap_err();
    let collision = query("perm v0.2d, v1.2d, v2.2d, [0 2], #?");
    for option in [
        "#uzp1 or #0x4ec01800",
        "#zip1 or #0x4ec03800",
        "#trn1 or #0x4ec02800",
    ] {
        assert!(collision.contains(option), "{collision}");
    }
    assert!(query("perm v2.8h, v0.8h, [1 0 3 2 5 4 7 6], #?").contains("#rev32 or #0x6e600800"));
    assert!(query("perm v2.8h, v0.8h, [1 0 2 3 4 5 6 7], #?").contains("no modeled single"));
    assert!(
        query("perm v2.8b, v0.8b, v1.8b, [1 2 3 4 5 6 7 8], #?").contains("#ext or #0x2e000800")
    );
}

// @ref LLP 0049.014.000#revision — independently assembled by Clang.
#[test]
fn modular_encodings_reads_and_ties() {
    for (shape, add, sub) in [
        ("8b", 0x0e218402, 0x2e218402),
        ("16b", 0x4e218402, 0x6e218402),
        ("4h", 0x0e618402, 0x2e618402),
        ("8h", 0x4e618402, 0x6e618402),
        ("2s", 0x0ea18402, 0x2ea18402),
        ("4s", 0x4ea18402, 0x6ea18402),
        ("2d", 0x4ee18402, 0x6ee18402),
    ] {
        for (op, expected) in [("add", add), ("sub", sub)] {
            let s = format!("{op} v2.{shape}, v0.{shape}, v1.{shape}");
            let (Op::Lanes(instr), word) = parse(&s).unwrap() else {
                panic!()
            };
            assert_eq!(word, expected);
            assert_eq!(instr.text(), s);
            assert_eq!(instr.effects(), (3 << 16, 1 << 18));
            let full = !matches!(shape, "8b" | "4h" | "2s");
            let mask = if full { u128::MAX } else { u64::MAX as u128 };
            let (a, b) = if op == "add" { (u128::MAX, 1) } else { (0, 1) };
            let width = match shape.as_bytes().last().unwrap() {
                b'b' => 8,
                b'h' => 16,
                b's' => 32,
                _ => 64,
            };
            let lane = (1u128 << width) - 1;
            let out = if op == "add" { !lane } else { lane };
            for dst in [0, 1, 2] {
                let text = s.replace("v2", &format!("v{dst}"));
                assert_eq!(eval(&text, [a, b, u128::MAX]), out & mask, "{text}");
            }
        }
    }
    let (Op::Lanes(same), _) = parse("sub v31.2d, v31.2d, v31.2d").unwrap() else {
        panic!()
    };
    assert_eq!(same.effects(), (1 << 47, 1 << 47));
    assert_eq!(same.eval(&[u128::MAX; 48]), (47, 0));
    for s in [
        "add v0.1d, v0.1d, v0.1d",
        "sub v0.4s, v1.4s, v2.2s",
        "add v0.4s, v0.8h, v2.4s",
        "sub v0.2d, v8.2d, v1.2d",
        "add v15.8b, v1.8b, v2.8b",
        "sub v0.4h, v0.4h, v32.4h",
        "add v02.4s, v1.4s, v0.4s",
        "sub v0.4s, v1.4s, v+1.4s",
    ] {
        assert!(parse(s).is_err(), "{s}");
    }
}

#[test]
fn modular_all_byte_pairs() {
    for op in ["add", "sub"] {
        let (Op::Lanes(instr), _) = parse(&format!("{op} v1.16b, v0.16b, v1.16b")).unwrap() else {
            panic!()
        };
        let mut regs = [0; 48];
        for a in 0..=255u8 {
            regs[16] = u128::from_le_bytes([a; 16]);
            for b in (0..=255u8).step_by(16) {
                let bs = std::array::from_fn(|i| b + i as u8);
                regs[17] = u128::from_le_bytes(bs);
                let expected = bs.map(|x| {
                    if op == "add" {
                        a.wrapping_add(x)
                    } else {
                        a.wrapping_sub(x)
                    }
                });
                assert_eq!(instr.eval(&regs), (17, u128::from_le_bytes(expected)));
            }
        }
    }
}

// @ref LLP 0049.015.000#revision — one oracle for all indices,
// including inactive TBX bytes and an index tied to the destination.
#[test]
fn byte_tables() {
    for bad in [
        "tbl v0.8b, v1.16b, v2.8b",
        "tbl v0.16b, {v1.8b}, v2.16b",
        "tbl v0.16b, {v1.16b}, v2.8b",
        "tbl v0.4s, {v1.16b}, v2.4s",
        "tbx v0.16b, {v1.16b,v3.16b}, v2.16b",
        "tbx v0.16b, {v7.16b,v8.16b}, v2.16b",
        "tbl v0.16b, {v31.16b,v0.16b,v1.16b,v2.16b,v3.16b}, v0.16b",
        "tbl v0.8b, {}, v2.8b",
        "tbl v0.8b, {v1.16b, v2.8b",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    for line in include_str!("lanes.txt")
        .lines()
        .filter(|l| l.contains(" tb"))
    {
        let s = line.split_once(' ').unwrap().1;
        let (Op::Lanes(op), _) = parse(s).unwrap() else {
            panic!()
        };
        assert_eq!(op.text(), s);
        let mut regs = [0u128; 48];
        let mut table = Vec::new();
        for (i, name) in s
            .split_once('{')
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0
            .split(", ")
            .enumerate()
        {
            let r = name[1..]
                .split_once('.')
                .unwrap()
                .0
                .parse::<usize>()
                .unwrap();
            let data = std::array::from_fn(|j| (16 * i + j + 1) as u8);
            regs[16 + r] = u128::from_le_bytes(data);
            table.extend(data);
        }
        for k in 0..=255u8 {
            regs[32] = u128::from_le_bytes(std::array::from_fn(|j| k.wrapping_add(j as u8)));
            let actual = op.eval(&regs).1.to_le_bytes();
            for (i, &byte) in actual.iter().enumerate() {
                let old = if s.starts_with("tbx") {
                    regs[16].to_le_bytes()[i]
                } else {
                    0
                };
                let want = if i >= 8 && s.contains(".8b") {
                    0
                } else {
                    table
                        .get(k.wrapping_add(i as u8) as usize)
                        .copied()
                        .unwrap_or(old)
                };
                assert_eq!(byte, want, "{s} {k} {i}");
            }
        }
    }
    let x = u128::from_le_bytes([7, 6, 5, 4, 3, 2, 1, 0, 255, 16, 18, 22, 70, 11, 20, 2]);
    let tied = eval("tbx v0.16b, {v0.16b}, v0.16b", [x, 0, 0]);
    assert_eq!(
        tied.to_le_bytes(),
        [0, 1, 2, 3, 4, 5, 6, 7, 255, 16, 18, 22, 70, 22, 20, 5]
    );
}

#[test]
#[ignore = "requires llvm-mc with AArch64"]
fn byte_table_encoding_space() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    for op in ["tbl", "tbx"] {
        for width in [8, 16] {
            for count in 1..=4 {
                let mut input = String::new();
                let mut expected = Vec::new();
                let legal = |r: usize| !(8..16).contains(&r);
                for a in 0..32 {
                    let regs = (0..count).map(|i| (a + i) % 32).collect::<Vec<_>>();
                    let group = regs
                        .iter()
                        .map(|r| format!("v{r}.16b"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    for d in 0..32 {
                        for index in 0..32 {
                            let s = format!("{op} v{d}.{width}b, {{{group}}}, v{index}.{width}b");
                            let word = parse(&s).ok().map(|x| x.1);
                            assert_eq!(
                                word.is_some(),
                                legal(d) && legal(index) && regs.iter().copied().all(legal),
                                "{s}"
                            );
                            expected.push(word);
                            input.push_str(&s);
                            input.push('\n');
                        }
                    }
                }
                let mut child = Command::new("llvm-mc")
                    .args(["-triple=aarch64", "-show-encoding"])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .unwrap();
                let mut pipe = child.stdin.take().unwrap();
                let writer = std::thread::spawn(move || pipe.write_all(input.as_bytes()).unwrap());
                let output = child.wait_with_output().unwrap();
                writer.join().unwrap();
                assert!(output.status.success());
                let text = String::from_utf8(output.stdout).unwrap();
                let words = text.lines().filter_map(|s| s.split_once("encoding: ["));
                assert_eq!(words.clone().count(), expected.len());
                for ((_, bytes), word) in words.zip(expected) {
                    if let Some(w) = word {
                        let encoding = w.to_le_bytes().map(|b| format!("0x{b:02x}")).join(",");
                        assert_eq!(bytes.trim_end_matches(']'), encoding);
                    }
                }
            }
        }
    }
}
