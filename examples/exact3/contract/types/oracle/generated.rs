// The stock modules are copied directly from the reference tree.
// Instrument only this caller. Print the initial seed and first difference.
use crate::{literals, stock_literals as orig, stock_url, url};
use contract_syntax::{Expr, Span, UnOp};
use ct_ffi::ffi;

// Let the original module implement the methods of two local fixtures.
use crate::Ty;
mod stock_surface;
#[derive(Default)]
struct Sink {
    surfaces: Option<stock_surface::SurfaceArguments>,
}
struct ComponentTypes {
    surfaces: stock_surface::SurfaceArguments,
}
fn stock_values(i: u32, span: Span, values: Vec<Ty>) -> Vec<Ty> {
    let mut s = Sink {
        surfaces: Some(Default::default()),
    };
    s.surface_arguments(i, span, values);
    let c = ComponentTypes {
        surfaces: s.surfaces.unwrap(),
    };
    c.surface_arguments(i, span).unwrap().to_owned()
}

fn diagnostic(i: u32, name: &str, value: &str) {
    use crate::{holes::HoleInfo, TypeError};
    let site = Span::at(i % 11, i % 29, i % 29 + 1, i);
    let id = [
        "type-hole",
        "syntax-missing-prop",
        "type-missing-prop",
        "type-unknown-component",
        "syntax-unknown-component",
        "other",
    ][(i % 6) as usize];
    let error = TypeError {
        id,
        message: name.to_owned(),
        span: site,
    };
    let mut stock = crate::stock_sink::Sink::default();
    let mut actual = crate::sink::Sink::default();
    macro_rules! both {
        ($x:ident) => {{
            $x.push(error.clone());
            $x.keep_unit(Err(TypeError {
                id: "syntax-missing-prop",
                message: value.to_owned(),
                span: site,
            }));
            let ty = $x.keep(Err(TypeError {
                id: "other",
                message: "`?`".into(),
                span: site,
            }));
            $x.errors.push(error.clone());
            $x.errors.retain(|e| e.id != "type-hole");
            let tail = $x.errors.split_off(i as usize % ($x.errors.len() + 1));
            let hole = HoleInfo {
                context: name.to_owned(),
                expected: value.to_owned(),
                in_scope: vec![(value.to_owned(), name.to_owned())],
                candidates: vec![String::new(), name.to_owned()],
            };
            $x.holes.insert(site, hole.clone());
            $x.holes.insert(Span::point(0, i), hole.clone());
            $x.holes.insert(
                site,
                HoleInfo {
                    candidates: vec![],
                    ..hole
                },
            );
            (ty, tail, $x.holes.contains_key(&site))
        }};
    }
    assert_eq!(both!(stock), both!(actual), "sink {i} {name:?}");
    assert_eq!(
        stock.errors,
        actual.errors.into_vec(),
        "errors {i} {name:?}"
    );
    assert_eq!(stock.holes, actual.holes.into_map(), "holes {i} {name:?}");
}

