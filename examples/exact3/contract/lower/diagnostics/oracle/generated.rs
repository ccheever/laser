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

// Whole parsed files and checked roots, independently of the malformed row
// tests. Change both the source coordinates and the values seen by visitors.
#[test]
fn generated_trees() {
    const SEED: u64 = 0x3214567e;
    let mut seed = SEED;
    let mut files = [
        "text \"x\" color=\"red\"",
        "column border=\"bad\"",
        "button \"b\" click=\"value\"",
        "column style=\"border:1px\"",
        "exact-camera width=\"bad\"",
    ].map(|body| contract_syntax::parse(&format!("component App\n  view\n    text \"root\" color=\"red\"\ncomponent Spare\n  view\n    {body}\n")).unwrap());
    let mut view = crate::DeclaredView::default();
    view.props.insert("width".into(), "string".into());
    let views = BTreeMap::from([("exact-camera".into(), view)]);
    let apps=[
        "component App\n  view\n    text \"label\" color=\"red\"\n",
        "component App\n  view\n    view navigationKey=\"root\" navigationBack=\"b\"\n      column navigationKey=\"route\"\n        button \"back\" id=\"b\"\n",
        "component App\n  view\n    column line-height=80\n      text \"title\" color=\"blue\"\n",
        include!("clock_case.rs"),
    ].map(|s| contract_syntax::parse(s).unwrap());
    let mut roots = apps
        .iter()
        .map(|f| contract_types::check(f, crate::tags::style).unwrap())
        .collect::<Vec<_>>();
    let cx = crate::cx::LowerCx::default();
    let styles = TextStyles::new();
    let mut count = 0;
    for i in 0..1_000_000u32 {
        let v = pick(
            &mut seed,
            &[
                "bad",
                "1px solid red",
                "notacolor",
                "light-dark(red, red)",
                "blue",
                "transparent",
                "columns:65536",
                "",
                "12px",
            ],
        );
        let file = &mut files[(seed >> 32) as usize % 5];
        for component in &mut file.components {
            let Node::Element { attrs, span, .. } = &mut component.view[0] else {
                panic!()
            };
            span.line = i + 1;
            let a = &mut attrs[0];
            a.span.line = i + 1;
            a.value = Expr::Str(v.into(), a.span);
        }
        let (got, want) = match i % 4 {
            0 => (crate::cd_lint::lint(file), crate::lint::lint(file)),
            1 => (
                crate::cd_lint::lint_with_views(file, &views),
                crate::lint::lint_with_views(file, &views),
            ),
            2 => (
                crate::cd_lint::lint_unused(file),
                crate::lint::lint_unused(file),
            ),
            _ => (
                crate::cd_lint::lint_unused_with_views(file, Some(&views)),
                crate::lint::lint_unused_with_views(file, Some(&views)),
            ),
        };
        assert_eq!(got, want, "lint {i} {file:?}");

        let k = (seed >> 24) as usize % 4;
        let c = &mut roots[k];
        let Node::Element {
            attrs,
            span,
            children,
            ..
        } = &mut c.expanded.root.view[0]
        else {
            panic!()
        };
        span.line = i + 1;
        if k == 0 {
            attrs[0].span.line = i + 1;
            attrs[0].value = Expr::Str(format!("#{:06x}", seed & 0xffffff), attrs[0].span);
        } else if k == 1 {
            let name = pick(&mut seed, &["", "b", "é", "back", "different"]);
            attrs[1].value = Expr::Str(name.into(), *span);
            let Node::Element { children, .. } = &mut children[0] else {
                panic!()
            };
            let Node::Element { attrs, .. } = &mut children[0] else {
                panic!()
            };
            let id = if seed & 4 == 0 { "b" } else { name };
            attrs[0].value = Expr::Str(id.into(), *span);
        }
        let mut prior = vec![];
        if i % 2 != 0 {
            let n = if i % 101 == 1 {
                21
            } else {
                (seed >> 12) as usize % 4
            };
            for j in 0..n {
                let id = pick(
                    &mut seed,
                    &[
                        "lower-symbol-platform",
                        "lower-count-plural",
                        "lower-symbol-alias",
                        "lower-header-unplaced",
                    ],
                );
                prior.push(LowerError {
                    id,
                    message: format!("{} is blank on web too", j % 3),
                    span: *span,
                });
            }
        }
        let got = schedule::run(20 + i % 2, &cx, c, &styles, prior.clone());
        let want = if i % 2 == 0 {
            warnings(c)
        } else {
            with_text_styles(&cx, c, &styles, prior)
        };
        assert_eq!(got, want, "warnings {i} template {k} seed {seed}");
        count += 1;
    }
    std::fs::write(
        std::env::var("CD_TREES").unwrap(),
        format!("{SEED} {count}"),
    )
    .unwrap();
}

#[test]
fn generated_limits() {
    use crate::diagnostics_rows::{capacity, word};
    let max = u32::MAX as usize;
    assert_eq!(word(max), u32::MAX);
    if let Some(over) = max.checked_add(1) {
        assert!(std::panic::catch_unwind(|| word(over)).is_err());
    }
    assert_eq!(capacity(256), Some(512));
    assert_eq!(capacity(max - 3), Some(max - 2));
    assert_eq!(capacity(max - 2), None);
    assert_eq!(capacity(max), None);
    for s in [
        format!("color:{}a;b{};top:3", "(".repeat(70000), ")".repeat(70000)),
        "margin:2;".repeat(3000),
    ] {
        let mut f =
            contract_syntax::parse("component App\n  view\n    text \"x\" style=\"a\"\n").unwrap();
        let Node::Element { attrs, .. } = &mut f.components[0].view[0] else {
            panic!()
        };
        attrs[0].value = Expr::Str(s, attrs[0].span);
        assert_eq!(crate::cd_lint::lint(&f), crate::lint::lint(&f));
    }
    let items = (0..4096)
        .map(|i| LowerError {
            id: "lower-symbol-platform",
            message: format!("item {i}"),
            span: Span::default(),
        })
        .collect::<Vec<_>>();
    assert_eq!(
        schedule::selected(items.clone(), 23),
        crate::error::distinct_errors(items, usize::MAX)
    );
}
