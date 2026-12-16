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
    include!("faults.rs");
    include!(concat!(env!("CL_ADAPTER"), "/abi.rs"));
}
mod live {
    use crate::cl_ffi;
    include!(concat!(env!("CL_ADAPTER"), "/live.rs"));
}
mod names {
    include!(concat!(env!("CL_ADAPTER"), "/shown.rs"));
    use super::*;
    use contract_syntax::File;
    use params::ParamToken;
    include!(concat!(env!("CL_ADAPTER"), "/metadata.rs"));
    include!(concat!(env!("CL_ADAPTER"), "/file.rs"));
    include!(concat!(env!("CL_ADAPTER"), "/names.rs"));
    include!(concat!(env!("CL_ADAPTER"), "/resolve.rs"));
    use params::{Folded,folded_in};
    include!(concat!(env!("CL_ADAPTER"), "/probe.rs"));
    include!(concat!(env!("CL_ADAPTER"), "/written.rs"));
    include!(concat!(env!("CL_ADAPTER"), "/entries.rs"));
}
mod word {
    include!("word.rs");
    mod k {
        use super::At;
        use crate::cl_ffi;
        include!(concat!(env!("CL_ADAPTER"), "/word.rs"));
        pub fn compare(s: &str, g: (bool, bool), q: Option<char>) {
            assert_eq!(param_words(s).collect::<Vec<_>>(),super::param_words(s).collect::<Vec<_>>(),"{s:?}");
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
        include!(concat!(env!("CL_ADAPTER"), "/motion_job.rs"));
        pub fn phase(i:usize) {
            let (app,ok,pkg,has,params,inline,success)=(i&1!=0,i&2!=0,i&4!=0,i&8!=0,i&16!=0,i&32!=0,i&64!=0);
            let merged=has && (!app||ok);
            let inputs=[app,ok,pkg,merged,params,inline];
            let expected=if app&&!ok {3} else if merged {1} else if params {2} else {3};
            assert_eq!(motion_phase(inputs,None),expected,"{inputs:?}");
            if expected!=3 {
                let reuse=success && merged && !params && (app||!inline);
                assert_eq!(motion_phase(inputs,Some(success)),if reuse{4}else{3},"{inputs:?}");
            }
        }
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
            let literal = Expr::Str(s.into(), Span::at(2,1,3,4));
            assert_eq!(helper_literal(&literal,t),super::helper_literal(&literal,t),"{s:?}");
            assert_eq!(helper_literal(&e,t),super::helper_literal(&e,t),"{e:?}");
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
    pub use k::{compare,phase};
}
mod theme {
    include!("role.rs");
}
include!(concat!(env!("CL_ADAPTER"), "/component.rs"));
mod candidates {
    use crate::cl_ffi;
    use contract_syntax::Attr;
    use exact_forma as forma;
    include!(concat!(env!("CL_ADAPTER"), "/candidates.rs"));
    pub fn check(mut a: Attr){
        for (name,kind) in [("color","color"),("padding","length"),(":hover font","type"),("font-family","family")]{
            a.name=name.into();
            assert_eq!(kinds(&a).iter().map(|k|k.name()).collect::<Vec<_>>(),[kind]);
        }
    }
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
            assert_eq!(call_name(s),super::call_name(s),"{s:?}");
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
    pub use k::{compare, diagnostics, fallback_warning};
}
mod scaling {
    include!("scale.rs");
    mod k {
        use super::{LowerCx, by_column, forma, scale};
        include!(concat!(env!("CL_ADAPTER"), "/columns.rs"));
        use crate::cl_ffi;
        include!(concat!(env!("CL_ADAPTER"), "/scale.rs"));
        include!(concat!(env!("CL_ADAPTER"), "/raw_scale.rs"));
        pub fn witnesses() {
            assert_eq!(column_names().collect::<Vec<_>>(),scale::COLUMNS.map(|c| c.0));
            for kind in [forma::Kind::BoxShadow,forma::Kind::TextShadow] {
                for s in ["0 1px 2px -exact-platform-color(ios named:space.md, #000000)","0 space.md -1px red","space.md 0 1px 2px red","space.md 0","0 space.md red,0 0 blue"] {
                    assert_eq!(raw_refusal(kind,"id",s),super::refusal(kind,"id",s),"{s:?}");
                    assert_eq!(refusal(kind,"id",s),super::refusal(kind,"id",s),"{s:?}");
                }
            }
            for (i,(_,c)) in scale::COLUMNS.into_iter().enumerate() {
                for s in ["space.lg", "radius.sm", "CaLc(radius.full", "calc(space.md - 12px)", "0px space.md red", "0px min(space.md, 8px) inset"] {
                    assert_eq!(evaluate(s,i),scale::evaluate(s,c),"{s:?} {i}");
                    assert_eq!(shadow(s,i),scale::fold_lengths(s, |n| scale::of(n,c).map(scale::css)),"{s:?} {i}");
                }
            }
            let vs = vec!["calc(space.md - 12px)".into()];
            let k = forma::Kind::Length;
            assert_eq!(raw_expanded(k,&vs),super::expanded(k,&vs));
            assert_eq!(raw_place(k,&vs,"4px"),super::place(k,&vs,"4px"));
            assert_eq!(expanded(k, &vs), super::expanded(k, &vs));
            assert_eq!(place(k, &vs, "4px"), super::place(k, &vs, "4px"));
            assert_eq!(
                sizes().collect::<Vec<_>>(),
                super::sizes().collect::<Vec<_>>()
            );
        }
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
            let idx = n.to_bits() as usize % scale::COLUMNS.len();
            let c = scale::COLUMNS[idx].1;
            let (rows, data) = plan(&v, idx, false);
            assert_eq!(&data[..rows[3] as usize],scale::substitute(&v, c).unwrap().as_bytes(),"{v:?} {idx}");
            assert_eq!(shadow(&v, idx),scale::fold_lengths(&v, |key| scale::of(key,c).map(scale::css)),"{v:?} {idx}");
            assert_eq!(columns(&v), super::columns(&v), "{v:?}");
            assert_eq!(ranged(&v), super::ranged(&v), "{v:?}");
            assert_eq!(unfolded(&v), super::unfolded(&v), "{v:?}");
            assert_eq!(shadow_columns(&v), super::shadow_columns(&v), "{v:?}");
            assert_eq!(
                refusal(kind, d, &v),
                super::refusal(kind, d, &v),
                "{kind:?} {v:?}"
            );
            let values_in = [s.to_string(), d.to_string(), s.to_string()];
            assert_eq!(
                expanded(kind, &values_in),
                super::expanded(kind, &values_in),
                "{values_in:?}"
            );
            assert_eq!(
                place(kind, &values_in, "4px"),
                super::place(kind, &values_in, "4px"),
                "{values_in:?}"
            );
            let cx = LowerCx {
                scale_declared: vec![d.into()],
            };
            assert_eq!(values(&cx, s), super::values(&cx, s), "{s:?} {d:?}");
            assert_eq!(px(n), super::px(n), "{n:?}");
        }
    }
    pub use k::{compare, witnesses};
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
    let probe = std::env::args().nth(1);
    let limit = if probe.is_some() { 1024 } else { 1_000_000 };
    SKIP.set(probe.unwrap_or_default()).unwrap();
    witnesses();
    let mut scalars = 0;
    for c in (0..=if limit == 1024 { 127 } else { 0x10ffff }).filter_map(char::from_u32) {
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
    let mut file = contract_syntax::parse(
        "component App\n  params\n    x: length = \"4px\"\n  view\n    text \"t\"\n",
    )
    .unwrap();
    let mut use_file=contract_syntax::parse("component App\n  params\n    a: length = \"4px\"\n    b: length = \"1px\"\n  view\n    column padding=\"1px\"\n      text \"t\"\n").unwrap();
    for i in 0..limit {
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
        selections(&s, i);
        uses(&mut use_file, &s, i);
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
        declarations(&mut file, i, &s, n, val, &range);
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
    for (i, name) in cl_ffi::EXPECTED.iter().enumerate() {
        assert!(OBSERVED[i].get().is_some(), "missing K receipt for {name}");
    }
    println!("invalid_utf8 {invalid}");
    for entry in "motion_phase class_sources occurrence_ids variable_cache carried_ids probe_stem probe_tables variable_selection motion_selection unused expanded place found written param_words call_name helper_literal grouped scoped source symbolic motion_text motion_template folded row layout var_text refusal whole_var reads_owner host_property completed scale_substitute scale_shadow columns ranged unfolded shadow_columns scale_refusal values px token_name full_name shown shown_index resolve names_a_param identities tokens declared unknown collisions folds fallback_warning number range byte_tag".split_whitespace(){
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

static OBSERVED: [std::sync::OnceLock<()>; cl_ffi::EXPECTED.len()] =
    [const { std::sync::OnceLock::new() }; cl_ffi::EXPECTED.len()];
fn observed(i: usize) {
    OBSERVED[i].get_or_init(|| ());
}

static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
fn skipping(name: &str) -> bool {
    SKIP.get().is_some_and(|s| s == name)
}
fn errors(v: Vec<LowerError>) -> Vec<(&'static str, String, Span)> {
    v.into_iter().map(|e| (e.id, e.message, e.span)).collect()
}
fn witnesses() {
    metadata_cases();
    written_cases();
    probes::material();
    probes::checked();
    let (value,issues)=component_leaf("f#C","C",&["x".into()],"param.x + param.abc",0,1);
    assert_eq!(value,format!("{} + param.abc",params::token_name("f#C","x")));
    assert_eq!(issues,["`param.abc`: `C` declares no param `abc` (its params: x)"]);
    package_test::check();
    for value in [
        ParamValue::Number(f64::MAX.next_down()),
        ParamValue::Number(f64::MAX),
        ParamValue::Number(f64::INFINITY),
        ParamValue::Str("1.7976931348623155e308".into()),
        ParamValue::Str("1.7976931348623157e308".into()),
        ParamValue::Str("1.7976931348623159e308".into()),
    ] {
        let mut p = token("a#C", "x");
        p.param.kind = "number".into();
        p.param.attrs.push(ParamAttr { name: "step".into(), value, span: Span::default() });
        let ps = [p];
        let (got, a) = names::declared(&ps);
        let (want, b) = params::declared(&ps);
        assert_eq!((errors(got), a), (errors(want), b), "{:?}", ps[0].param.attrs);
    }
    for second in ["t", "u"] {
        let mut ps = [token("a#C", "p0"), token("b#C", "p1")];
        ps[0].full = "a#C.x".into();
        ps[1].full = "b#C.y".into();
        ps[0].token = "t".into();
        ps[1].token = second.into();
        let got = names::Resolver::new(&ps, &[]);
        let want = params::Resolver::new(&ps, &[]);
        for q in ["a#C.x", "b#C.y"] {
            assert_eq!(got.resolve(q).unwrap().param.name, want.resolve(q).unwrap().param.name,
                "second token {second:?}, query {q:?}");
        }
    }

    use cl_ffi::*;
    {
        use contract_syntax::{Attr,Expr,Node};
        let span=Span::at(1,2,3,4);
        let attr=|value|Attr{name:"color".into(),value,span,written:true};
        let word=Expr::Str("VAR(--x)".into(),span);
        let binding=Expr::Let{name:"t".into(),value:Box::new(word.clone()),body:Box::new(Expr::Str("y".into(),span)),span};
        assert_eq!(live::parts(&binding),[3,0,1]);
        let add=Expr::Binary(contract_syntax::BinOp::Add,Box::new(Expr::Str("symbol:".into(),span)),Box::new(word.clone()),span);
        assert_eq!(live::parts(&add),[2]);
        let node=Node::Element{tag:"box".into(),attrs:vec![attr(word),attr(binding)],positional:vec![],children:vec![],span,instance:0};
        let Node::Element{attrs,..}=&node else{unreachable!()};
        candidates::check(attrs[0].clone());
        let mut timing=attr(Expr::Str("app.fast".into(),span));
        let tokens=[("app.fast".to_string(),"3ms".to_string())];
        let want=vec![(span,vec!["app.fast".to_string()])];
        assert_eq!(live::timed(&mut timing,Some("C"),&tokens),want);
        assert_eq!(timing.value,Expr::Str("app.fast".into(),span));
        timing.name="animation".into();
        assert_eq!(live::timed(&mut timing,None,&tokens),want);
        assert_eq!(timing.value,Expr::Str("3ms".into(),span));
        let mut motion=attrs.clone();
        for a in &mut motion {a.name="animation".into();}
        assert_eq!(live::motion_rows(&motion),[0,1]);
        motion[0].name="unknown".into();
        assert_eq!(live::motion_rows(&motion),[1]);
        for mut batch in [live::Batch::new(),live::Batch::elements()] {
        batch.group(attrs,|a|Some((Expr::Str("changed".into(),span),matches!(a.value,Expr::Let{..}))));
        let mut written=batch.commit();
        assert_eq!(written.next(),Some(Some(Expr::Str("changed".into(),span))));
        assert_eq!(written.next(),Some(None));
        }
        let mut doc=live::View::new();
        let root=doc.project(std::iter::once(std::slice::from_ref(&node)),|_|true);
        assert_eq!(doc.scan(true,&[]).len(),3);
        let expanded=doc.project(std::iter::once(std::slice::from_ref(&node)),|_|true);
        assert_eq!(doc.scan(false,&[root,expanded,0]),[(0,span,1),(1,span,3)]);
    }
    let mut file=contract_syntax::parse("component App\n  params\n    x: length = \"4px\"\n    y: number = \"2\"\n  view\n    text \"t\"\n").unwrap();
    file.components[0].params.identity = Some("app.forma#App".into());
    assert_eq!(names::identities(&file), params::identities(&file));
    let ps = params::tokens(&file);
    let ks = names::tokens(&file);
    let tokens = |v: &[params::ParamToken]| {
        v.iter()
            .map(|p| (p.token.clone(), p.full.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(tokens(&ks), tokens(&ps));
    let fold =
        |p: exact_forma::params::Params| p.list.iter().map(|v| v.from_design).collect::<Vec<_>>();
    assert_eq!(
        fold(names::folds(&ps, &[], Some("app.forma"))),
        fold(params::folds(&ps, &[], Some("app.forma")))
    );
    let bad = [
        token("f6059.contract#C", "x"),
        token("f264602.contract#C", "x"),
    ];
    assert_eq!(
        errors(names::collisions(&bad)),
        errors(params::collisions(&bad))
    );
    for (full, value, query) in [
        ("a#foo", "param.f00000000.foo.bar", "foo"),
        ("a#Card.r", "", "a#Card.r"),
        ("a#C.x", "pa", "C.x"),
    ] {
        let mut p=token("a#Card","r");
        p.full=full.into();
        p.token=value.into();
        let ps=[p];
        let ids=if value.is_empty() {vec!["a#Card".into()]} else {vec![]};
        let got=names::Resolver::new(&ps,&ids);
        let want=params::Resolver::new(&ps,&ids);
        for q in [query, full, value, ""] {
            let outcome=|r:Result<&params::ParamToken, LowerError>| {
                r.map(|p| (p.full.clone(),p.token.clone())).map_err(|e| (e.id,e.message))
            };
            assert_eq!(outcome(got.resolve(q)),outcome(want.resolve(q)), "{full} {q}");
            assert_eq!(got.names_a_param(q),want.names_a_param(q), "{full} {q}");
        }
        if !value.is_empty() {
            assert_eq!(names::shown("param.foo",&ps),params::shown("param.foo",&ps));
        }
    }
    let mut wrong = token("file#Card", "x");
    wrong.param.kind = "bad".into();
    let rows = [wrong];
    assert_eq!(
        errors(names::declared(&rows).0),
        errors(params::declared(&rows).0)
    );
    let mut d = exact_forma::Design::default();
    let at = exact_forma::At {
        value: "unknown".into(),
        line: 1,
        col: 2,
    };
    d.params.push(exact_forma::Token {
        name: at.clone(),
        value: at,
        kind: None,
        whens: vec![],
        meta: vec![],
    });
    assert_eq!(
        errors(names::unknown(&d, &ps, &[], 42)),
        errors(params::unknown(&d, &ps, &[], 42))
    );
    let defaults = pairs(
        ps.iter()
            .map(|p| (p.token.as_str(), p.param.default.as_str())),
    );
    let mut missed = [0; 2];
    let n = cl_params_unused(&defaults, b"", &mut [0; 8], &mut missed).unwrap();
    assert_eq!(n as usize, params::unused(&file).len());
    let mut rows = [0; 8];
    let kinds = pairs([("color", "1"), ("duration", "1"), ("easing", "1")].into_iter());
    assert_eq!(cl_motion_tokens(&kinds, &mut rows).unwrap(), 2);
    assert_eq!(&rows[..2], &[1, 2]);
    assert_eq!(
        cl_motion_tokens_and_var_tokens(true, true, false, true, false, false).unwrap(),
        7
    );
    let names = pairs([("param.a", ""), ("ink", "")].into_iter());
    assert_eq!(
        cl_var_tokens_tokens_from_parsed(&names, 2, true, &mut rows).unwrap(),
        1
    );
    assert_eq!(&rows[..2], &[1, 1]);
    let f = vec![(Span::default(), "var(--ink, green)".to_owned())];
    assert_eq!(
        vars::fallback_warning(&f).unwrap().message,
        contract_lower::var_tokens::fallback_warning(&f)
            .unwrap()
            .message
    );
    scaling::witnesses();
}

fn declarations(
    file: &mut contract_syntax::File,
    i: usize,
    s: &str,
    name: &str,
    val: &str,
    range: &str,
) {
    let c = &mut file.components[0];
    c.params.identity = if i % 3 == 0 { None } else { Some(s.into()) };
    let p = &mut c.params.list[0];
    p.kind = [
        "length",
        "number",
        "type",
        "easing",
        "icon",
        "duration",
        "box-shadow",
        s,
    ][i % 8]
        .into();
    let keys = [
        ("step", val),
        ("range", range),
        ("control", ["select", "token", s][i % 3]),
        ("priority", ["4", "3", "0", "-1", val][(i / 56) % 5]),
        ("options", s),
        ("control", "none"),
    ];
    p.attrs = keys[..(i / 8) % 7]
        .iter()
        .map(|&(k, v)| ParamAttr {
            name: k.into(),
            value: ParamValue::Str(v.into()),
            span: Span::default(),
        })
        .collect();
    assert_eq!(params::identities(file), names::identities(file), "{s:?}");
    let ps = params::tokens(file);
    let ks = names::tokens(file);
    let tokens = |v: &[params::ParamToken]| {
        v.iter()
            .map(|p| (p.token.clone(), p.full.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(tokens(&ks), tokens(&ps), "{s:?}");
    let (x, a) = names::declared(&ps);
    let (y, b) = params::declared(&ps);
    assert_eq!((errors(x), a), (errors(y), b), "{s:?} {val:?} {range:?}");
    let fs = vec![(Span::default(), format!("var(--{s}, {val})")); i % 4];
    assert_eq!(
        errors(vars::fallback_warning(&fs).into_iter().collect()),
        errors(
            contract_lower::var_tokens::fallback_warning(&fs)
                .into_iter()
                .collect()
        ),
        "{fs:?}"
    );
    let mut d = exact_forma::Design::default();
    let at = exact_forma::At {
        value: name.into(),
        line: 1,
        col: 2,
    };
    d.params.push(exact_forma::Token {
        name: at.clone(),
        value: at,
        kind: None,
        whens: vec![],
        meta: vec![],
    });
    let base = [token("a#Card", "x"), token("b#Row", "gap")];
    let ids = ["a#Card".to_string(), "b#Row".to_string()];
    assert_eq!(
        errors(names::unknown(&d, &base, &ids, 2)),
        errors(params::unknown(&d, &base, &ids, 2)),
        "{name:?}"
    );
    let mut collision = [
        token("f6059.contract#C", "x"),
        token("f264602.contract#C", "x"),
        token("a#C", "x"),
    ];
    collision[i % 3].identity = s.into();
    assert_eq!(
        errors(names::collisions(&collision)),
        errors(params::collisions(&collision)),
        "{s:?}"
    );
    let file_name = format!("{s}.forma");
    let mut token = token(&format!("{file_name}#C"), "x");
    if i % 2 == 0 {
        token.identity.push_str("#d")
    }
    let one = [token];
    let file = if i % 3 == 0 {
        None
    } else {
        Some(file_name.as_str())
    };
    assert_eq!(
        names::folds(&one, &[], file).list[0].from_design,
        params::folds(&one, &[], file).list[0].from_design,
        "{file:?}"
    );
}

mod style_rows {
    use crate::cl_ffi;
    include!(concat!(env!("CL_ADAPTER"),"/source_ids.rs"));
    pub fn compare(i:usize) {
        let k=(i%4) as u32;
        let other=(i%3) as u32;
        let (own,attrs,hits)=class_sources(&[k,1,2,k,1,3,4,2,3],&[1,0,0],&[k,1,k,other,4,2],&[1,2,3]);
        let sole=if other==1{1}else{u32::MAX};
        assert_eq!(own,[sole,sole,2]);
        assert_eq!(attrs,[1,0,0]);
        assert_eq!(hits,[0,2,u32::MAX]);
        let (flags,ids)=occurrence_ids(&[u32::MAX,1,k,0,2,other,1,2,1],&[2,2,1,2]);
        let value=k&1!=0 && other&1!=0;
        let quote=k&2!=0 || other&2!=0;
        let result=value as u32 + 2*quote as u32;
        assert_eq!(flags,[k,result,result]);
        assert_eq!(ids,[2,1]);
    }
}
mod storage {
    use crate::{cl_ffi,Span};
    include!(concat!(env!("CL_ADAPTER"),"/storage.rs"));
    pub fn compare(i:usize) {
        let (app,packages,theme,ok)=(i&1!=0,i&2!=0,i&4!=0,i&8!=0);
        let mut job=note_sources(app,packages,theme);
        assert_eq!(job[0],if app {0} else {u32::MAX});
        assert_eq!(cache_step(&mut job,1,[false;3],false),1);
        assert_eq!(cache_step(&mut job,2,[false;3],ok),2);
        assert_eq!(cache_step(&mut job,1,[false;3],false),2);
        assert_eq!(&job[4..],&[0,(app||packages||theme) as u32,(!app||ok) as u32]);
        let a=Span::at(1,2,3,4);
        let b=Span::at(1,2,3,5);
        let c=Span::at(1,2,4,4);
        let own=[a,a,if app {b} else {a}];
        let extra=[c,b,if theme {b} else {a}];
        let mut expected=vec![0];
        if packages && !own.contains(&b) && own.contains(&extra[2]) {expected.push(1);}
        assert_eq!(carried_ids(&own,&extra,&[1,4,4,packages as u32,5,6]),expected,"{i}");
    }
}
mod probes {
    use super::{Span,params::ParamToken};
    use exact_forma as forma;
    include!(concat!(env!("CL_ADAPTER"), "/checked.rs"));
    include!(concat!(env!("CL_ADAPTER"), "/fold.rs"));
    pub fn checked() {
        let mut f=exact_forma::check("forma app\ntheme\n  app.fast = 7ms\n  app.slow = 8ms\n",&exact_forma::Vocab::default()).unwrap();
        f.tokens.push(f.tokens[0].clone());
        assert_eq!(motion_projection(&f),vec![("app.fast".into(),"7ms".into()),("app.slow".into(),"8ms".into()),("app.fast".into(),"7ms".into())]);
        let t=crate::token("a#C","size");
        let a=Span::at(11,1,1,1);
        let b=Span::at(22,2,2,1);
        let set=[(t.token.clone(),a),(t.token.clone(),b)];
        assert_eq!(folded_sites(std::slice::from_ref(&t),&set,None),vec![(a,false)]);
        assert_eq!(folded_sites(&[t],&set,Some(b)),vec![(b,true)]);
        let index=Folded::new(&f);
        assert_eq!(index.pick("app.fast",false),Some(0));
        assert_eq!(index.pick("app.slow",false),Some(1));
        assert_eq!(index.pick("app.slow",true),None);
    }
    use crate::cl_ffi;
    include!(concat!(env!("CL_ADAPTER"), "/probe.rs"));
    pub fn material() {
        let design=exact_forma::parse("forma app\nparams\n  Tile.gap = 1px\n").unwrap();
        let v=exact_forma::At{line:22,col:7,value:"18px".to_owned()};
        let probe=probe_tables(&design,&[(0,&v)],"exact.probe0");
        assert_eq!(probe.params[0].value,v);
        assert_eq!(design.params[0].value.value,"1px");
    }
    pub fn compare(s:&str,i:usize) {
        let candidate=format!("exact.probe{}{}",i%8,s);
        let names=["exact.probe0","exact.probe1.dial2","exact.probe03",s,&candidate];
        let expected=(0..).map(|n|format!("exact.probe{n}"))
            .find(|stem| !names.iter().any(|n| n==stem || n.starts_with(&format!("{stem}.")))).unwrap();
        assert_eq!(probe_stem(names.into_iter()),expected,"{names:?}");
        let changes=[(i%7) as u32,3,(i%5) as u32];
        let mut want=[u32::MAX;9];
        want[..2].fill(1);
        for (ordinal,&index) in changes.iter().enumerate() {want[2+index as usize]=ordinal as u32;}
        assert_eq!(probe_plan(7,&changes),want,"{changes:?}");
    }
}
fn selections(s: &str, i: usize) {
    probes::compare(s,i);
    storage::compare(i);
    style_rows::compare(i);
    timing::phase(i);
    let declarations = [s, "param.x", "ink", "duration.fast"];
    let table = cl_ffi::pairs(declarations.iter().map(|&n| (n, "")));
    let mut rows = [0; 8];
    let checked = i % 6;
    let reuse = i % 2 == 0;
    let n =
        cl_ffi::cl_var_tokens_tokens_from_parsed(&table, checked as u32, reuse, &mut rows).unwrap();
    let expected: Vec<_> = declarations
        .iter()
        .enumerate()
        .take(if reuse { checked } else { declarations.len() })
        .filter(|(_, name)| !name.starts_with(params::PREFIX))
        .flat_map(|(i, _)| {
            [
                i as u32,
                if reuse || checked == declarations.len() {
                    i as u32
                } else {
                    u32::MAX
                },
            ]
        })
        .collect();
    assert_eq!(&rows[..2 * n as usize], expected, "{s:?} {checked}");
    let inputs = [
        ("duration", s),
        (s, "1"),
        ("easing", if reuse { "1" } else { "" }),
    ];
    let table = cl_ffi::pairs(inputs.iter().copied());
    let n = cl_ffi::cl_motion_tokens(&table, &mut rows).unwrap();
    let expected: Vec<_> = inputs
        .iter()
        .enumerate()
        .filter(|(_, (k, v))| {
            matches!(
                exact_forma::Kind::parse(k),
                Some(exact_forma::Kind::Duration | exact_forma::Kind::Easing)
            ) && !v.is_empty()
        })
        .map(|(i, _)| i as u32)
        .collect();
    assert_eq!(&rows[..n as usize], expected, "{s:?}");
}
fn uses(file: &mut contract_syntax::File, s: &str, i: usize) {
    let keys = [
        params::token_name("App", "a"),
        params::token_name("App", "b"),
    ];
    let a = if i % 2 == 0 { keys[1].as_str() } else { s };
    let b = if i % 3 == 0 { keys[0].as_str() } else { s };
    let read = format!(
        "{} {}",
        s,
        [keys[0].as_str(), keys[1].as_str(), "", "param.b"][i % 4]
    );
    let c = &mut file.components[0];
    c.params.list[0].default = a.to_owned();
    c.params.list[1].default = b.to_owned();
    let contract_syntax::Node::Element { attrs, .. } = &mut c.view[0] else {
        unreachable!()
    };
    attrs[0].value = contract_syntax::Expr::Str(read.clone(), Span::default());
    let defaults = cl_ffi::pairs([(keys[0].as_str(), a), (keys[1].as_str(), b)].into_iter());
    let mut indices = [0; 2];
    let n =
        cl_ffi::cl_params_unused(&defaults, read.as_bytes(), &mut [0; 8], &mut indices).unwrap();
    let expected: Vec<_> = params::unused(file)
        .into_iter()
        .map(|e| {
            file.components[0]
                .params
                .list
                .iter()
                .position(|p| p.span == e.span)
                .unwrap() as u32
        })
        .collect();
    assert_eq!(&indices[..n as usize], expected, "{read:?} {a:?} {b:?}");
}

mod package_test {
    use crate::cl_ffi;
    use exact_forma as forma;
    use contract_syntax::DesignSource;
    include!(concat!(env!("CL_ADAPTER"),"/package.rs"));
    mod vars {
        use super::*;
        use crate::probes::Folded;
        include!(concat!(env!("CL_ADAPTER"),"/declarations.rs"));
        pub fn compare() {
            let f=forma::check("forma app\ntheme\n  app.fast = 7ms\n  app.slow = 8ms\n",&forma::Vocab::default()).unwrap();
            let names=vec!["param.x".to_owned(),"app.slow".to_owned()];
            assert_eq!(variable_projection(&names,Some(&f),true),vec![(names[1].clone(),Some(forma::Kind::Duration))]);
        }
    }
    pub fn check() {
        vars::compare();
        let design=forma::parse("forma app\ntheme\n  kit.fast = 3ms\n").unwrap();
        let source=DesignSource{path:"kit.forma".into(),home:"kit".into(),source_id:7,bindable:false,package:Some("@scope/kit".into()),root:None,text:"forma kit\ntheme\n  kit.fast = 4ms\n  kit.next = 6ms\n".into()};
        let d=merged_design(Some(design),&[source]).unwrap();
        assert_eq!(d.tokens.len(),2);
        assert_eq!(d.tokens[0].value.value,"3ms");
        assert_eq!(d.tokens[1].name.line,(1<<28)+4);
    }
}

fn written_cases() {
    let mut ps:Vec<_>=["gap","pad","extra"].iter().map(|n|token("app.contract#Tile",n)).collect();
    for t in &mut ps {
        t.param.attrs.push(ParamAttr{name:"range".into(),value:ParamValue::Str("0..8".into()),span:Span::default()});
    }
    let ids=vec!["app.contract#Tile".into()];
    let vocab=exact_forma::Vocab::default();
    let project=|v:Vec<(u32,u32,LowerError)>|v.into_iter().map(|(l,c,e)|(l,c,e.id,e.message,e.span)).collect::<Vec<_>>();
    for (i,text) in ["  Tile.gap = 12px\n  Tile.pad = 19px\n", "  Tile.gap = 11px\n  Tile.pad = missing.value\n","  Tile.gap = 11px\n  Tile.pad = Tile.gap\n  Tile.extra = 14px\n","  Tile.gap = 5px\n"].iter().enumerate() {
        let d=exact_forma::parse(&format!("forma app\nparams\n{text}")).unwrap();
        let expected=project(params::written_ranges(&d,&ps,&ids,&vocab,None));
        if i==0 {assert_eq!(expected.len(),2);}
        assert_eq!(project(names::written_ranges(&d,&ps,&ids,&vocab,None)),expected,"{text}");
    }
}

fn metadata_cases() {
    let mut design=contract_syntax::DesignSource{path:"card.forma".into(),home:"kit/card.forma".into(),source_id:7,bindable:false,package:Some("@scope/kit".into()),root:Some("package".into()),text:String::new()};
    for i in 0..3 {
        design.text=match i {
            0=>"forma t\ncomponent Card\n  params\n    pad: length = 2px  in 0..8  step=1  group=Shape\n    gap: length = param.pad\n",
            1=>"forma t\ncomponent Card\n  params\n    pad: length = param.missing  range=0..8  bad=foo\n",
            _=>"invalid",
        }.into();
        let (expected,want)=params::design_tokens(&design);
        if i==0 {assert_eq!(expected.len(),2);}
        if i==1 {assert!(want.len()>=2);}
        let (got,actual)=names::design_tokens(&design);
        assert_eq!(errors(actual),errors(want));
        assert_eq!(got,expected);
        design.package=None;
        design.root=None;
    }
}
