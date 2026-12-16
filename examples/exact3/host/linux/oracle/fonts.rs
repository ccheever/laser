// The check inserts the pinned build.rs body at this marker. Only its
// environment, filesystem and stdout are replaced by in-memory loans.
mod linux;
const FONT: &str = "fonts/born2bsportyv2-16.bdf";
fn stock(text: &str) -> String {
    use std::fmt::Write;
    // STOCK_BODY
    out
}
// The stock outcome: the emitted source, or the panic text.
fn outcome(input: &str) -> (String, bool) {
    match std::panic::catch_unwind(|| stock(input)) {
        Ok(t) => (t, true),
        Err(p) => (
            p.downcast_ref::<String>()
                .cloned()
                .unwrap_or_else(|| p.downcast_ref::<&str>().unwrap().to_string()),
            false,
        ),
    }
}

// K's refusal of a table it cannot write: its output is at most u32::MAX
// bytes, where stock Rust writes any size.
const TOO_LARGE: &str =
    "the glyph table is larger than 4 GiB (4294967295 bytes), the most this port writes";

// K's outcome with an output limit in bytes, growing its loans on request.
fn compile(input: &str, limit: u64, table: &mut Vec<u32>, output: &mut Vec<u8>) -> (String, bool) {
    loop {
        let status = linux::lx_compile_font_within(input.as_bytes(), limit, table, output)
            .unwrap_or_else(|e| panic!("{input:?} {e:?}"));
        let size = status as u32 as usize;
        match status >> 32 {
            1 => table.resize(size, 0),
            2 => output.resize(size, 0),
            tag => {
                let got = std::str::from_utf8(&output[..size]).unwrap().to_string();
                return (got, tag == 0);
            }
        }
    }
}

// The limit rows of one font: at the stock length and one byte under it,
// and at no bytes at all, where every refusal Rust makes still comes first.
fn limits(text: &str, ok: bool) -> Vec<(u64, String, bool)> {
    let mut rows = vec![];
    if ok {
        let len = text.len() as u64;
        rows.push((len, text.to_string(), true));
        rows.push((len - 1, TOO_LARGE.to_string(), false));
    }
    rows.push((0, if ok { TOO_LARGE.to_string() } else { text.to_string() }, false));
    rows
}

