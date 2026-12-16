// Appended to the reference SVG module only in the differential test binary.
pub(super) fn compare(l: &mut Lowerer) {
    use crate::{graphics_expected as rust, symbols as k};
    use contract_syntax::KeyframesDecl;
    let span = Span::at(1, 2, 3, 0);
    let attr = |name: &str, s: &str| Attr {
        name: name.into(),
        value: Expr::Str(s.into(), span),
        span,
        written: true,
    };
    let mut file = File::default();
    file.keyframes.push(KeyframesDecl {
        name: "spin".into(),
        span,
        frames: vec![],
    });
    assert_eq!(l.rust_declare_keyframes(&file), l.declare_keyframes(&file));
    for (name, value) in [
        ("animation", "missing 1s"),
        ("-exact-exit-animation", "spin 1s infinite"),
    ] {
        let a = [attr(name, value)];
        assert_eq!(
            l.rust_check_svg("circle", Some("svg"), &a),
            l.check_svg("circle", Some("svg"), &a)
        );
    }
    for t in [
        "circle", "textPath", "hatch", "animate", "feImage", "feFuncB", "path",
    ] {
        assert_eq!(refused_tag(t), super::refused_tag(t));
        assert_eq!(is_element(t), super::is_element(t));
        assert_eq!(in_svg(true, Some(t)), super::in_svg(true, Some(t)));
    }
    for name in ["r", "viewBox", "x", "refX", "cx"] {
        assert_eq!(svg_only_prop(name), super::svg_only_prop(name));
        assert_eq!(is_length_prop(name), super::is_length_prop(name));
    }
    // Compare float payloads separately from the AST's PartialEq.
    for number in [
        "0",
        "-0",
        "5e-324",
        "1e309",
        "NaN",
        "inf",
        "-inf",
        "2.2250738585072014e-308",
    ] {
        let a = [attr("x", number)];
        let r = coerce_lengths("circle", true, &a);
        let k = super::coerce_lengths("circle", true, &a);
        if let (Some(x), Some(y)) = (&r, &k) {
            if let (Expr::Number(x, _), Expr::Number(y, _)) = (&x[0].value, &y[0].value) {
                assert!(
                    (x.is_nan() && y.is_nan()) || x.to_bits() == y.to_bits(),
                    "{number}"
                );
            }
        }
        assert_eq!(r, k, "{number}");
    }
    let Ok(n) = std::env::var("GRAPHICS_GENERATE") else {
        return;
    };
    let mut seed = 1254u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    macro_rules! pick {
        ($a:expr) => {{
            let choices = $a;
            choices[(next() as usize) % choices.len()]
        }};
    }
    let mut cx = crate::cx::LowerCx::default();
    let mut other = crate::cx::LowerCx::default();
    let bad = exact_kernel_style::StyleValueError::BadAnimation {
        style: exact_kernel_style::StyleId::Animation,
    };
    let mut frames = vec![0.; 160];
    let mut values = vec![0.; 13056];
    let mut curves = vec![0.; 8192];
    let mut buf = vec![0; 65536];
    let mut count = 0;
    for b in 0..=255u8 {
        let bytes = [b];
        let r = std::str::from_utf8(&bytes);
        let size = cl_ffi::cl_svg_length_text(b"x", &bytes, &mut buf).unwrap();
        if let Ok(s) = r {
            assert_eq!(
                check_length_text("x", s, span),
                super::check_length_text("x", s, span)
            );
        } else {
            assert_eq!(size, u32::MAX, "byte {b}")
        }
    }
    for i in 0..n.parse::<usize>().unwrap() {
        let number = format!("{}.{:03}", next() % 105, next() % 1000);
        let ws = pick!(["", " ", "\t", "\n", "\r\n", "\u{a0}", "\x0b", "\0"]);
        let unit = pick!([
            "", "px", "%", "em", "e", "PX", "mm", "pc", "pt", "vmin", "s", "ex", "\0px", "é"
        ]);
        let value = format!(
            "{}{}{}{}",
            pick!(["", "-", "+", "1e", "1,", "calc(", "((", ws]),
            number,
            unit,
            ws
        );
        // One case in four joins pieces of refX and refY keywords, units,
        // separators and unknown (NUL) text, so completions across an
        // unknown piece and comma-separated fragments are compared.
        let value = if next() % 4 == 0 {
            let mut v = String::new();
            for _ in 0..1 + next() % 4 {
                v.push_str(pick!([
                    "\0", "tom", "bot", "ttom", "botto", "bottom", "ft", "lef", "cen", "ter", "igh",
                    "righ", "t", "op", "center", "TOP", "x", "1", "px", "em", ",", " ", ";", "e"
                ]));
            }
            v
        } else {
            value
        };
        let token = format!("t{}{}", i, ws);
        let tag = pick!([
            "circle", "rect", "path", "svg", "text", "g", "box", "feImage", "animate", "textPath",
            &token
        ]);
        let parent = pick!([
            "svg",
            "rect",
            "g",
            "text",
            "foreignObject",
            "filter",
            &token
        ]);
        let inside = next() & 1 != 0;
        let name = pick!([
            "x",
            "r",
            "refX",
            "refY",
            "y",
            "width",
            "height",
            "transform",
            "cx",
            "viewBox",
            "stroke-width",
            "color",
            "fill",
            &token
        ]);
        let a = [attr(name, &value)];
        macro_rules! same {($f:ident($($arg:expr),*))=>{assert_eq!($f($($arg),*),super::$f($($arg),*),"seed 1254 case {i} {tag:?} {parent:?} {inside} {a:?}")}}
        same!(is_element(tag));
        same!(in_svg(inside, Some(parent)));
        same!(refused_tag(tag));
        same!(is_length_prop(name));
        same!(svg_only_prop(name));
        same!(check_svg_content(tag, inside, Some(parent), span));
        same!(check_authored_names(tag, inside, &a));
        let r = coerce_lengths(tag, inside, &a);
        let k = super::coerce_lengths(tag, inside, &a);
        assert_eq!(r, k, "{i} {tag:?} {a:?}");
        if let (Some(x), Some(y)) = (&r, &k) {
            if let (Expr::Number(x, _), Expr::Number(y, _)) = (&x[0].value, &y[0].value) {
                assert_eq!(x.to_bits(), y.to_bits(), "{i} {a:?}");
            }
        }
        same!(check_length_text(name, &value, span));
        same!(check_length(name, &a[0].value));
        let pass = |_: &Attr| Ok(());
        same!(check_svg_with(tag, inside, Some(parent), &a, span, &pass));
        let time = format!("{}{}", number, pick!(["s", "ms", "", "%"]));
        let timing = pick!([
            "ease",
            "steps(2)",
            "steps(0,start)",
            "linear",
            "cubic-bezier(0,0,1,1)",
            "steps((1))",
            "",
            "infinite",
            "paused",
            "reverse"
        ]);
        let anim = format!(
            "{}{}{} {}{}",
            pick!(["spin", "grow", "slide", "shade", "none", &token]),
            pick!([" ", " ", ws]),
            time,
            timing,
            pick!(["", ",", ",grow 1s", " 1s", " infinite", "\n", ""])
        );
        let anim = match i {
            0..=2 => vec!["spin 1s"; 7 + i].join(","),
            3 => format!("spin 1s steps({}2{})", "(".repeat(512), ")".repeat(512)),
            4 => format!("{} 1s", "z".repeat(16384)),
            _ => anim,
        };
        let animation = attr("animation", &anim);
        let v = &animation.value;
        assert_eq!(
            animation_reason(&bad, v),
            super::animation_reason(&bad, v),
            "{i} {anim:?}"
        );
        assert_eq!(
            l.rust_check_animation_names(tag, v),
            l.check_animation_names(tag, v),
            "{i} {anim:?}"
        );
        assert_eq!(
            l.rust_check_timeline_rows(v),
            l.check_timeline_rows(v),
            "{i} {anim:?}"
        );
        assert_eq!(exit_ends(v), super::exit_ends(v), "{i} {anim:?}");
        let long = attr(
            pick!(LONGHANDS),
            pick!([
                &time,
                timing,
                "spin,slide",
                "2",
                "both",
                ws,
                "ease,steps(2)",
                &token
            ]),
        );
        let attrs = if i % 2 == 0 {
            vec![animation, long]
        } else {
            vec![long]
        };
        assert_eq!(
            l.rust_compose_animation(&attrs),
            l.compose_animation(&attrs),
            "{i} {attrs:?}"
        );
        let tl = [attr(
            "animation-timeline",
            pick!(["auto", "-exact-clock(t)", &token, " AUTO "]),
        )];
        same!(timeline_bound(&tl));
        let css = format!(
            "{}{}{{{}{}:{};}}{}",
            pick!([&number, "0", "0%,100", "100", "-1", ""]),
            pick!(["%", "%", "%", ws]),
            ws,
            pick!([
                "opacity",
                "scale",
                "rotate",
                "r",
                "color",
                "fill",
                "x",
                "animation-timing-function",
                &token
            ]),
            pick!([&number, &value, timing, "red", "1", "0", "1px", ""]),
            pick!(["", "100%{opacity:0;}", "", "}"])
        );
        let css = match i {
            0..=2 => (0..31 + i).map(|j| format!("{j}%{{opacity:1;}}")).collect(),
            3 => "0%{opacity:bad;}101%{scale:2;}".into(),
            _ => css,
        };
        let (mask, want) = match Keyframes::parse(&css) {
            Ok(rule) => (
                rule.properties()
                    .iter()
                    .fold(0u32, |m, &p| m | (1 << (p as u32))),
                rule.css(),
            ),
            Err(e) => (1 << 31, format!("\x60keyframes demo\x60: {e}")),
        };
        let code = cl_ffi::cl_svg_declare_keyframes(
            b"demo",
            css.as_bytes(),
            &mut frames,
            &mut values,
            &mut curves,
            &mut buf,
        )
        .unwrap();
        assert_ne!(code, u64::MAX, "{i} {css:?}");
        assert_eq!(
            (u64::from(mask), want.as_bytes()),
            (code >> 32, &buf[..(code & 0xffff_ffff) as usize]),
            "{i} {css:?} {want}"
        );
        let role = pick!([
            "chevron.backward",
            "gear",
            "gearshape",
            "back",
            "settings",
            "add",
            "plus",
            "",
            &token
        ]);
        let src = format!(
            "{}{}",
            pick!(["symbol:", "symbol:sf/", "icon:", "asset:", ""]),
            role
        );
        let e = Expr::Str(src.clone(), span);
        assert_eq!(
            rust::role_by_apple_name(role),
            k::role_by_apple_name(role),
            "{i} {src:?}"
        );
        assert_eq!(
            rust::roles(&mut cx, &e),
            k::roles(&mut other, &e),
            "{i} {src:?}"
        );
        assert_eq!(
            rust::check(&cx, &e, span),
            k::check(&other, &e, span),
            "{i} {src:?}"
        );
        let (mut p, mut q) = (vec![], vec![]);
        assert_eq!(
            rust::image_source(&cx, &e, &mut p),
            k::image_source(&other, &e, &mut q),
            "{i} {src:?}"
        );
        assert_eq!(p, q, "{i} {src:?}");
        let parts = [TemplatePart::Text(src), TemplatePart::Expr(e.clone())];
        assert_eq!(rust::constant(&parts), k::constant(&parts), "{i} {parts:?}");
        assert_eq!(rust::literals(&e), k::literals(&e), "{i} {e:?}");
        let pos = std::slice::from_ref(&e);
        assert_eq!(
            rust::symbol_ink("image", pos, &a, inside, true),
            k::symbol_ink("image", pos, &a, inside, true),
            "{i} {e:?} {a:?}"
        );
        count += 1;
    }
    println!("GENERATED {count}");
}
