// Snapshot 006, session/api kind 6. Compare each operation with the same Rust
// operation before measuring what a second parse does to an existing Value.
use serde_json::{Value, from_slice, to_string};

fn print_bits(x: f64, json: bool) -> String {
    let mut dst = [0; 350];
    let n = base_display(x.to_bits(), false, json, &mut dst).unwrap();
    assert!(n > 0, "base_display({x:?}, json={json}) = {n}");
    let text = std::str::from_utf8(&dst[..n as usize]).unwrap();
    let expected = if json {
        to_string(&x).unwrap()
    } else {
        x.to_string()
    };
    assert_eq!(
        text,
        expected,
        "base_display bits={:016x} json={json}",
        x.to_bits()
    );
    expected
}

fn exact(s: &str) -> f64 {
    let expected = s.parse::<f64>().unwrap();
    let mut bits = [0];
    let status = base_float(s.as_bytes(), false, &mut bits).unwrap();
    assert_eq!(
        (status, bits[0]),
        (0, expected.to_bits()),
        "base_float({s})"
    );
    expected
}

fn via_json(s: &str) -> (f64, String) {
    let bytes = s.as_bytes();
    let expected: Value = from_slice(bytes).unwrap();
    let x = expected.as_f64().unwrap();
    let mut state = [0; 8];
    let tag = base_read_number(bytes, 0, &mut state).unwrap();
    let bits = u64::from(state[5]) | (u64::from(state[6]) << 32);
    // Our source numbers either use a fraction/exponent or exceed u64.
    assert!(expected.is_f64(), "{s}");
    assert_eq!(
        (tag, state[0] as usize, bits),
        (11, s.len(), x.to_bits()),
        "base_read_number({s})"
    );
    let mut tape = [0; 128];
    let mut dst = [0; 128];
    let n = base_json(bytes, &mut tape[..s.len()], &mut dst).unwrap();
    let want = to_string(&expected).unwrap();
    assert_eq!(n, want.len() as i64, "base_json({s})");
    assert_eq!(&dst[..n as usize], want.as_bytes(), "base_json({s})");
    (x, want)
}

// Emit independent Rust expectations for a small replay on all four builds.
// The full seeded differential below also calls each exported K function.
fn vector(out: &mut String, index: usize, s: &str) {
    use std::fmt::Write;
    let x = s.parse::<f64>().unwrap();
    let direct = to_string(&x).unwrap();
    let value = from_slice::<Value>(s.as_bytes()).unwrap();
    let canonical = to_string(&value).unwrap();
    let parsed = value.as_f64().unwrap().to_bits();
    writeln!(
        out,
        "\n@export_abi\npub fn test_base_session_{index}() -> bool:\n\tfacets no_gc, fuel"
    )
    .unwrap();
    writeln!(
        out,
        "\tlet exact: u64=0x{:016x}\n\tlet parsed: u64=0x{parsed:016x}",
        x.to_bits()
    )
    .unwrap();
    writeln!(out, "\treturn session_case(s: b{s:?}, exact:, printed: b{direct:?}, parsed:, canonical: b{canonical:?})").unwrap();
}

fn main() {
    let mut out = String::new();
    let mut index = 0;
    for s in [
        "26237218680.016754",
        "118446744073709551615",
        "118446744073709551615.0",
        "1.18446744073709551615e20",
        "26237218680.01675307002",
    ] {
        for sign in ["", "-"] {
            let text = format!("{sign}{s}");
            vector(&mut out, index, &text);
            index += 1;
            let x = exact(&text);
            let printed = print_bits(x, true);
            print_bits(x, false);
            let (first, canonical) = via_json(&text);
            let second = from_slice::<Value>(canonical.as_bytes())
                .unwrap()
                .as_f64()
                .unwrap();
            println!(
                "{text} FromStr={:016x} direct={printed} Value={:016x} canonical={canonical} reread={:016x}",
                x.to_bits(),
                first.to_bits(),
                second.to_bits()
            );
        }
    }

    let mut g = Seed(0x6a09e667f3bcc909);
    let mut count = 0;
    let mut changed = 0;
    while count < 1_000_000 {
        let x = f64::from_bits(g.next());
        if !x.is_finite() {
            continue;
        }
        print_bits(x, false);
        let json = print_bits(x, true);
        if count < 8 {
            vector(&mut out, index, &json);
            index += 1;
        }
        assert_eq!(exact(&json).to_bits(), x.to_bits(), "{json}");
        let (read, written) = via_json(&json);
        assert_eq!(read.to_bits() != x.to_bits(), written != json, "{json}");
        changed += usize::from(written != json);
        count += 1;
        if count == 199_900 || count == 1_000_000 {
            println!("{count} finite f64 prints, {changed} changed by Rust and K Value re-read");
        }
    }

    let mut g = Seed(0xbb67ae8584caa73b);
    let mut changes = [0usize; 2];
    let mut counts = [0usize; 2];
    let mut second_changes = 0;
    for i in 0..1_000_000 {
        let kind = i % 2;
        let mut s = String::with_capacity(96);
        if g.next() & 1 == 1 {
            s.push('-');
        }
        let digits = 21 + g.next() % 60;
        for j in 0..digits {
            if j == 1 && kind == 1 {
                s.push('.');
            }
            let d = if j == 0 || j + 1 == digits {
                1 + g.next() % 9
            } else {
                g.next() % 10
            };
            s.push((b'0' + d as u8) as char);
        }
        if kind == 1 && i % 4 == 3 {
            s.push_str(&format!("e{}", (g.next() % 601) as i32 - 300));
        }
        if i < 8 {
            vector(&mut out, index, &s);
            index += 1;
        }
        let x = exact(&s);
        let (first, canonical) = via_json(&s);
        counts[kind] += 1;
        changes[kind] += usize::from(x.to_bits() != first.to_bits());
        let second = from_slice::<Value>(canonical.as_bytes())
            .unwrap()
            .as_f64()
            .unwrap();
        second_changes += usize::from(first.to_bits() != second.to_bits());
    }
    std::fs::write(std::env::var_os("SESSION_VECTORS").unwrap(), out).unwrap();
    println!(
        "long integers and decimals {counts:?}, FromStr versus Value differences {changes:?}, changes on second Value parse {second_changes}"
    );
}
