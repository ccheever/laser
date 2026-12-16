use contract_syntax::{Lexer, TokenKind};
include!(concat!(env!("OUT_DIR"), "/operands.rs"));
#[allow(dead_code)]
mod k {
    include!(concat!(env!("OUT_DIR"), "/waits.rs"));
}

include!(concat!(env!("OUT_DIR"), "/augment.rs"));

fn main() {
    let mut path = [0; 12];
    assert_eq!(k::ses_wait_read(1, 0, &mut [], &mut path).unwrap().op, 0);
    for len in 2..=4 {
        let mut extra = vec![k::SesRequest::default(); len];
        assert_eq!(k::ses_wait_read(1, 0, &mut extra, &mut path).unwrap().op, 0);
    }
    assert_eq!(
        k::ses_wait_receive(&k::SesCompletion::default(), &mut [], b"").unwrap(),
        2
    );

    let a = "component A:\n  view:\n    text \"é\"";
    let apps = [
        a.to_owned(),
        format!("{a}\n"),
        format!("{a}\ncomponent B:\n  view:\n    text \"\""),
        a.replace('é', "sessionWaitObservation0"),
        a.replace('é', "sessionWaitObservation1"),
        a.replace('é', "sessionWaitObservation2"),
        a.replace('\n', "\r\n"),
    ];
    let files = apps
        .iter()
        .map(|s| {
            let file = contract_syntax::parse(s).unwrap();
            let lines: Vec<_> = file.components.iter().map(|c| c.span.line).collect();
            (file, lines)
        })
        .collect::<Vec<_>>();
    let (mut sources, mut augmented) = (0, 0);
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

        // Test the same admission seam as the adapter. Keep non-comparisons
        // among the generated inputs, including reserved operand names.
        let mut expressions = vec![s.clone()];
        let binary = match expected {
            Ok(pair) if i % 5 != 0 => {
                expressions.extend(pair);
                5 + op as u32
            }
            _ => u32::MAX,
        };
        let mut draft = [k::SesWaitDraft::default()];
        let size = k::ses_wait_prepare(
            s.as_bytes(),
            &[binary],
            0,
            1,
            &mut stack,
            &mut draft,
            &mut buf,
        )
        .unwrap();
        assert_eq!(size >> 32, 0, "{i} {s:?}");
        let mut names = vec![0; size as usize];
        let index = i % apps.len();
        let app = &apps[index];
        let (file, lines) = &files[index];
        let expected = augment(app, file, &expressions);
        let mut text = [0; 512];
        let r = k::ses_wait_augment(
            app.as_bytes(),
            s.as_bytes(),
            lines,
            &draft[0],
            &mut names,
            &mut text,
        )
        .unwrap();
        let answer = std::str::from_utf8(&text[..r as u32 as usize]).unwrap();
        match expected {
            Err(e) => assert_eq!((r >> 32, answer), (5, e.as_str()), "{i} {app:?} {s:?}"),
            Ok((output, labels)) => {
                assert_eq!((r >> 32, answer), (0, output.as_str()), "{i} {app:?} {s:?}");
                let offset = |i: usize| {
                    u32::from_le_bytes(names[i * 4..i * 4 + 4].try_into().unwrap()) as usize
                };
                assert_eq!(offset(0), (labels.len() + 1) * 4);
                assert_eq!(offset(labels.len()), names.len());
                for (j, label) in labels.iter().enumerate() {
                    assert_eq!(
                        &names[offset(j)..offset(j + 1)],
                        label.as_bytes(),
                        "{i} {app:?} {s:?}"
                    );
                }
            }
        }
        augmented += 1;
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
        use std::io::Read;
        let mut input = String::new();
        let expected = raw.as_slice().read_to_string(&mut input);
        let mut ticket = [k::SesRequest::default()];
        let request = k::ses_wait_read(i as u64 + 1, 1, &mut ticket, &mut buf).unwrap();
        let done = k::SesCompletion {
            session: request.session,
            epoch: request.epoch,
            serial: request.serial,
            resource: request.resource,
            count: raw.len() as u64,
            ..Default::default()
        };
        let r = k::ses_wait_source(&done, &mut ticket, &raw, &mut buf).unwrap();
        match expected {
            Ok(n) => assert_eq!(r, n as u64, "{i} {raw:?}"),
            Err(e) => assert_eq!(
                (r >> 32, &buf[..r as u32 as usize]),
                (5, e.to_string().as_bytes()),
                "{i} {raw:?}"
            ),
        }
        sources += 1;
    }
    let (typed_count, table_checks) = typed();
    let instructions = bytecode();
    println!(
        r#"{{"operands":{operands_count},"utf8":{utf8_count},"typed":{typed_count},"table_checks":{table_checks},"bytecode":{instructions},"augment":{augmented},"source":{sources}}}"#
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
    let edges = [
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
    ];
    for i in 0..1_000_000 + edges.len() {
        for part in data.chunks_exact_mut(8) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            part.copy_from_slice(&seed.to_le_bytes());
        }
        data[0] = i as u8;
        let s = if i >= 1_000_000 {
            data[0] = exact_plan::Opcode::Number as u8;
            data[1..9].copy_from_slice(&edges[i - 1_000_000].to_le_bytes());
            &data[..9]
        } else {
            &data[..(seed >> 32) as usize % 33]
        };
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
