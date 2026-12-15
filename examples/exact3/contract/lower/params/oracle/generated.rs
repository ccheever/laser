#![allow(macro_expanded_macro_exports_accessed_by_absolute_paths)]
//! Unmodified public items and verbatim private excerpts versus the actual adapter.
#![allow(dead_code, unused_imports)]
pub use cl_ffi::trace;
use contract_lower::{LowerError, params};
use contract_syntax::{
    Span,
    params::{ComponentParam, ParamAttr, ParamValue},
};
include!("token.rs");
mod cl_ffi {
    pub use crate::trace_once;
    include!("abi/params.rs");
    include!(concat!(env!("CL_ADAPTER"), "/abi.rs"));
}
mod names {
    include!(concat!(env!("CL_ADAPTER"), "/shown.rs"));
    use super::*;
    use contract_syntax::File;
    use params::{ParamToken, design_tokens};
    include!(concat!(env!("CL_ADAPTER"), "/names.rs"));
    include!(concat!(env!("CL_ADAPTER"), "/resolve.rs"));
    include!(concat!(env!("CL_ADAPTER"), "/entries.rs"));
}
mod word {
    include!("word.rs");
    mod k {
        use super::At;
        use crate::cl_ffi;
        include!(concat!(env!("CL_ADAPTER"), "/word.rs"));
        pub fn compare(s: &str, g: (bool, bool), q: Option<char>) {
            assert_eq!(found(s, g, q), super::found(s, g, q), "{s:?} {g:?} {q:?}");
            let (mut a, mut b) = (vec![], vec![]);
            let at = || At {
                glued: g,
                quote: q,
                ..super::PLAIN
            };
            let key = |n: &str| (n == "fill").then(|| "token".into());
            assert_eq!(
                (written(s, at(), &key, &mut a), a),
                (super::written(s, at(), &key, &mut b), b),
                "{s:?} {g:?} {q:?}"
            );
        }
    }
    pub use k::compare;
}
mod timing {
    include!("timing.rs");
    mod k {
        use super::{Expr, Named, Span, TemplatePart};
        use crate::cl_ffi;
        include!(concat!(env!("CL_ADAPTER"), "/motion.rs"));
        include!(concat!(env!("CL_ADAPTER"), "/template.rs"));
        include!("timing_k.rs");
        pub fn compare(
            s: &str,
            g: (bool, bool),
            q: Option<char>,
            key: &str,
            t: &[(String, String)],
        ) {
            let (mut a, mut b) = (q, q);
            assert_eq!(
                (text(s, t, g, &mut a), a),
                (super::text(s, t, g, &mut b), b),
                "{s:?} {g:?} {q:?}"
            );
            assert_eq!(folded(key, s, t), super::folded(key, s, t), "{s:?} {key:?}");
            let mut e = Expr::Template(
                vec![
                    TemplatePart::Text(s.into()),
                    TemplatePart::Expr(Expr::Str("duration.fast".into(), Span::at(1, 2, 3, 4))),
                    TemplatePart::Text(
                        if g.0 {
                            " easing.out duration.fast"
                        } else {
                            "duration.fast"
                        }
                        .into(),
                    ),
                    TemplatePart::Text(s.into()),
                ],
                Span::default(),
            );
            let mut other = e.clone();
            let (mut left, mut right) = (vec![], vec![]);
            rewrite(&mut e, t, &mut left);
            super::rewrite(&mut other, t, &mut right);
            assert_eq!((e, left), (other, right), "{s:?} {g:?}");
            assert_eq!(row(key), super::row(key), "{key:?}");
            assert_eq!(
                layout_property_refusal(key, s),
                super::layout_property_refusal(key, s),
                "{key:?} {s:?}"
            );
        }
    }
    pub use k::compare;
}
mod theme {
    include!("role.rs");
}
mod vars {
    include!("ref.rs");
    // Controlled row vocabulary, shared by the original and the forwarding body.
    fn kinds(a: &Attr) -> Vec<forma::Kind> {
        use forma::Kind::*;
        match a.name.as_str() {
            "shadow" => vec![BoxShadow, TextShadow],
            "time" => vec![Duration, Easing],
            "empty" => vec![],
            _ => vec![Color, Length, Number],
        }
    }
    include!("vars.rs");
    struct Tokens {
        designed: bool,
        parsed: bool,
        names: Vec<(String, Option<exact_forma::Kind>)>,
    }
    impl Tokens {
        fn declares(&self, n: &str) -> bool {
            !self.parsed || self.names.iter().any(|(k, _)| k == n)
        }
    }
    mod k {
        use super::*;
        use crate::{LowerError, Span, cl_ffi};
        include!(concat!(env!("CL_ADAPTER"), "/vars.rs"));
        include!(concat!(env!("CL_ADAPTER"), "/refusal.rs"));
        pub fn diagnostics(i: usize, s: &str, key: &str) {
            let a = Attr {
                name: ["shadow", "time", "empty", key][i % 4].into(),
                value: contract_syntax::Expr::Str(String::new(), Span::default()),
                span: Span::default(),
                written: true,
            };
            let why = || match i % 7 {
                0 => Why::Unnamed,
                1 => Why::Computed,
                _ => Why::Unknown(["ink-blue", "exact-label", key][i % 3].into(), i % 2 == 0),
            };
            let count = [0, 1, 2, 19, 20, 21, 24][(i / 7) % 7];
            let names = (0..count)
                .map(|j| {
                    (
                        if j == 0 {
                            "ink.blue".to_owned()
                        } else {
                            format!("x{j}")
                        },
                        if i % 5 == 0 {
                            Some(forma::Kind::Color)
                        } else {
                            None
                        },
                    )
                })
                .collect();
            let t = Tokens {
                designed: i % 3 != 1,
                parsed: true,
                names,
            };
            let x = refusal(&a, why(), s, a.span, &t);
            let y = super::refusal(&a, why(), s, a.span, &t);
            assert_eq!(
                (x.id, x.message, x.span),
                (y.id, y.message, y.span),
                "{i} {key:?} {s:?}"
            );
        }
        pub fn compare(s: &str, g: (bool, bool), q: Option<char>, key: &str, middle: &str) {
            let t = Tokens {
                designed: true,
                parsed: !g.1,
                names: vec![("ink".into(), None), ("space.row".into(), None)],
            };
            let (mut a, mut b) = (q, q);
            assert_eq!(
                (text(s, &t, g.0, &mut a), a),
                (super::text(s, &t, g.0, &mut b), b),
                "{s:?} {g:?} {q:?}"
            );
            assert_eq!(
                whole_var(s),
                contract_lower::var_tokens::whole_var(s),
                "{s:?}"
            );
            assert_eq!(reads_owner(s), super::reads_owner(s), "{s:?}");
            assert_eq!(host_property(key), super::host_property(key), "{key:?}");
            let mut parts = vec![
                TemplatePart::Text(if g.0 { " var(--i" } else { "VAR(--" }.into()),
                TemplatePart::Expr(contract_syntax::Expr::Str(s.into(), Default::default())),
                TemplatePart::Text(middle.into()),
                TemplatePart::Text(if g.1 { "k)" } else { ") \n" }.into()),
            ];
            let mut copy = parts.clone();
            assert_eq!(
                (completed(&mut parts, &t), parts),
                (super::completed(&mut copy, &t), copy),
                "{s:?} {middle:?}"
            );
        }
    }
    pub use k::{compare, diagnostics};
}
mod scaling {
    include!("scale.rs");
    mod k {
        use super::{LowerCx, by_column, forma, scale};
        include!(concat!(env!("CL_ADAPTER"), "/columns.rs"));
        use crate::cl_ffi;
        include!(concat!(env!("CL_ADAPTER"), "/scale.rs"));
        pub fn compare(s: &str, d: &str, n: f32) {
            let v = match n.to_bits() % 13 {
                0 => format!(" calc(space.md - {}px) ", n.to_bits() % 40),
                1 => format!("0px space.md calc(space.sm - {}px) red", n.to_bits() % 20),
                2 => format!(
                    "calc({}space.md{})",
                    "calc(".repeat(n.to_bits() as usize % 34),
                    ")".repeat(n.to_bits() as usize % 34)
                ),
                3 => format!(
                    "calc({}space.md)",
                    "space.sm + ".repeat(n.to_bits() as usize % 34)
                ),
                4 => format!("var(--space.xs, {s})"),
                _ => s.to_owned(),
            };
            let kind = [
                forma::Kind::Length,
                forma::Kind::TextShadow,
                forma::Kind::BoxShadow,
            ][n.to_bits() as usize % 3];
            assert_eq!(columns(&v), super::columns(&v), "{v:?}");
            assert_eq!(ranged(&v), super::ranged(&v), "{v:?}");
            assert_eq!(unfolded(&v), super::unfolded(&v), "{v:?}");
            assert_eq!(shadow_columns(&v), super::shadow_columns(&v), "{v:?}");
            assert_eq!(
                refusal(kind, d, &v),
                super::refusal(kind, d, &v),
                "{kind:?} {v:?}"
            );
            let cx = LowerCx {
                scale_declared: vec![d.into()],
            };
            assert_eq!(values(&cx, s), super::values(&cx, s), "{s:?} {d:?}");
            assert_eq!(px(n), super::px(n), "{n:?}");
        }
    }
    pub use k::compare;
}
struct Stream(u64);
impl Stream {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.next() % items.len()]
    }
}
fn main() {
    let mut r = Stream(0x3762_51ac_d771_d440);
    let mut scalars = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(
            c.is_whitespace(),
            cl_ffi::base_whitespace(c as u32).unwrap(),
            "{c:?}"
        );
        scalars += 1;
    }
    println!("whitespace {scalars}");
    let grammar = [
        "",
        " ",
        "\0",
        "\r\n",
        "\t",
        "é",
        "🦀",
        "\u{3000}",
        "\\",
        "'",
        "\"",
        "_",
        "x",
        "-",
        ".",
        "#",
        "(",
        "))",
        ", ",
        "var(",
        "VAR(--",
        "--",
        "ink",
        "var(--ink)",
        "var(--ink,var(--missing,2))",
        "var(--ink,'(')",
        "var(--exact-safe-area-inset-left)",
        "var(--space.row, x)",
        "var( --foo",
        "param.",
        "param.fill",
        "param.fdeadBEEf.X.y",
        "duration.fast",
        "easing.out",
        "ink",
        "color.red",
        "0",
    ];
    let t = [
        ("duration.fast".into(), "1s".into()),
        ("easing.out".into(), "ease-out".into()),
    ];
    let ps = [
        token("a#Card", "x"),
        token("a#Card", "xx"),
        token("b#Row", "gap"),
    ];
    let ids = vec!["a#Card".into(), "b#Row".into()];
    let shown = names::Shown::new(&ps);
    let rr = params::Resolver::new(&ps, &ids);
    let kr = names::Resolver::new(&ps, &ids);
    let outcome = |v: Result<&params::ParamToken, LowerError>| {
        v.map(|p| p.full.clone())
            .map_err(|e| (e.id, e.message, e.span))
    };
    let mut p = token("c#C", "x").param;
    let mut count = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        let bits = r.next();
        let mut s = String::new();
        for _ in 0..bits % 11 {
            s.push_str(r.pick(&grammar));
        }
        if i % 4096 == 0 {
            s = format!("var(--ink,{}x{})", "(".repeat(i % 65), ")".repeat(i % 65));
        }
        if i % 16384 == 1 {
            s = "param.fill ".repeat(1024);
        }
        let g = (bits & 16 != 0, bits & 32 != 0);
        let q = [None, None, Some('\''), Some('"')][(bits >> 6) & 3];
        let key = r.pick(&[
            "top",
            "min-height",
            "transition",
            "animationDelay",
            "animation-delay",
            "-exact-exit-animation",
            "exact-keyboard-inset-bottom",
            "exact-safe-area-inset-left",
            &s,
        ]);
        word::compare(&s, g, q);
        classes::compare(&s, key, g);
        timing::compare(&s, g, q, key, &t);
        vars::diagnostics(i, &s, key);
        vars::compare(&s, g, q, key, r.pick(&grammar));
        scaling::compare(
            r.pick(&["space.md", "space.sm\n", "radius.full", " space.xl ", &s]),
            r.pick(&["space.md", &s]),
            f32::from_bits(bits as u32),
        );
        let id = r.pick(&["a#Card", "a#b#c", "", &s]);
        assert_eq!(
            names::token_name(id, key),
            params::token_name(id, key),
            "{id:?} {key:?}"
        );
        assert_eq!(
            names::full_name(id, key),
            params::full_name(id, key),
            "{id:?} {key:?}"
        );
        let msg = format!(
            "{}{}{}",
            r.pick(&[&ps[0].token, &ps[1].token, "param."]),
            s,
            r.pick(&[&ps[2].token, ""])
        );
        assert_eq!(names::shown(&msg, &ps), params::shown(&msg, &ps), "{msg:?}");
        assert_eq!(shown.text(&msg), params::shown(&msg, &ps), "{msg:?}");
        let n = r.pick(&[
            "Card.x", "a#Card.x", "Card.xx", "Row.gap", "gap", "Card", &s,
        ]);
        assert_eq!(kr.names_a_param(n), rr.names_a_param(n), "{n:?}");
        assert_eq!(outcome(kr.resolve(n)), outcome(rr.resolve(n)), "{n:?}");
        let decimal = format!(
            "{}{}.{}e{}{}",
            r.pick(&["", "-", "+", "\t-"]),
            bits % 100000,
            r.next() % 100000,
            r.pick(&["", "-", "+"]),
            r.next() % 395
        );
        let val = r.pick(&[&decimal, &decimal, "+NaN", "-Inf", "infinity", "-0", &s]);
        let v = ParamValue::Str(val.into());
        let norm = |n: f64| {
            if n.is_nan() {
                f64::NAN.to_bits()
            } else {
                n.to_bits()
            }
        };
        assert_eq!(
            names::number(&v).map(norm),
            params::number(&v).map(norm),
            "{val:?}"
        );
        let range = format!(
            "{}{}{}",
            val,
            r.pick(&["..", " .. ", "...", ""]),
            r.pick(&["0", &decimal, "inf", &s])
        );
        p.attrs = vec![ParamAttr {
            name: "range".into(),
            value: ParamValue::Str(range.clone()),
            span: Default::default(),
        }];
        let encode = |v: Result<(f64, f64), String>| v.map(|(a, b)| (a.to_bits(), b.to_bits()));
        assert_eq!(
            names::range(&p).map(encode),
            params::range(&p).map(encode),
            "{range:?}"
        );
        let mut bytes = (bits as u64).to_le_bytes();
        bytes[0] = i as u8;
        let bytes = &bytes[..1 + (bits >> 8) % 8];
        let valid = std::str::from_utf8(bytes).is_ok();
        invalid += (!valid) as usize;
        let mut hits = [0; 17];
        assert_eq!(
            cl_ffi::cl_params_found(bytes, 0, &mut hits).unwrap() != u32::MAX,
            valid,
            "{bytes:?}"
        );
        let mut x = [0];
        assert_eq!(
            cl_ffi::cl_params_number((i % 256) as u32, 0, bytes, &mut x).unwrap() != 5,
            valid && i % 256 < 2,
            "{bytes:?} {i}"
        );
        count += 1;
    }
    println!("invalid_utf8 {invalid}");
    for entry in "found written grouped scoped source symbolic motion_text motion_template folded row layout var_text refusal whole_var reads_owner host_property completed columns ranged unfolded shadow_columns scale_refusal values px token_name full_name shown shown_index resolve names_a_param number range byte_tag".split_whitespace(){
 println!("{entry} {count}");
 }
}

