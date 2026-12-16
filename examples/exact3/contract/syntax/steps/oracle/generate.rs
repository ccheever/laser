use adapted::parser::{steps_hits, steps_skip};
fn next(x: &mut u64) -> usize {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x as usize
}
fn skips() {
    let sample = "size 1x1\nsize 2x2\nfont \"f\" = \"path\"\nsound \"a\"\nalways \"z\"\n  expect state v >= 1\ntest \"run\"\n  close\n";
    let expected = format!("{:?}", contract_syntax::parse_source_partial_raw(sample, 3));
    let answer = || format!("{:?}", adapted::parse_source_partial_raw(sample, 3));
    assert_eq!(expected, answer());
    let baseline = steps_hits();
    for (op, hits) in baseline.iter().enumerate() {
        assert!(*hits > 0, "missing K call for entry {op}");
    }
    let entries = u32::try_from(baseline.len()).unwrap();
    for op in 0..entries {
        steps_skip(op);
        assert_ne!(expected, answer(), "undetected skip {op}");
        assert_eq!(steps_hits()[op as usize], 0);
    }
    steps_skip(99);
    println!("{entries} adapter skips rejected");
    for op in 0..entries {
        steps_ffi::change_reply(op);
        assert_ne!(expected, answer(), "unused K reply for entry {op}");
        assert!(steps_hits()[op as usize] > 0);
    }
    steps_ffi::change_reply(99);
    println!("{entries} altered K replies detected");
}
fn main() {
    adapted::parser::steps_count_limits();
    skips();
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let lines = std::fs::read_to_string("lines.txt").unwrap();
    let lines: Vec<_> = lines.lines().collect();
    let mut seed = 1017;
    let mut bad = 0;
    let mut invalid = 0;
    let mut bytes = [0; 12];
    let mut loans = [0; 8];
    let mut token = [0; 11];
    token[0] = 9;
    for i in 0..count {
        let x = next(&mut seed);
        let y = next(&mut seed);
        let w = x % 1003;
        let line = lines[y % lines.len()];
        let extra = [
            "",
            " 1",
            " x",
            " false",
            " ,",
            " \"é\"",
            "\n  close",
            "\n  seed 2",
            "\n  expect state f == []",
            "\n  clock held 1s",
        ];
        let sep = if i % 3 == 0 { "\r\n" } else { "\n" };
        let body = match x % 10 {
            0 => format!(
                "request POST \"/{i}\" {{\"k\":[{},-1.0,{}]}}",
                x % 100,
                y % 10
            ),
            1 => format!("tap midi \"in\" {:02x} {:02x}", x & 255, y & 255),
            2 => format!(
                "expect layout \"x\" y >= layout \"z\" x - {w} within {}",
                y % 50
            ),
            3 => format!("perf\n    {line}"),
            4 => format!("expect sound has \"x\" at {w} pan -{}", y % 10),
            5 => format!(
                "tap \"x\" mediasession \"{}\" {w}",
                ["play", "seekto", "seekbackward", "bad"][y % 4]
            ),
            _ => format!("{line}{}", extra[(y >> 16) % extra.len()]),
        };
        let src = format!(
            "seed {i}{sep}sound \"s{i}\"{sep}always \"check{i}\"{sep}  expect state n >= -{w}{sep}font \"f{i}\"{sep}  {w} = \"{y}\"{sep}test \"run{i}\" on web{sep}  {body}{sep}"
        );
        let stock = contract_syntax::parse_source_partial_raw(&src, 19);
        let actual = adapted::parse_source_partial_raw(&src, 19);
        if stock.is_err() {
            bad += 1
        }
        assert_eq!(
            format!("{stock:?}"),
            format!("{actual:?}"),
            "seed 1017 case {i}: {src:?}"
        );
        bytes[..8].copy_from_slice(&x.to_le_bytes());
        bytes[8..].copy_from_slice(&(y as u32).to_le_bytes());
        let b = &bytes[..i % 13];
        let r = steps_ffi::cs_steps_parse(
            0,
            0,
            0,
            &token,
            b,
            &[],
            &[],
            &mut loans,
            &mut [],
            &mut [],
            &mut [],
            &mut [],
            &mut [],
            &mut [],
            &mut [],
            &mut [],
            &mut [],
            &mut [],
        )
        .unwrap();
        let err = std::str::from_utf8(b).is_err();
        if err {
            invalid += 1
        }
        assert_eq!(err, r.status == 1, "seed 1017 UTF-8 sample {i} {b:?}");
    }
    let hits = steps_hits();
    println!(
        "seed 1017 inputs {count} refusals {bad} utf8 {count} invalid {invalid} hits {hits:?}"
    );
    assert!(hits[..6].iter().all(|n| *n >= count));
}
