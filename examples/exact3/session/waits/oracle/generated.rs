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
    let mut seed_cases = 0;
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
        let mut raw = s.into_bytes();
        let len = draw(raw.len());
        raw[len] = draw(256) as u8;
        let got = k::ses_wait_probe(&raw, &mut buf).unwrap();
        assert_eq!(
            got >> 32 == 0,
            std::str::from_utf8(&raw).is_ok(),
            "input {i} {raw:?}"
        );
        seed_cases += 1;
    }
    println!("{seed_cases}");
}
