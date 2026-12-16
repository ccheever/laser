// Cross-check the same ABI that supplies the scanner to the integrated tests.
include!("abi/scanner.rs");
use contract_syntax::lex_raw::scan_raw;
mod paged {
    use crate as vnext_ffi;
    use contract_syntax::lex_raw::{RawKind, RawToken};
    include!("adapter.rs");
}

fn main() {
    let mut seed = 0x1223_1259_1261u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed).unwrap()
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
    let mut paged_inputs = 0;
    let mut retries = 0;
    for i in 0..1_000_020 {
        data.clear();
        for _ in 0..next() % 14 {
            data.extend_from_slice(parts[next() % parts.len()].as_bytes());
        }
        if i % 23 == 0 {
            data.push(u8::try_from(i % 256).unwrap())
        }
        if i % 100_000 == 99999 {
            data.extend(std::iter::repeat_n(b'a', 65_536));
        }
        if (1_000_000..1_000_010).contains(&i) {
            data.clear();
            for _ in 0..(128 + i % 10) {
                data.extend_from_slice(b"`${");
            }
            data.push(b'x');
            for _ in 0..(128 + i % 10) {
                data.extend_from_slice(b"}`");
            }
            retries += 1;
        }
        if i >= 1_000_010 {
            data.clear();
            data.extend_from_slice(". 3.5\n".repeat(4097 + i % 10).as_bytes());
        }
        stack.resize(data.len() + 1, 0);
        words.resize(5 * data.len(), 0);
        let got = ffi::cs_scan_raw(&data, &mut words, &mut stack).unwrap();
        match std::str::from_utf8(&data) {
            Ok(s) => {
                let expected = scan_raw(s);
                let actual = paged::scan_raw(s);
                assert_eq!(actual, expected, "paged input {i} {s:?}");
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
                let page = ffi::cli_vnext_page(&data, 0, 1, 1, 0, &mut [], &mut []).unwrap();
                assert_eq!(
                    (page.status, usize::try_from(page.pos).unwrap(), page.count),
                    (1, e.valid_up_to(), 0),
                    "paged input {i} {data:?}"
                );
                assert_eq!(
                    (got.status, got.progress as usize, got.count),
                    (1, e.valid_up_to(), 0),
                    "input {i} {data:?}"
                );
            }
        }
        paged_inputs += 1;
        inputs += 1;
    }
    println!(
        "{{\"inputs\":{},\"invalid\":{invalid},\"tokens\":{tokens},\"paged_inputs\":{paged_inputs},\"deep_templates\":{retries}}}",
        inputs
    );
}