mod classes {
    include!("classes.rs");
    mod k {
        use super::{Expr, LowerError, Span, TemplatePart};
        use crate::cl_ffi;
        include!(concat!(env!("CL_ADAPTER"), "/groups.rs"));
        include!(concat!(env!("CL_ADAPTER"), "/owner.rs"));
        pub fn compare(s: &str, key: &str, g: (bool, bool)) {
            let data = vec![
                vec![s.to_owned(), key.into(), s.into()],
                vec![],
                vec![key.into(), s.into()],
            ];
            let names = data.iter().flatten().cloned().collect::<Vec<_>>();
            assert_eq!(
                grouped(&names, &[0, 0, 0, 2, 2]),
                super::grouped(data),
                "{s:?} {key:?}"
            );
            let tag = if g.0 { "image" } else { s };
            let name = if g.1 { "src" } else { key };
            assert_eq!(sourced(tag), super::sourced(tag), "{tag:?}");
            assert_eq!(
                source(tag, name),
                super::source(tag, name),
                "{tag:?} {name:?}"
            );
            let value = if g.0 { format!("symbol:{s}") } else { s.into() };
            let e = if g.1 {
                Expr::Template(vec![TemplatePart::Text(value)], Span::default())
            } else {
                Expr::Str(value, Span::default())
            };
            assert_eq!(symbolic(&e), super::symbolic(&e), "{e:?}");
            assert_eq!(
                scoped(Span::default(), s, key.into(), tag).message,
                super::scoped(Span::default(), s, key.into(), tag).message,
                "{s:?} {key:?}"
            );
        }
    }
    pub use k::compare;
}
