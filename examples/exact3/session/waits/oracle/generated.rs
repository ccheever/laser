use contract_syntax::{Lexer, TokenKind};
include!(concat!(env!("OUT_DIR"), "/operands.rs"));
#[allow(dead_code)]
mod k {
    include!(concat!(env!("OUT_DIR"), "/waits.rs"));
}

fn main() {
    let mut seed = 41_u64;
    let mut draw = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % n
    };
    let atoms = [
        "a",
        "12",
        "x.y",
        "(x == y)",
        "[1, 2]",
        "f(1, g(2))",
        "\"==\"",
        "\"é\">0",
        "1 < 2",
        "(3)",
        "2 + 3",
        "\"a\\\"!=b\"",
        "f({x: 1})",
        "(1 < 2 && 2 > 3)",
        "x[1]",
        "Draft.Clean",
        "true",
        "false",
        "\"\u{0}\"",
    ];
    let ops = ["==", "!=", "<", "<=", ">", ">="];
    let blanks = ["", " ", "  ", "\t"];
    let mut buf = [0u8; 160];
    let mut stack = [0; 64];
    let (mut operands_count, mut utf8_count) = (0, 0);
    for i in 0..1_000_000 {
        let a = atoms[draw(atoms.len())];
        let b = atoms[draw(atoms.len())];
        let op = draw(6);
        let x = blanks[draw(blanks.len())];
        let y = blanks[draw(blanks.len())];
        let count = draw(4);
        let mut s = format!(
            "{} {a} {x}{} {y}{b} {}",
            "(".repeat(count),
            ops[op],
            ")".repeat(count)
        );
        if i % 23 == 0 {
            s.push_str("\nother");
        }
        if i % 31 == 0 {
            s = "(4 + 2)".into();
        }
        let expected = operands(&s);
        let mut spans = [0; 4];
        let r = k::ses_wait_shape(
            s.as_bytes(),
            1,
            0,
            1,
            5 + op as u32,
            &mut stack,
            &mut spans,
            &mut buf,
        )
        .unwrap();
        let actual = match r >> 32 {
            0 => {
                assert_eq!(r, 3);
                Ok([0, 2]
                    .map(|i| s[spans[i] as usize..(spans[i] + spans[i + 1]) as usize].to_owned()))
            }
            5 => Err(String::from_utf8(buf[..r as u32 as usize].to_vec()).unwrap()),
            _ => panic!("bad reply {r} for {s:?}"),
        };
        assert_eq!(actual, expected, "case {i} {s:?}");
        operands_count += 1;
        let mut raw = s.into_bytes();
        let len = draw(raw.len());
        raw[len] = draw(256) as u8;
        let got = k::ses_wait_probe(&raw, &mut buf).unwrap();
        assert_eq!(
            got >> 32 == 0,
            std::str::from_utf8(&raw).is_ok(),
            "input {i} {raw:?}"
        );
        utf8_count += 1;
    }
    let (typed_count, table_checks) = typed();
    let instructions = bytecode();
    println!(
        r#"{{"operands":{operands_count},"utf8":{utf8_count},"typed":{typed_count},"table_checks":{table_checks},"bytecode":{instructions}}}"#
    );
}

#[allow(dead_code)]
#[path = "../vendor/observe/oracle/adapter/wire.rs"]
mod columns;

