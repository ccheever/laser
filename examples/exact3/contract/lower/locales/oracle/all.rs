use std::io::{self, BufRead};
fn main() {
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
