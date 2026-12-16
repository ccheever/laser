// Cross-check the same ABI that supplies the scanner to the integrated tests.
include!("abi/scanner.rs");
use contract_syntax::lex_raw::scan_raw;

fn main() {
    let mut seed = 0x1223_1259_1261u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize
    };
    let parts = [
        "",
        "\u{feff}",
        "\r",
        "\r\n",
        "\n",
        "\0",
        " ",
        "  ",
        "\t",
        "1.2",
        "14px",
        "#fff",
        "-",
        "--foo=",
        "a-b",
        "😀",
        "é",
        "变量",
        "view:",
        "component App:",
        "?",
        "?",
        "/-",
        "//x",
        "...",
        "(",
        ")",
        "{",
        "}",
        "[",
        "]",
        "===",
        "!==",
        "=>",
        "->",
        "\"a\\\"b\"",
        "`a${x}`",
        "`a${`b${c}`}`",
        "`",
        "\"",
        "\u{1f}",
        "state ",
        "1e-8",
        "1.2rem",
        "*",
        "==",
        "#",
        "x.1",
        "1..4",
        "12ms",
        "-apple-x=",
        "\\",
        "?:",
        "0",
        ":",
    ];
    let mut data = Vec::new();
    let mut stack = vec![];
    let mut words = vec![];
    let mut inputs = 0;
    let mut invalid = 0;
    let mut tokens = 0u64;
    for i in 0..1_000_000 {
        data.clear();
        for _ in 0..next() % 14 {
            data.extend_from_slice(parts[next() % parts.len()].as_bytes());
        }
        if i % 23 == 0 {
            data.push((i % 256) as u8)
        }
        if i % 100_000 == 99999 {
            data.extend(std::iter::repeat_n(b'a', 65_536));
        }
        stack.resize(data.len() + 1, 0);
        words.resize(5 * data.len(), 0);
        let got = ffi::cs_scan_raw(&data, &mut words, &mut stack).unwrap();
        match std::str::from_utf8(&data) {
            Ok(s) => {
                let expected = scan_raw(s);
                assert_eq!(
                    (
                        got.status,
                        got.progress as usize,
                        got.count as usize,
                        got.remaining as usize
                    ),
                    (0, s.len(), expected.len(), s.len() - expected.len()),
                    "input {i} {s:?}"
                );
                for (t, r) in expected.iter().zip(words.chunks_exact(5)) {
                    assert_eq!(
                        r,
                        [t.kind as u32, t.start, t.end, t.line, t.col],
                        "input {i} {s:?}"
                    );
                }
                tokens += expected.len() as u64;
            }
            Err(e) => {
                invalid += 1;
                assert_eq!(
                    (got.status, got.progress as usize, got.count),
                    (1, e.valid_up_to(), 0),
                    "input {i} {data:?}"
                );
            }
        }
        inputs += 1;
    }
    println!(
        "{{\"inputs\":{},\"invalid\":{invalid},\"tokens\":{tokens}}}",
        inputs
    );
}
