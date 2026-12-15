// Private helpers use the original source staged by check.py.
#![allow(dead_code)]
mod error;
use error::{LowerError, err};
mod intersect;
use contract_syntax::{Expr, Span};

fn lit(b: impl AsRef<[u8]>) -> String {
    let mut s = String::from("b\"");
    for &c in b.as_ref() {
        if (32..127).contains(&c) && ![34, 92].contains(&c) {
            s.push(c as char);
        } else {
            s.push_str(&format!("\\x{c:02x}"));
        }
    }
    s + "\""
}
mod generated;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 4 {
        return generated::run(&args[1], args[2].parse().unwrap(), args[3].parse().unwrap());
    }
    #[cfg(adapter)]
    {
        let last = (u32::MAX as usize) / 4096;
        assert_eq!(locales_projection::format_capacity(last), Some(last * 4096));
        assert_eq!(locales_projection::format_capacity(last + 1), None);
        assert_eq!(locales_projection::format_capacity(usize::MAX), None);
    }
    times();
    string_cases::run();
    format_cases::run();
    directions();
    media_cases::run();
    frame_cases();
    assert!(!formats::FIELDS.is_empty());
    let mut seed = 0x4598_23a1u32;
    let mut css: Vec<String> = [
        "", " ", "0", "09", "1a", "1A", "1E2", "+", "-", "-0", "+.0", "0.", ".", "..0", ".5",
        "1.25", "e1", "1e", "1e+", "1e-", "e+3", "+2e3", "1e-2", "1e+1", "1ee2", "1e2e3", "3e.0",
        "+-0", "0e+0", "1e9.", "1e9x", "/", ":", "1/2", "1:2", "0.0.0", "1e309", "１", "1\0",
    ]
    .map(str::to_string)
    .to_vec();
    for n in 0..50 {
        css.push(
            (0..1 + n % 9)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    b"123.0+e-09"[(seed as usize >> 16) % 10] as char
                })
                .collect(),
        );
    }
    for s in css {
        println!(
            "css\tcl_intersect_css_number({})=={}",
            lit(&s),
            intersect::css_number(&s)
        );
    }
    let at = Span::point(2, 1);
    let span = Span::point(3, 5);
    for s in [
        "!",
        "",
        " ",
        "px",
        "%",
        "0",
        "0p",
        "2PX",
        "  20px\t-0.8%  ",
        "1px 2px 3px",
        "1PX 2% 3px 4px",
        "1px 2px 3px 4px 5px",
        "-.5E+3Px",
        "1px\r\n\x0c2%",
        "1px\x0b2%",
        "1px\u{a0}2%",
        "1pt",
        "1px%",
        "1.0E308px",
        "-1e309%",
        "1e-9999px",
        "1.7976931348623157e308px",
        "1.7976931348623159e308px",
        "1em",
        "1.2.3%",
        "0%\0",
        "1px x",
    ] {
        let literal = s != "!";
        let expr = if literal {
            Expr::Str(s.into(), at)
        } else {
            Expr::None(at)
        };
        let (status, data, id, msg) = match intersect::margin(&expr, span) {
            Ok(Expr::Str(t, site)) => {
                assert_eq!(site, at);
                (0, t, "", String::new())
            }
            Err(e) => {
                assert_eq!(e.span, span);
                (1, String::new(), e.id, e.message)
            }
            _ => unreachable!(),
        };
        println!(
            "margin\tcl_locales_test_margin(literal: {literal}, s: {}, status: {status}, expected: {}, id: {}, msg: {})",
            lit(s),
            lit(data),
            lit(id),
            lit(msg)
        );
    }
}