pub fn run() {
    let mut seed = 0x7209dadc6b44ab29u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize
    };
    macro_rules! pick {($($s:expr),+ $(,)?)=>{{let list=[$($s),+];list[next()%list.len()].clone()}};}
    let span = Span::point(2, 3);
    let mut count = 0;
    let mut invalid = 0;
    for i in 0..1_000_000usize {
        let byte = (i % 256) as u8;
        let scalar = char::from(byte).to_string();
        let custom = format!(
            "a{:x}{}{}",
            next(),
            pick!("", "+", "-", ".", "_", " | "),
            pick!("", "9", "x", &scalar)
        );
        let scheme = pick!(
            "",
            "https",
            "HTTP",
            "mailTO",
            "Tel",
            "dAta",
            "jAVascript",
            "VBScript",
            "x+y",
            &custom,
            &scalar,
            "ß"
        );
        let declared = [
            custom.as_str(),
            pick!(scheme, "http", "mailto", "", "my-app"),
            pick!(scheme, "javascript", "file", "bad:name"),
            "a.b",
        ];
        let host = pick!(
            "",
            "a",
            "EXAMPLE.COM",
            "@abc",
            "a:b@c",
            "\\",
            "[::1]",
            "a b",
            "a{b}",
            "{host}",
            "Ω",
            &scalar,
            "\u{a0}",
            "\u{2029}"
        );
        let mut raw = format!(
            "{}{}{}{}{}{}{}",
            pick!("", "", "", " ", "\n", "{", "//", "\\"),
            scheme,
            pick!("://", "://", "://", ":", ":\\", "/", "\\", "?", "#", "", "::"),
            host,
            pick!("", ":443", ":80", ":8080", ":", ":{}", "{id}"),
            pick!("", "/", "/{a}", "?x=1", "#{}", "\n", "/{x{y}}"),
            pick!("", " ", &scalar, "")
        );
        match i % 19 {
            0 => {
                raw = format!(
                    "dAta:image/{};base64,{}",
                    pick!("gif", "SVG", "jpeg", "WEBP", "png", "jpg"),
                    host
                )
            }
            1 => raw = format!("{scheme}:{host}"),
            2 => raw = format!("https://{host}{}", pick!("", "/", "?", "{x}")),
            3 => raw = scalar.clone(),
            4 => raw.clear(),
            _ => {}
        }
        if i % 65536 == 0 {
            raw.push_str(&"X".repeat(65536));
        }
        let a = [
            stock_url::UrlSink::Href,
            stock_url::UrlSink::ImageSrc,
            stock_url::UrlSink::MediaSrc,
            stock_url::UrlSink::SvgHref,
        ][i % 4];
        let b = [
            url::UrlSink::Href,
            url::UrlSink::ImageSrc,
            url::UrlSink::MediaSrc,
            url::UrlSink::SvgHref,
        ][i % 4];
        macro_rules! same {
            ($x:expr,$y:expr) => {
                assert_eq!($x, $y, "case {i} {raw:?} {declared:?} {a:?}")
            };
        }
        same!(
            format!("{:?}", stock_url::admit_url_scheme(&raw, a, &declared)),
            format!("{:?}", url::admit_url_scheme(&raw, b, &declared))
        );
        same!(
            stock_url::normalize_http_origin(&raw),
            url::normalize_http_origin(&raw)
        );
        same!(
            stock_url::allowed_schemes(a, &declared),
            url::allowed_schemes(b, &declared)
        );
        same!(
            stock_url::allowed_schemes_pattern(a, &declared),
            url::allowed_schemes_pattern(b, &declared)
        );
        same!(
            stock_url::runtime_safe_href_js(&declared),
            url::runtime_safe_href_js(&declared)
        );
        let name = pick!("length", "map", "formatNumber", "", scheme);
        let value = pick!("", "currency", "decimal", "medium", host, &scalar, " | ", "\"", "a\nb");
        let spec = format!(
            "\"{value}\"{}\"{}\"",
            pick!(" | ", "|", " |  | ", " | \"\" | "),
            scheme
        );
        let n = pick!(
            0.,
            -0.,
            1.,
            2.,
            100.,
            -1.,
            f64::from_bits(next() as u64),
            (next() % 200) as f64
        );
        let lo = pick!("0", "1", "-42", "-.1", "", scheme, "+2.1e2");
        let upper = format!("{}e{}", next() % 10000, next() % 340);
        let hi = pick!("9", "0", "100", "1.2e-1", "+0", "inf", "NaN", &upper, host);
        let num = Expr::Number(n, span);
        let arg = pick!(
            num.clone(),
            Expr::Str(value.to_owned(), span),
            Expr::Unary(UnOp::Neg, Box::new(num.clone()), span)
        );
        let mut args = vec![num, Expr::Str(value.to_owned(), span)];
        if i % 3 != 0 {
            args.push(arg.clone());
        }
        assert_eq!(
            orig::literal_argument(name, i, &spec, &arg),
            literals::literal_argument(name, i, &spec, &arg),
            "case {i} {name:?} {spec:?} {arg:?}"
        );
        assert_eq!(
            orig::digits_argument(name, i, (lo, hi), &arg),
            literals::digits_argument(name, i, (lo, hi), &arg),
            "case {i} {name:?} {lo:?} {hi:?} {arg:?}"
        );
        assert_eq!(
            orig::currency_code(&args, span),
            literals::currency_code(&args, span),
            "case {i} {args:?}"
        );
        assert_eq!(
            orig::edit_distance(value, scheme),
            literals::edit_distance(value, scheme),
            "case {i} {value:?} {scheme:?}"
        );
        // str excludes invalid UTF-8. Exercise the byte interface separately.
        let bytes = [byte, pick!(0xff, 0x80, 0xc0, 0xe0, 0xf5), 0, byte];
        if std::str::from_utf8(&bytes).is_err() {
            let mut dst = [0xacu8; 64];
            let mut row = [0u32; 8];
            for word in [
                ffi::ct_admit_url_scheme(&bytes, 0, &[], &[], &mut dst),
                ffi::ct_normalize_http_origin(&bytes, &mut dst),
                ffi::ct_allowed_schemes(0, &bytes, &[4], &mut dst),
                ffi::ct_allowed_schemes_pattern(0, &bytes, &[4], &mut dst),
                ffi::ct_runtime_safe_href_js(&bytes, &[4], &mut dst),
            ] {
                assert_eq!(word.unwrap() >> 32, 6, "case {i} {bytes:?}");
            }
            for word in [
                ffi::ct_literal_argument(&[], 0, &bytes, 0, &[], &mut dst),
                ffi::ct_digits_argument(&[], 0, &[], &bytes, 0, 0, &mut dst),
                ffi::ct_currency_code(&bytes, 0, &mut dst),
                ffi::ct_edit_distance(&bytes, &[], &mut row),
            ] {
                assert_eq!(word.unwrap() >> 32, 3, "case {i} {bytes:?}");
            }
            assert_eq!(dst, [0xac; 64]);
            invalid += 1;
        }
        use crate::{ComponentTypes, Sink, Ty};
        let leaf = match i % 8 {
            0 => Ty::Id(custom.clone(), contract_syntax::IdCarrier::Number),
            1 => Ty::Id(custom.clone(), contract_syntax::IdCarrier::String),
            2 => Ty::Enum(vec![custom.clone(), scalar.clone(), String::new()]),
            3 => Ty::TaggedEnum(custom.clone()),
            4 => Ty::Record(custom.clone()),
            5 => Ty::Unknown,
            6 => Ty::Action(Some(vec![Ty::Bool, Ty::String])),
            _ => Ty::Unit,
        };
        let values = vec![
            Ty::Action(None),
            Ty::Action(Some(vec![
                Ty::Option(Box::new(leaf)),
                Ty::BoundedList(Box::new(Ty::List(Box::new(Ty::Number))), i as u32),
            ])),
        ];
        // Read the initial binding, then edit a cloned frame. The
        // stock public field and K projection must agree after both.
        diagnostic(i as u32, &custom, &scalar);
        let name = custom.clone();
        let entries = vec![(name.clone(), crate::Ref::Slot(i as u32), values[0].clone())];
        let region = i % 2 == 0;
        let stock = crate::stock_frame::Frame::new(entries.clone(), region);
        let frame = crate::frame::Frame::new(entries, region);
        assert_eq!(frame.find(&name), stock.find(&name), "find {i} {name:?}");
        assert_eq!(frame.names, stock.names, "first {i} {name:?}");
        let mut changed = frame.clone();
        let mut expected = stock.clone();
        changed.retype(0, values[1].clone());
        expected.names[0].2 = values[1].clone();
        assert_eq!(changed.names, expected.names, "edit {i} {name:?}");
        assert_eq!(frame.names, stock.names, "shared {i} {name:?}");
        let mut state = Sink::default();
        state.surfaces = Some(Default::default());
        state.surface_arguments(i as u32, span, values.clone());
        let checked = ComponentTypes {
            surfaces: state.surfaces.unwrap(),
            ..Default::default()
        };
        assert_eq!(
            checked.surface_arguments(i as u32, span),
            Some(stock_values(i as u32, span, values).as_slice()),
            "case {i}"
        );
        count += 1;
    }
    println!("{count} {invalid}");
}
