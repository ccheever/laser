use super::*;
use contract_syntax::{Attr, Expr, Span};

fn pick<'a>(seed: &mut u64, values: &'a [&str]) -> &'a str {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    values[(*seed >> 32) as usize % values.len()]
}

#[test]
fn generated() {
    let mut seed = 0x9de711u64;
    let names = [
        "width",
        "font",
        "margin",
        "border",
        "border-color",
        "padding",
        "gap",
        "row-gap",
        "columns",
        "column-count",
        "column-rule-width",
        "color",
        "font-size",
        "line-height",
        "1",
        "é",
        "-exact-label",
        "-",
        "__",
        "",
        "x1",
        "if",
        "_a",
        "foo-",
        "animation-name",
        "animation-duration",
        "inset",
        "top",
        "flex",
        "flex-grow",
    ];
    let terms = [
        "123",
        "0",
        "01.",
        ".4",
        "1.2.3",
        "",
        " ",
        "12px",
        "A;B",
        "(a;b)",
        "x! important",
        "'a;z'",
        "'\";a'",
        "2 !important",
        "65535",
        "65536",
        "0.1",
        "url(data:;a(b;))",
        "(",
        "",
        "\n\r",
        "\u{2003}",
        "\u{a0}",
        "a\0b",
        "x\u{7f}",
        "😀",
        "10.0",
        "9",
        "\\\\",
        "\"a\\\"; \"",
        "calc(\n1; 0)",
        "important",
    ];
    let colours = [
        "red",
        "BLUE",
        "rebeccapurple",
        "-exact-label",
        "transparent",
        "white",
        "currentColor",
        "",
        "rgb(0,0,0)",
        "rgba(0,0,0,0)",
        "oklab(50% 0.1 0.1)",
        "#abc",
        " #FFFFFF ",
        "#fff",
        "rgb(255, 255, 255)",
        "red,blue",
        "hwb(30 20% 5%)",
        "none",
        "navy",
        "color(display-p3 1 1 1)",
    ];
    let mut a = Attr {
        name: "style".into(),
        value: Expr::None(Span::default()),
        span: Span::default(),
        written: true,
    };
    let mut dst = vec![0u8; 65536];
    let mut literals = 0;
    let mut checked = 0u32;
    for i in 0..1_000_000u32 {
        let mut s = String::new();
        for j in 0..(i % 4) {
            if j != 0 {
                s.push(';')
            }
            s += pick(&mut seed, &names);
            s += pick(&mut seed, &[":", " : ", ":\n", ":", ":", " :\t", "", ": "]);
            s += pick(&mut seed, &terms);
            if i % 7 == 1 {
                s += pick(&mut seed, &terms)
            }
        }
        if i % 4 == 0 {
            s += pick(&mut seed, &names)
        }
        if i < 256 {
            s = format!("color:{}", char::from(i as u8))
        }
        if i == 256 {
            s = format!("x:{}a;b{}", "(".repeat(4096), ")".repeat(4096))
        }
        a.value = Expr::Str(s, Span::default());
        let want = crate::lint::unknown_attr("text", &a);
        let raw = crate::diagnostics_rows::attribute("text", &a, None);
        let n = cd_ffi::cl_diagnostics(2, &raw, &mut dst).unwrap() as usize;
        assert!(n <= dst.len(), "style {i} {a:?}");
        assert_eq!(
            std::str::from_utf8(&dst[..n]).unwrap(),
            format!("{}\0{}", want.id, want.message),
            "style {i} {a:?}"
        );
        let left = pick(&mut seed, &colours);
        let right = pick(&mut seed, &colours);
        let v = match i % 10 {
            0 => format!("light-dark({left},{right})"),
            1 if i % 20 == 1 => format!("\u{2003}LiGht-DarK({left},{left})\t"),
            1 => format!("LiGht-DarK({left},{left})"),
            2 => format!(
                "rgb({} {} {} / {}%)",
                seed & 255,
                (seed >> 8) & 255,
                (seed >> 16) & 255,
                seed % 101
            ),
            3 => format!("#{:08x}", seed as u32),
            4 => format!(
                "{}({})",
                pick(&mut seed, &["oklab", "rgb", "var", "hsl", "lch", "hwb"]),
                pick(&mut seed, &terms)
            ),
            5 => format!(
                "{}({} {} {} / {})",
                pick(&mut seed, &["rgba", "hsl", "hwb", "lab", "oklch"]),
                seed % 480,
                seed % 127,
                seed % 23,
                pick(&mut seed, &terms)
            ),
            6 => format!("light-dark({left},light-dark({right},{left}))"),
            7 => format!("color(display-p3 0.2 0.3 0.4 / .{})", seed % 9999),
            _ => left.into(),
        };
        let expected = literal_colour(&v);
        let n = cd_ffi::cl_diagnostics(26, v.as_bytes(), &mut dst).unwrap();
        assert_eq!((n, dst[0]), (1, expected as u8), "colour {i} {v:?}");
        literals += u32::from(expected);
        let mut malformed = [0u8; 48];
        malformed[0] = i as u8;
        malformed[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        malformed[8..16].copy_from_slice(&seed.to_le_bytes());
        assert_eq!(
            cd_ffi::cl_diagnostics(8 + i % 11, &malformed, &mut dst).unwrap(),
            u32::MAX - 1,
            "tree {i} {malformed:?}"
        );
        let mut invalid = seed.to_le_bytes();
        invalid[i as usize % 8] = 255;
        assert_eq!(
            cd_ffi::cl_diagnostics(26, &invalid, &mut dst).unwrap(),
            u32::MAX - 1,
            "utf8 {i} {invalid:?}"
        );
        checked += 1;
    }
    std::fs::write(
        std::env::var("CD_GENERATED").unwrap(),
        format!("{} {checked} {literals}", 0x9de711u64),
    )
    .unwrap();
}
