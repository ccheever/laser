// The check inserts the pinned build.rs body at this marker. Only its
// environment, filesystem and stdout are replaced by in-memory loans.
mod linux;
const FONT: &str = "fonts/born2bsportyv2-16.bdf";
fn stock(text: &str) -> String {
    use std::fmt::Write;
    // STOCK_BODY
    out
}
fn main() {
    use std::fmt::Write;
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
    std::panic::set_hook(Box::new(|_| {}));
    for i in 0..1_000_000 {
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
        let rust = std::panic::catch_unwind(|| stock(&input));
        let (text, ok) = match rust {
            Ok(t) => (t, true),
            Err(p) => (
                p.downcast_ref::<String>()
                    .cloned()
                    .unwrap_or_else(|| p.downcast_ref::<&str>().unwrap().to_string()),
                false,
            ),
        };
        loop {
            let status = linux::lx_compile_font(input.as_bytes(), &mut table, &mut output)
                .unwrap_or_else(|e| panic!("{i} {input:?} {e:?}"));
            let size = status as u32 as usize;
            match status >> 32 {
                1 => table.resize(size, 0),
                2 => output.resize(size, 0),
                tag => {
                    let got = std::str::from_utf8(&output[..size]).unwrap();
                    assert_eq!((got, tag == 0), (text.as_str(), ok), "font {i} {input:?}");
                    if ok {
                        success += 1;
                    } else {
                        refused += 1;
                    }
                    break;
                }
            }
        }
    }
    println!("{{\"outputs\":{success},\"refused\":{refused}}}");
}
