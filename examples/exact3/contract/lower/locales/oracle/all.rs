use std::io::{self, BufRead};
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--projection") {
        return projection();
    }
    if std::env::args().nth(1).as_deref() == Some("--rtl") {
        return directions();
    }
    let mut buf = vec![0; 8192];
    let mut max = 0;
    for tag in io::stdin().lock().lines() {
        let tag = tag.unwrap();
        let expected = contract_lower::formats::record(&tag);
        let n = cl_ffi::cl_formats_record(tag.as_bytes(), &mut buf).unwrap() as usize;
        assert_eq!(&buf[..n], expected.as_bytes(), "{tag}");
        assert!(n <= 4096, "record needs more batch space for {tag}");
        assert_eq!(
            cl_ffi::cl_formats_record(tag.as_bytes(), &mut buf[..n - 1]).unwrap(),
            u32::MAX
        );
        max = max.max(n);
        println!("{tag}\t{n}\t{max}");
    }
}

// Additional native coverage of the likely-script data and extension parser.
fn directions() {
    let dir = icu_locale::LocaleDirectionality::new_extended();
    let mut total = 0;
    let mut misses = 0;
    let mut compare = |tag: &str| {
        let expected = tag
            .parse::<icu_locale::Locale>()
            .ok()
            .is_some_and(|l| dir.is_right_to_left(&l.id));
        let got = cl_ffi::cl_strings_rtl(tag.as_bytes()).unwrap();
        total += 1;
        if got != expected {
            if misses < 30 {
                eprintln!("{tag}: K {got}, Rust {expected}");
            }
            misses += 1;
        }
    };
    for a in 'a'..='z' {
        for b in 'a'..='z' {
            compare(&format!("{a}{b}"));
            for c in 'a'..='z' {
                compare(&format!("{a}{b}{c}"));
            }
            for language in ["und", "uz", "pa", "az", "ar", "qaa", "ff", "ckb", "ku"] {
                compare(&format!("{language}-{a}{b}"));
            }
        }
    }
    let parts = [
        "",
        "a",
        "9",
        "x",
        "t",
        "u",
        "en",
        "DE",
        "1a",
        "a1",
        "abc",
        "123",
        "1901",
        "Latn",
        "Arab",
        "variant",
        "abcdefgh",
        "123456789",
    ];
    for a in parts {
        for b in parts {
            for c in parts {
                compare(&format!("ar-{a}-{b}-{c}"));
            }
        }
    }
    assert_eq!(misses, 0);
    println!("{total}");
}

// Exercise the byte boundary that has no invalid-UTF-8 counterpart in &str.
// Use an ordinary attribute name so valid rows never trigger time policy.
fn projection() {
    let mut state = 0x7903_a481_0363_c43du64;
    let mut total = 0usize;
    for i in 0..1_000_000u32 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut bytes = state.to_le_bytes().to_vec();
        let kind = if i % 3 == 0 {
            (i % 256) as u8
        } else {
            (i % 5) as u8
        };
        if i % 2 == 0 {
            bytes.truncate((state as usize >> 16) % 9);
        }
        if i % 7 == 0 {
            bytes.fill((i % 128) as u8);
        }
        if i % 11 == 0 && kind != 1 && kind != 2 {
            bytes.clear();
        }
        let mut row = Vec::new();
        let mut name = vec![b'z'];
        if i % 17 == 0 {
            name.push((state >> 32) as u8);
        }
        let length = u32::try_from(bytes.len()).unwrap();
        let declared = match i % 29 {
            0 => u32::MAX,
            1 => length + 1,
            _ => length,
        };
        row.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        row.extend(declared.to_le_bytes());
        row.push(kind);
        row.extend(&name);
        row.extend(&bytes);
        let ok = std::str::from_utf8(&name).is_ok()
            && declared == length
            && match kind {
                0 | 3 | 4 => bytes.is_empty(),
                1 => std::str::from_utf8(&bytes).is_ok(),
                2 => length == 8,
                _ => false,
            };
        let got = cl_ffi::cl_live_time_check(b"div", &row, &mut []).unwrap();
        assert_eq!(got, if ok { 0 } else { u64::MAX }, "row {i}: {row:?}");
        total += 1;
    }
    println!("{total}");
}
