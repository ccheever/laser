use super::*;
use crate::shorthands;
mod box_transform;
mod contain;
mod containment;
mod edits;
mod grid;
mod metrics;
mod overflow;
mod reference;

fn atom<'a>(seed: &mut u64, words: &[&'a str]) -> &'a str {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    words[(*seed >> 32) as usize % words.len()]
}

// The iterator may lend the same syntax repeatedly. Its logical byte count
// need not fit one range even when the projected text fits comfortably.
fn wide_stream() {
    let span = Span::point(1, 1);
    let attr = |name: &str, text: String| Attr {
        name: name.into(),
        value: Expr::Str(text, span),
        span,
        written: true,
    };
    let repeated = attr("other", "x".repeat(1 << 20));
    let last = attr("overflow", "clip auto".into());
    let attrs = || std::iter::repeat_n(&repeated, 4097).chain([&last]);
    let bytes: u64 = attrs()
        .map(|a| match &a.value {
            Expr::Str(s, _) => s.len() as u64,
            _ => unreachable!(),
        })
        .sum();
    assert!(bytes > u64::from(u32::MAX));
    let expected = overflow::Overflow::of(attrs(), "visible");
    let actual = crate::overflow::Overflow::of(attrs(), "visible");
    assert_eq!(expected.0, actual.0);
    assert_eq!(expected.may_scroll(), actual.may_scroll());
    assert_eq!(expected.may_scroll_y(), actual.may_scroll_y());
    assert_eq!(expected.scrolls_y(), actual.scrolls_y());

    // Reuse a range whose two interior axes must still borrow the right text.
    let pair = attr("overflow", format!("{}é auto", " ".repeat(65536)));
    let other = attr("other", "ignored".into());
    let attrs = [&pair, &other, &pair, &pair];
    let expected = overflow::Overflow::of(attrs, "visible");
    let actual = crate::overflow::Overflow::of(attrs, "visible");
    assert_eq!(expected.0, actual.0);
    eprintln!("wide stream {bytes} literal bytes");
}