mod live_time;
mod projection;
mod values;
use contract_syntax::Attr;
fn attrs(items: &[(&str, &str)]) -> Vec<Attr> {
    items
        .iter()
        .enumerate()
        .map(|(i, &(name, s))| {
            let span = Span::point((i + 1) as u32, 1);
            let at = Span::point((i + 1) as u32, 2);
            let value = match s {
                "?" => Expr::None(at),
                "true" | "false" => Expr::Bool(s == "true", at),
                _ if s.starts_with('#') => Expr::Number(s[1..].parse().unwrap(), at),
                _ => Expr::Str(s.into(), at),
            };
            Attr {
                name: name.into(),
                value,
                span,
                written: true,
            }
        })
        .collect()
}
fn diag(r: Result<(), LowerError>) -> String {
    let (mut data, mut site) = (vec![], 0);
    if let Err(e) = r {
        data.extend(e.id.as_bytes());
        data.push(0);
        data.extend(e.message.as_bytes());
        site = e.span.line;
        if e.span.col == 2 {
            site |= 0x80000000;
        }
    }
    format!("site: {site}, expected: {}", lit(data))
}
fn times() {
    let test = include_str!("attr_cuts.rs")
        .split_once("fn time_names_a_link_from_datetime")
        .unwrap()
        .1;
    let format = test
        .split_once("time datetime=0 format=\\\"")
        .unwrap()
        .1
        .split_once("\\\"")
        .unwrap()
        .0;
    let check = |tag: &str, items: &[(&str, &str)]| {
        let a = attrs(items);
        println!(
            "time\tcl_locales_test_time(tag: {}, attrs: {}, {})",
            lit(tag),
            lit(projection::pack(&a)),
            diag(live_time::check(tag, &a, Span::point(0, 1)))
        );
    };
    check("time", &[("datetime", "#0"), ("format", format)]);
    for f in exact_kernel_style::time::FORMATS.iter().copied().chain([
        "?",
        "",
        "Date-full",
        "clock",
        "relative\0timer",
    ]) {
        check("time", &[("datetime", "?"), ("format", f)]);
    }
    for tag in ["div", "progress", "time"] {
        check(tag, &[]);
        for key in [
            "datetime", "format", "start", "end", "value", "max", "other",
        ] {
            check(tag, &[("id", "tag"), (key, "x")]);
        }
    }
    for (a, b) in [
        ("#1", "#2"),
        ("#2", "#2"),
        ("#3", "#2"),
        ("#-3", "#-2"),
        ("#NaN", "#0"),
        ("#0", "#NaN"),
        ("?", "#0"),
        ("#1", "?"),
    ] {
        check("progress", &[("start", a), ("end", b)]);
    }
    for key in ["value", "max"] {
        check("progress", &[(key, "?"), ("end", "#2"), ("start", "#1")]);
    }
    check(
        "progress",
        &[
            ("start", "#1"),
            ("end", "#2"),
            ("start", "#4"),
            ("end", "#0"),
        ],
    );
    check("time", &[("format", "bad"), ("datetime", "bad")]);
}