fn typed() -> (usize, usize) {
    let (mut typed_count, mut table_checks) = (0, 0);
    let plan = contract::compile(include_str!(concat!(env!("OUT_DIR"), "/fixture1"))).unwrap();
    let ty = plan
        .slots
        .iter()
        .find(|r| plan.str(r.name) == "rows")
        .unwrap()
        .ty;
    let c = columns::Columns::read(&plan).unwrap();
    let mut rows = [0; 512];
    let mut text = [0; 256];
    let mut seed = 43_u64;
    let mut accepted = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = (seed >> 32) as i32;
        let s = match i % 10 {
            0 => format!("[[[{x}]]]"),
            1 => format!(" [ [[{x},-0]] , [[]] ] "),
            2 => format!("[[[{x},3,4]]]"),
            3 => format!("[[[{x}]],[[1]],[[2]]]"),
            4 => format!("[[[\"{x}\"]]]"),
            5 => format!("[[[{x}e-3]]]x"),
            6 => format!("[[[{x},]]]"),
            7 => format!("[[[{x}.2]]]"),
            _ => {
                let mut v = format!("[[[{x},2]]]").into_bytes();
                let pos = seed as usize % v.len();
                v[pos] = ((seed >> 16) & 127) as u8;
                String::from_utf8(v).unwrap()
            }
        };
        let mut examined = 0;
        let value = exact_plan_observe::decode_observed(&plan, ty, &s, |m| examined = m + 1);
        let mut meta = [0];
        let n = k::obs_decode(
            s.as_bytes(),
            ty.0,
            true,
            &c.types,
            &c.fields,
            &c.names,
            &mut rows,
            &mut text,
            &mut meta,
        )
        .unwrap();
        assert_eq!(meta[0] as usize, examined, "cursor {i} {s:?}");
        assert_eq!(n != 0, value.is_some(), "acceptance {i} {s:?}");
        if let Some(v) = value {
            let (mut data, mut bytes) = (vec![], vec![]);
            columns::pack(&v, &mut data, &mut bytes).unwrap();
            assert_eq!(data, &rows[..n as usize], "value {i} {s:?}");
            assert_eq!(bytes, &text[..bytes.len()]);
            accepted += 1;
        }
        typed_count += 1;
        // Private offset and duplicate-key invariants, separate from Rust derive.
        let mut table = vec![];
        for offset in [12, 12 + s.len(), 12 + 2 * s.len()] {
            table.extend((offset as u32).to_le_bytes());
        }
        table.extend(s.as_bytes());
        table.extend(s.as_bytes());
        let mut needle = s.into_bytes();
        let expected = match i % 5 {
            0 => {
                needle.push(128);
                u32::MAX - 1
            }
            1 => {
                table[0] = 0;
                u32::MAX - 1
            }
            2 => {
                needle[0] ^= 1;
                u32::MAX
            }
            3 => {
                table[12] ^= 1;
                1
            }
            _ => 0,
        };
        assert_eq!(
            k::ses_wait_derive(&table, &needle).unwrap(),
            expected,
            "lookup {i} {table:?} {needle:?}"
        );
        table_checks += 1;
    }
    assert!(accepted > 0 && accepted < 1_000_000);
    (typed_count, table_checks)
}

fn bytecode() -> usize {
    let mut total = 0;
    let mut seed = 44_u64;
    let mut data = [0u8; 32];
    for i in 0..1_000_000 {
        for part in data.chunks_exact_mut(8) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            part.copy_from_slice(&seed.to_le_bytes());
        }
        data[0] = i as u8;
        let s = &data[..(seed >> 32) as usize % 33];
        let mut cursor = [0; 2];
        let mut row = [0; 6];
        for step in exact_plan::bytecode::instructions(s) {
            let tag = k::plan_code_iter(s, &mut cursor, &mut row).unwrap();
            match step {
                Ok(ins) => {
                    assert_eq!(tag, 1, "{i} {s:?}");
                    assert_eq!(row[0], ins.pc as u64, "{i} {s:?}");
                    assert_eq!(row[1], ins.op as u64, "{i} {s:?}");
                    assert_eq!(&row[2..5], &ins.args, "{i} {s:?}");
                    if ins.number.is_nan() {
                        assert!(f64::from_bits(row[5]).is_nan(), "{i} {s:?}");
                    } else {
                        assert_eq!(row[5], ins.number.to_bits(), "{i} {s:?}");
                    }
                }
                Err(e) => {
                    assert_eq!(tag, 2, "{i} {s:?}");
                    assert_eq!(row[0], e.pc as u64, "{i} {s:?}");
                }
            }
        }
        assert_eq!(
            k::plan_code_iter(s, &mut cursor, &mut row).unwrap(),
            0,
            "{i} {s:?}"
        );
        total += 1;
    }
    total
}