#[test]
fn cross_check() {
    wide_stream();
    let mut seed = 0xd011_f00d_bace_1055;
    let at = Span::point(1, 3);
    let mut cx = crate::cx::LowerCx::default();
    cx.measures
        .push(("x".into(), exact_forma::Kind::Length, vec!["13px".into()]));
    let tag = tags::tag("view").unwrap();
    let lit = |s: &str| Expr::Str(s.into(), at);
    let attr = |key: &str, value| Attr {
        name: key.into(),
        value,
        span: at,
        written: true,
    };
    let limit = 1_000_000usize;
    for i in 0..limit {
        let ws = atom(
            &mut seed,
            &["", " ", "\t", "\n", "\u{2003}", "\x0c", "  ", "\r\n", "\0"],
        );
        let a = atom(
            &mut seed,
            &[
                "",
                "1",
                "0",
                "-0",
                "-1",
                "0.01",
                "100%",
                "0%",
                "1e-40",
                "1e100",
                "3.5px",
                "+2",
                "2em",
                "none",
                "auto",
                "initial",
                "unset",
                "AUTO",
                "content",
                "fit-content",
                "calc(2px + 3%)",
                "2fr",
                "é",
                "3px",
                "x",
            ],
        );
        let b = atom(
            &mut seed,
            &[
                "",
                "1",
                "0",
                "-1",
                "100%",
                "0%",
                "2px",
                "1e3",
                "x",
                "auto",
                "unset",
                "calc(1px + 2rem)",
                "medium",
                "large",
                "fit-content",
                "0.5",
            ],
        );
        let suffix = atom(
            &mut seed,
            &[
                "", "", "", "", " px", " 0", " 1", " 1 0", "()", "(x)", " 12%", " 1px", "%", "e0",
            ],
        );
        let s = format!("{a}{ws}{b}{suffix}");
        let v = lit(&s);
        macro_rules! same {
            ($l:expr,$r:expr) => {
                assert_eq!($l, $r, "case {i}, seed {seed:x}, input {s:?}")
            };
        }
        let mut extra_seed = seed;
        let token = atom(
            &mut extra_seed,
            &["true", "false", "TRUE", "False", "mixed", "", "\0", a, b],
        );
        let literal = lit(token);
        same!(
            reference::aria_bool_literal(&literal),
            super::aria_bool_literal(&literal)
        );
        let words = [token, atom(&mut extra_seed, &["false", "true", b]), a];
        same!(
            reference::aria_takes_bool(&words),
            super::aria_takes_bool(&words)
        );
        let template = Expr::Template(
            vec![
                TemplatePart::Text(a.into()),
                TemplatePart::Expr(if i % 3 == 0 {
                    Expr::None(at)
                } else {
                    v.clone()
                }),
                TemplatePart::Text(b.into()),
            ],
            at,
        );
        same!(
            reference::constant_text(&template),
            super::constant_text(&template)
        );
        let bits = |n: f64| {
            if n.is_nan() {
                f64::NAN.to_bits()
            } else {
                n.to_bits()
            }
        };
        let factors = |(x, y, basis): (f64, f64, String)| (bits(x), bits(y), basis);
        same!(
            reference::flex_longhands(&v).map(factors),
            super::flex_longhands(&v).map(factors)
        );
        same!(reference::flex_bounds(&v), super::flex_bounds(&v));
        same!(
            reference::flex_basis_bounds(&s),
            super::flex_basis_bounds(&s)
        );
        same!(
            reference::flex_component(&v, i % 3),
            super::flex_component(&v, i % 3)
        );
        same!(reference::glass_group(&v), super::glass_group(&v));
        let cv = atom(
            &mut seed,
            &[
                "auto",
                "auto ",
                " AUTO ",
                "none",
                "hidden",
                "inherit",
                "Revert-Layer",
                "VISIBLE",
                "unset",
                "",
                "initial",
                "-2px",
                "auto calc(",
                "auto -",
                "auto 1e",
            ],
        );
        let h = lit(&format!(
            "{cv}{ws}{b}{}",
            if i % 3 == 1 { "PX" } else { "" }
        ));
        same!(
            containment::contain_intrinsic_height_wire(&h, "x", at),
            crate::containment::contain_intrinsic_height_wire(&h, "x", at)
        );
        same!(
            containment::check_content_visibility(&h, "x", at),
            crate::containment::check_content_visibility(&h, "x", at)
        );
        let function = atom(
            &mut seed,
            &[
                "scale",
                "scale",
                "scale3d",
                "translate",
                "translateX",
                "translateY",
                "RotateZ",
                "rotate",
                "matrix",
                "perspective",
                "unknown",
                "",
            ],
        );
        let sep = atom(
            &mut seed,
            &[",", "", ", ", ",,,", ")scale(", ",\n", "(", ") translate("],
        );
        let tail = atom(
            &mut seed,
            &[
                ")",
                "",
                ")",
                ") rotate(45deg)",
                ") scale(2)",
                ") translate(10px)",
                ")\u{2003}",
                "))",
            ],
        );
        let t = format!("{ws}{function}({a}{sep}{b}{tail}");
        let e = if i % 17 == 0 {
            Expr::Ternary(
                Box::new(Expr::Bool(false, at)),
                Box::new(lit(&t)),
                Box::new(lit("rotate(1)")),
                at,
            )
        } else {
            lit(&t)
        };
        let attrs = [attr("transform", e)];
        assert_eq!(
            box_transform::lower("view", false, &attrs),
            crate::box_transform::lower("view", false, &attrs),
            "case {i} {t:?}"
        );
        let key = atom(
            &mut seed,
            &[
                "overflow",
                "overflowX",
                "overflowY",
                "overflow-x",
                "overflow-y",
                "other",
                "position",
                "scale",
                "opacity",
                "filter",
                "transform",
            ],
        );
        let x = atom(
            &mut seed,
            &[
                "visible", "hidden", "auto", "scroll", "clip", "static", "relative", "absolute",
                "fixed", "none", "", "unset", "a(b c)",
            ],
        );
        let y = atom(
            &mut seed,
            &[
                "", "hidden", "visible", "auto", "scroll", "clip", "unset", "(x y)",
            ],
        );
        let first = lit(&format!("{x}{ws}{y}"));
        let pair = [attr(key, first), attr("overflow", lit(&s))];
        let left = overflow::Overflow::of(&pair, "visible");
        let right = crate::overflow::Overflow::of(&pair, "visible");
        same!(
            (
                &left.0,
                left.may_scroll(),
                left.may_scroll_y(),
                left.scrolls_y()
            ),
            (
                &right.0,
                right.may_scroll(),
                right.may_scroll_y(),
                right.scrolls_y()
            )
        );
        same!(
            contain::contains_absolute(key, &pair[0].value),
            crate::contain::contains_absolute(key, &pair[0].value)
        );
        same!(
            contain::positioned(&tag, &pair, false, at, i % 3 == 0, false),
            crate::contain::positioned(&tag, &pair, false, at, i % 3 == 0, false)
        );
        let role = atom(
            &mut seed,
            &[
                "label",
                "secondary-label",
                "fill",
                "-exact-system-fill",
                "-exact-tint",
                "-exact-text",
                "-exact-accent-background",
                "Canvas",
                "-apple-system-blue",
                "-exact-secondary-labels",
                "-exact-system-red",
                "-exact-label",
                "",
                "💡",
                "system-gray",
            ],
        );
        let wrapped = format!(
            "{}{}{}{}",
            if i % 2 == 1 { "light-dark(" } else { "" },
            role,
            ws,
            if i % 7 == 0 { ", #fff)" } else { a }
        );
        let colour = i % 3 == 0;
        let l = edits::role_hint(&wrapped, colour).map(|r| (r.clause(), r.lead("color", &wrapped)));
        let r = crate::edits::role_hint(&wrapped, colour)
            .map(|r| (r.clause(), r.lead("color", &wrapped)));
        assert_eq!(l, r, "role {i} {wrapped:?}");

        // Keep the original random stream intact. Vary separators independently
        // of colour context and include both aliases and non-alias role names.
        let boundary = ["", ")", "(", ",", "\u{85}", "  "][i % 6];
        let word = [role, "-exact-label", "-exact-tint", "-apple-system-label",
            "-apple-system-accentcolor", "-APPLE-SYSTEM-TINT", "-apple-system-"][(i / 6) % 7];
        let source = format!("({word}{boundary}{ws}{a})");
        let colour_context = (i / 42) % 2 == 0;
        let left = edits::role_hint(&source, colour_context)
            .map(|r| (r.clause(), r.lead("color", &source)));
        let right = crate::edits::role_hint(&source, colour_context)
            .map(|r| (r.clause(), r.lead("color", &source)));
        assert_eq!(left, right, "role boundary {i} {source:?} colour={colour_context}");
        let err = StyleValueError::WrongKind {
            style: StyleId::LineHeight,
            expected: "",
        };
        same!(
            edits::value_edit("line-height", &v, &[StyleId::LineHeight], &err),
            crate::edits::value_edit("line-height", &v, &[StyleId::LineHeight], &err)
        );
        let g = attr("grid-template-columns", v.clone());
        same!(grid::grid_tokens(&cx, &g), super::grid_tokens(&cx, &g));
        let prop = match i % 5 {
            0 => PropId::NavigationDetent,
            1 => PropId::ParagraphDirs,
            2 => PropId::NavigationSplit,
            3 => PropId::Target,
            _ => PropId::SafeAreaExtend,
        };
        same!(
            reference::check_prop_value(&cx, "x", &v, at, prop, &Ty::String),
            super::check_prop_value(&cx, "x", &v, at, prop, &Ty::String)
        );
        let row = [
            StyleId::Width,
            StyleId::Height,
            StyleId::TextColor,
            StyleId::Opacity,
            StyleId::FontWeight,
            StyleId::ColorScheme,
            StyleId::PositionArea,
            StyleId::FlexBasis,
            StyleId::TextIndent,
            StyleId::BreakBefore,
            StyleId::WrapFlow,
            StyleId::Display,
            StyleId::Transition,
            StyleId::ContentVisibility,
            StyleId::ContainIntrinsicHeight,
        ][i % 15];
        let rowset = [row];
        let a1 = attr("x", v.clone());
        let scope = Scope::default();
        let shapes = Shapes::default();
        same!(
            reference::check_style_value(&cx, &a1, &rowset, &Ty::String, &[], &scope, &shapes),
            super::check_style_value(&cx, &a1, &rowset, &Ty::String, &[], &scope, &shapes)
        );
        let field = attr(
            if i % 2 == 0 {
                "paragraphDirs"
            } else {
                "position-area"
            },
            v.clone(),
        );
        let attrs = [
            field,
            attr(if i % 3 == 0 { "popover" } else { "markup" }, v.clone()),
        ];
        same!(
            reference::check_position_area(&attrs),
            super::check_position_area(&attrs)
        );
        same!(
            reference::check_paragraph_dirs("textarea", &attrs),
            super::check_paragraph_dirs("textarea", &attrs)
        );
        let m = lit(&format!("-exact-grouped-{a}{ws}{b}"));
        same!(metrics::names(&m), crate::metrics::names(&m));
        same!(
            metrics::refuse_authored(&g, &m, at),
            crate::metrics::refuse_authored(&g, &m, at)
        );
        if i % 100000 == 0 {
            println!("through {i}");
        }
    }
    for name in [
        "aria_bool_literal",
        "aria_takes_bool",
        "constant_text",
        "flex_longhands",
        "flex_bounds",
        "flex_basis_bounds",
        "flex_component",
        "glass_group",
        "intrinsic_height",
        "content_visibility",
        "box_transform",
        "overflow",
        "contains_absolute",
        "positioned",
        "role_hint",
        "role_boundaries",
        "value_edit",
        "grid_tokens",
        "check_prop_value",
        "check_style_value",
        "check_position_area",
        "check_paragraph_dirs",
        "metric_names",
        "metric_authored",
    ] {
        println!("compared {name} {limit}");
    }
}