mod frames;
fn frame_cases() {
    use contract_syntax::Node;
    for s in [
        "",
        "http://",
        "http://x",
        "HTTP://X",
        "https://",
        "hTtPs://é",
        "//",
        "//x",
        "/",
        "/x",
        "about:blank",
        "ABOUT:BLANK",
        "about:blank#",
        "about:blan",
        "app:/tmp/",
        "ftp://x",
        "http:/x",
        " https://x",
        "http:// ",
    ] {
        println!(
            "web\tcl_frames_web_page({})=={}",
            lit(s),
            frames::web_page(s)
        );
    }
    let check = |tag: &str, p: Option<&str>, items: &[(&str, &str)]| {
        let a = attrs(items);
        let v: Vec<_> = p
            .iter()
            .map(|s| Expr::Str(s.to_string(), Span::point(0, 2)))
            .collect();
        println!(
            "frame\tcl_locales_test_frame(tag: {}, p: {}, attrs: {}, {})",
            lit(tag),
            lit(projection::args(&v)),
            lit(projection::pack(&a)),
            diag(frames::check(tag, &v, &a))
        );
    };
    for key in [
        "partition",
        "zoom",
        "currententrychange",
        "navigatesuccess",
        "navigateerror",
        "newwindow",
        "download",
        "capture",
        "userpromptopened",
        "apple.allowsBackForwardNavigationGestures",
        "apple.allowsMagnification",
        "apple.inactiveSchedulingPolicy",
        "sandbox",
        "id",
    ] {
        check("div", None, &[("id", "a"), (key, "x")]);
    }
    let policy = "apple.inactiveSchedulingPolicy";
    for v in [
        "suspend",
        "none",
        "throttle",
        "?",
        "bad",
        "\"a\n\r\t\\\0\u{1}\u{301}🙂é'",
    ] {
        check("iframe", None, &[(policy, v), (policy, "invalid")]);
    }
    let part = ("partition", "x");
    for extra in [
        vec![],
        vec![part],
        vec![part, ("message", "x")],
        vec![part, ("message", "x"), ("sandbox", "?")],
        vec![("sandbox", "x"), part, (policy, "X")],
        vec![part, ("src", "?")],
        vec![part, ("src", "//"), ("src", "app:/")],
        vec![part, ("src", "local"), ("src", "//")],
    ] {
        check("iframe", Some("app:/"), &extra);
    }
    check("iframe", None, &[part]);
    let element = |tag: &str, items: &[(&str, &str)], children: Vec<Node>| Node::Element {
        tag: tag.into(),
        positional: vec![],
        attrs: attrs(items),
        children,
        span: Span::default(),
        instance: 0,
    };
    let cmd = |view: &[Node], name: &str, items: &[&str]| {
        let v: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(i, &s)| {
                let at = Span::point(i as u32 + 1, 2);
                if s == "?" {
                    Expr::None(at)
                } else {
                    Expr::Str(s.into(), at)
                }
            })
            .collect();
        println!(
            "cmd\tcl_locales_test_command(view: {}, name: {}, args: {}, argc: {}, command: {}, {})",
            lit(projection::view_bytes(view)),
            lit(name),
            lit(projection::args(&v)),
            v.len(),
            frames::is_frame_command(name, &v),
            diag(frames::check_command(view, name, &v))
        );
    };
    for name in [
        "navigate",
        "traverseHistory",
        "stopLoading",
        "captureScreenshot",
        "openDevTools",
        "reload",
        "postMessage",
        "other",
    ] {
        cmd(&[], name, &[]);
        cmd(&[], name, &["a"]);
        cmd(&[], name, &["?"]);
    }
    for path in [
        "?",
        "",
        "app:/",
        "app:/tmp",
        "app:/tmp/",
        "app:/tmp/a",
        "app:/cache/x/a",
        "app:/data/a",
        "app:/other/x",
        "app:/tmp/a/.",
        "app:/tmp/../x",
        "app:/tmp/a/..",
        "app:/data//b",
        "app:/data/./b",
        "app:/data/.x",
        "app:/data/a/",
        "APP:/tmp/a",
    ] {
        cmd(&[], "captureScreenshot", &["a", path]);
    }
    let id = ("id", "a");
    let a = element("iframe", &[id], vec![]);
    let b = element("iframe", &[part, id], vec![]);
    let c = element("iframe", &[("id", "?")], vec![]);
    for view in [
        vec![element("iframe", &[id], vec![b.clone()])],
        vec![element("iframe", &[id, part], vec![a.clone()])],
        vec![a.clone()],
        vec![b.clone()],
        vec![b.clone(), a.clone()],
        vec![a.clone(), b.clone()],
        vec![b.clone(), c],
        vec![Node::Children {
            span: Span::default(),
        }],
        vec![element("div", &[id], vec![b.clone()])],
        vec![element("iframe", &[part, id, ("id", "b")], vec![])],
        vec![element("iframe", &[("id", "?"), id], vec![])],
        vec![element("iframe", &[], vec![])],
    ] {
        cmd(&view, "postMessage", &["msg", "a"]);
        cmd(&view, "navigate", &["a"]);
        cmd(&view, "navigate", &["b"]);
    }
}