fn hex(s: &str) -> String {
    let mut out = String::from("x");
    for b in s.as_bytes() {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

// Fonts on each side of every refusal and every diagnostic field, for the
// K replay: the first rows of the generator follow these.
const CURATED: &[&str] = &[
    "FONT_ASCENT 1\nBITMAP\n1ffffffff\n",
    "FONT_ASCENT 1\nBITMAP\nffffffff\nENDCHAR\n",
    "FONT_ASCENT 1\nBITMAP\n000000000\n",
    "FONT_ASCENT 1\nBITMAP\n\n",
    "FONT_ASCENT 1\nBITMAP\nG\n",
    "FONT_ASCENT 1\nBITMAP\n+\n",
    "FONT_ASCENT 1\nBITMAP\n+f\nENDCHAR\n",
    "FONT_ASCENT 1\nBBX 1 1 2147483632 0\nBITMAP\n80\n",
    "FONT_ASCENT 1\nBBX 1 1 2147483631 0\nBITMAP\n80\n",
    "FONT_ASCENT 1\nBBX 1 1 16 0\nBITMAP\n80\n",
    "FONT_ASCENT 1\nBBX 1 1 15 0\nBITMAP\n80\nENDCHAR\n",
    "  FONT_ASCENT 2\n\tFONT_DESCENT 1\n ENCODING 65\n DWIDTH 3 0\n BBX 2 2 0 0\n BITMAP\n C0\n 40\n ENDCHAR\n",
    "ENCODING -2\nENDCHAR\nENCODING -1\nENDCHAR\n",
    "ENCODING -1\nENDCHAR\nENCODING -1\nENDCHAR\n",
    "ENCODING 0\nENDCHAR\nENCODING 3\nENDCHAR\nENCODING 5\nENDCHAR\n",
    "ENCODING 0\nENDCHAR\nENCODING 5\nENDCHAR\nENCODING 3\nENDCHAR\n",
    "ENCODING 7\nENDCHAR\nENCODING 7\nENDCHAR\nENCODING 8\nENDCHAR\n",
    "ENCODING x\n",
    "FONT_ASCENT\n",
    "FONT_DESCENT 2147483648\n",
    "DWIDTH -\n",
    "BBX 1 2 3\n",
    "BBX 1 ? 0 0\n",
    "FONT_ASCENT 1\nENCODING 171\nBBX 17 1 0 0\nBITMAP\n8000\n",
    "FONT_ASCENT 1\nENCODING 1114111\nBBX 1 1 -1 0\nBITMAP\n8000\n",
    "FONT_ASCENT 1\nENCODING 10\nBBX 16 1 0 0\nBITMAP\n8000\nENDCHAR\n",
    "BITMAP\n",
    "FONT_ASCENT 1\nFONT_DESCENT -1\nBITMAP\n",
    "FONT_ASCENT 1\n",
    "FONT_ASCENT 13\nFONT_DESCENT 5\nBBX 65 -2147483648 -5 -5\nBITMAP\nENDCHAR\n",
    "FONT_ASCENT 1\nBBX 1 0 0 -2147483646\nBITMAP\n0\n",
    "FONT_ASCENT 2147483647\nFONT_DESCENT 1\nENDCHAR\n",
    "FONT_ASCENT 13\nFONT_DESCENT 5\nENCODING 32\nENDCHAR\n",
    "FONT_ASCENT 3\nFONT_DESCENT 1\nENCODING 33\nDWIDTH 255 0\nBBX 4 2 1 0\nBITMAP\nF0\n90\n12\nENDCHAR\nENCODING 32\nDWIDTH -4 0\nENDCHAR\n",
    // A glyph past 4 GiB of output, then a refusal Rust makes first.
    "FONT_ASCENT 2147483647\nBITMAP\nENDCHAR\nDWIDTH x\n",
    "FONT_ASCENT 2147483647\nBITMAP\n",
];

fn main() {
    use std::fmt::Write;
    let vectors = std::env::args().nth(1).as_deref() == Some("vectors");
    let mut seed = 0x9468e5b1u32;
    let mut next = |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % n
    };
    let mut input = String::new();
    let mut table = vec![0; 128];
    let mut output = vec![0; 512];
    let mut success = 0;
    let mut refused = 0;
    let mut limited = 0;
    std::panic::set_hook(Box::new(|_| {}));
    if vectors {
        for src in CURATED {
            let (text, ok) = outcome(src);
            println!("font {} {} {}", hex(src), u8::from(ok), hex(&text));
            for (limit, want, accept) in limits(&text, ok) {
                println!("fontcap {} {limit} {} {}", hex(src), u8::from(accept), hex(&want));
            }
        }
    }
    let total = if vectors { 120 } else { 1_000_000 };
    for i in 0..total {
        input.clear();
        let ascent = next(20);
        let descent = next(5);
        writeln!(input, "FONT_ASCENT {ascent}\r\nFONT_DESCENT {descent}").unwrap();
        let start = next(128);
        let count = next(4) + 1;
        for j in 0..count {
            let code = if next(12) == 0 {
                next(40) as i32 - 5
            } else {
                (start + count - j) as i32
            };
            let advance = next(280) as i32 - 10;
            let x = if next(6) == 0 { next(21) as i32 - 2 } else { 0 };
            let y = next(30) as i32 - 12;
            let h = if next(32) == 0 {
                i32::MIN
            } else {
                next(24) as i32
            };
            let w = next(20);
            writeln!(
                input,
                "ENCODING {code}\nDWIDTH {advance} 0\nBBX {w} {h} {x} {y}"
            )
            .unwrap();
            if next(4) == 0 {
                input.push_str(
                    [
                        "BBX 1 ? 0 0",
                        "ENCODING 2147483648",
                        "DWIDTH \0",
                        "FONT_ASCENT",
                        "FONT_DESCENT --3",
                        "BBX 3 1 2147483647 0",
                        "ENCODING -1",
                        "BBX -1 2 1 -2147483648",
                    ][next(8) as usize],
                );
                input.push('\n');
            }
            if next(7) != 0 {
                input.push_str("BITMAP\n");
                for _ in 0..next(6) {
                    if next(4) == 0 {
                        let token = [
                            "",
                            "0",
                            " ",
                            "G",
                            "+",
                            "+f",
                            "000000000",
                            "1ffffffff",
                            "FFFFFFFF",
                            "AB CD",
                            "🐾",
                            "12\r",
                            "BITMAP",
                            "DWIDTH +5",
                            "FONT_DESCENT -7",
                            "ENDCHAR",
                        ][next(16) as usize];
                        writeln!(input, "{token}").unwrap();
                    } else {
                        writeln!(input, "{:04x}", next(65536)).unwrap();
                    }
                }
            }
            if next(9) != 0 {
                input.push_str("ENDCHAR\n");
            }
        }
        if next(2) == 0 {
            input.pop();
        }
        let (text, ok) = outcome(&input);
        if vectors {
            println!("font {} {} {}", hex(&input), u8::from(ok), hex(&text));
            for (limit, want, accept) in limits(&text, ok) {
                println!("fontcap {} {limit} {} {}", hex(&input), u8::from(accept), hex(&want));
            }
            continue;
        }
        let got = compile(&input, u64::from(u32::MAX), &mut table, &mut output);
        assert_eq!(got, (text.clone(), ok), "font {i} {input:?}");
        if ok {
            success += 1;
        } else {
            refused += 1;
        }
        // The same font under smaller limits: both sides of the stock
        // length, none at all, and one drawn at random below the length.
        let mut cases = limits(&text, ok);
        let len = text.len() as u64;
        let random = u64::from(next(u32::try_from(len.max(1)).unwrap()));
        cases.push(if ok {
            (random, TOO_LARGE.to_string(), false)
        } else {
            (random, text.clone(), false)
        });
        for (limit, want, accept) in cases {
            let got = compile(&input, limit, &mut table, &mut output);
            assert_eq!(got, (want, accept), "font {i} limit {limit} {input:?}");
            limited += 1;
        }
    }
    if vectors {
        return;
    }
    // A row of 2^30 digits is where 4 * len passes u32: one digit fewer
    // reaches the subtraction instead. Both sides read the same bytes.
    let mut large = 0;
    for digits in [(1usize << 30) - 1, 1 << 30] {
        let mut src = String::with_capacity(digits + 32);
        src.push_str("FONT_ASCENT 1\nBITMAP\n");
        src.extend(std::iter::repeat_n('0', digits));
        let (text, ok) = outcome(&src);
        let mut table = vec![0u32; 64];
        let mut output = vec![0u8; 256];
        let status = linux::lx_compile_font(src.as_bytes(), &mut table, &mut output).unwrap();
        let size = status as u32 as usize;
        let got = std::str::from_utf8(&output[..size]).unwrap();
        assert_eq!((got, status >> 32 == 0), (text.as_str(), ok), "row of {digits} digits");
        large += 1;
    }
    // At the build's own limit, K only: one glyph of 2^31-1 rows prints
    // about 6.4 GB, which stock Rust writes and K refuses (audit H2).
    // Its rows are never kept, so this needs no large loan.
    let mut over = 0;
    for src in [
        "FONT_ASCENT 2147483647\nBITMAP\nFONT_ASCENT 1\nENDCHAR\n",
        "0cA24339\nFONT_ASCENT 2147483647\x0c-2\nBITMAP\nBITMAP\x0c0\x0c11\nBBX  15 -3\x0c16 18\nFONT_ASCENT\x0c1\nENDCHAR\nC\n",
    ] {
        let mut table = vec![0u32; 64];
        let mut output = vec![0u8; 256];
        let got = compile(src, u64::from(u32::MAX), &mut table, &mut output);
        assert_eq!(got, (TOO_LARGE.to_string(), false), "{src:?}");
        assert!(table.len() <= 64 && output.len() <= 256, "a refused table took a loan");
        over += 1;
    }
    println!("{{\"outputs\":{success},\"refused\":{refused},\"limited\":{limited},\"gigabyte_rows\":{large},\"over_4gib\":{over}}}");
}