mod string_cases;
mod strings;
#[cfg(not(adapter))]
use contract_lower::formats;
#[cfg(adapter)]
mod formats;
use exact_plan::{TypeKind, TypesId, Value};
mod media;
mod media_cases;
use contract_lower::tags;
use contract_types::{Scope, Ty};
use exact_kernel_style::PropId;
use exact_plan::{BindingsRow, Code, asm::Asm};
const IMPLIED: bool = false;
struct Lowerer<'a> {
    types: &'a contract_types::Types,
    b: exact_plan::builder::PlanBuilder,
    format: Option<Option<exact_plan::SlotsId>>,
    locale: Option<exact_plan::SlotsId>,
    sets_locale: bool,
    texts_used: std::collections::BTreeSet<String>,
    sites: Option<string_cases::Sites>,
    inferred: &'a Ty,
    observed: Vec<Expr>,
}
impl Lowerer<'_> {
    fn ty_id(&mut self, ty: &Ty) -> Result<TypesId, LowerError> {
        assert_eq!(*ty, Ty::String);
        Ok(self.b.primitive(TypeKind::String))
    }
    fn typed_code(&mut self, e: &Expr, _: &Scope, _: u16) -> Result<(Code, Ty), LowerError> {
        self.observed.push(e.clone());
        Ok((Code::default(), Ty::String))
    }
}
mod expr {
    use super::*;
    pub fn members(n: usize, _: Span) -> Result<u32, LowerError> {
        Ok(n.try_into().unwrap())
    }
    pub fn compile(
        l: &mut Lowerer,
        asm: &mut Asm,
        e: &Expr,
        _: &Scope,
        _: &mut u16,
    ) -> Result<Ty, LowerError> {
        asm.number(1.0);
        if matches!(e, Expr::Number(..)) {
            return Ok(Ty::Number);
        }
        Ok(l.inferred.clone())
    }
}
fn prop_row(prop: PropId, expr: Code, written: bool) -> BindingsRow {
    BindingsRow {
        kind: exact_plan::BindingKind::Prop,
        id: prop as u16,
        expr,
        written,
    }
}
mod format_cases;
fn directions() {
    #[cfg(not(adapter))]
    let direction = icu_locale::LocaleDirectionality::new_extended();
    for tag in [
        "",
        "en",
        "ar",
        "he",
        "ar-SA",
        "ar-Arab-EG",
        "ar-Latn",
        "ar-Zzzz",
        "ckb",
        "ff-Adlm",
        "ff",
        "ff-GB",
        "az-IR",
        "az",
        "und-IL",
        "und-IR",
        "und",
        "und-Hebr",
        "ku-IQ",
        "uz-AF",
        "fa-IR",
        "az-AZ",
        // A Unicode key ends in a letter. A transform key starts with one.
        "ar-u-c9-gregory",
        "ar-u-c@-gregory",
        "ar-u-cA-gregory",
        "ar-u-cB-gregory",
        "ar-u-19",
        "ar-u-1@",
        "ar-u-1A",
        "ar-u-1B",
        "ar-t-90-foo",
        "ar-t-@0-foo",
        "ar-t-A0-foo",
        "ar-t-B0-foo",
        "ar-t-A9-foo",
        "ar-t-A@-foo",
        "ar-t-AA-foo",
        "ar-t-AB-foo",
        "ar-u-ca-islamic",
        "ar-US-u-foo-ca-buddhist",
        "ar_eg",
        "ar-",
        "ar-x",
        "ar-x-a-b",
        "ar-U-ca",
        "ar-u-12",
        "ar-u-a1",
        "ar-2-ab",
        "ar-a-ab-A-bc",
        "ar-a-x",
        "ar-t-en-US-h0-foo",
        "ar-t-h0",
        "ar-t-h0-foo",
        "ar-t-foo",
        "de-Adlm-A-💬-Arab-h0-ABCDE-IL",
        "ar-a-💬",
        "ar-a-💬-ok",
        "ar-a-ok-💬",
        "ar-a-💬-u-ca",
        "ar-x-💬-ok",
        "ar-t-💬-ok",
        "ar-u-💬-ok",
        "ar-a-⚑-ab-x-1",
        "ar-a-ok-!",
        "ar-a-ok-!!",
        "ar-a-ok-!!!!!!!!",
        "ar-a-ok-!!!!!!!!!",
        "ar-a-!-ok",
        "ar-a-!1-ab",
        "ar-a-💬-A-ab",
        "ar-1901",
        "ar-1901-1994",
        "ar-abcde-abcdf",
        "ar-p-en-0-ab",
        "ar-u-ca-5-en",
        "ar-t-h0-h1-foo",
        "az-t-en-IR",
        "ar-EG-Latn",
        "ar-abcde",
        "ar-1901-1901",
        "ar-abcde-ABCDE",
        "ar-1aaa",
        "ar-123",
        "ar-zz",
        "ar-Abc",
        "a-Arab",
        "abcd-Arab",
        "ar-XYZZ",
        "ar-123456789",
        "ar-u-nu-arab",
        "ur",
        "ps",
        "yi",
        "dv",
        "syr",
        "nqo",
        "qaa-Arab",
        "qaa",
        "ar-A1",
        "العربية",
        "ar-u-ca-u-nu",
        "ar-u-x-foo",
    ] {
        #[cfg(adapter)]
        let rtl = cl_ffi::cl_strings_rtl(tag.as_bytes()).unwrap();
        #[cfg(not(adapter))]
        let rtl = tag
            .parse::<icu_locale::Locale>()
            .ok()
            .is_some_and(|l| direction.is_right_to_left(&l.id));
        println!("rtl\tcl_strings_rtl({})=={rtl}", lit(tag));
    }
}
