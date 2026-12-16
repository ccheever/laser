use crate::{
    P, PlanBuilder, binding, emit,
    kh::bridge::*,
    pack::{self, Wire, word},
};
use exact_kernel_style::{
    ColorValue as C, StyleId as S, StyleProps,
    style::{Dimension, theme},
};
use exact_plan::Value as V;
fn new() -> PlanBuilder {
    PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1)
}
pub fn all() {
    for (id, s) in [
        (S::Width, ""),
        (S::Width, " inherit "),
        (S::Width, " UnSeT "),
        (S::FontFamily, "inherit"),
        (S::FontFamily, "REVERT"),
        (S::FontFamily, "revert-layer"),
        (S::FontFamily, "initial"),
        (S::TextColor, "CurrentColor"),
        (S::ColorScheme, "normal"),
        (S::Rotate, "none"),
        (S::RotateAxis, "none"),
        (S::Height, "none"),
        (S::Height, "-exact-grouped-section-width"),
        (S::Height, "-exact-heading-small-title-weight"),
        (S::Height, "-exact-list-row-inset"),
        (S::Height, "-exact-not-a-metric"),
    ] {
        emit(
            "unset",
            s.as_bytes(),
            id as u64,
            &[unsets(id as u16, &V::str(s)).into()],
        );
    }
    // An id that is no style unsets nothing, even for `unset`.
    for s in ["unset", "inherit"] {
        emit("unset", s.as_bytes(), 0xfffe, &[unsets(0xfffe, &V::str(s)).into()]);
    }
    for (id, v) in [
        (S::FontFamily, V::str("initial")),
        (S::FontFamily, V::str("bogus")),
        (S::FontFamily, V::Number(1.)),
        (S::FontFamily, V::Number(2.)),
        (S::FontFamily, V::Number(-1.)),
        (S::FontFamily, V::Number(0.5)),
        (S::FontFamily, V::Number(1e40)),
        (S::Width, V::str(" AUTO\t")),
        (S::Height, V::str("15%")),
        (S::Width, V::Number(32.)),
        (S::Width, V::Unit),
        (S::Rotate, V::str("none")),
    ] {
        let mut patch = StyleProps::default();
        let init = patch.font_family;
        let (tag, bits) = match set_style(&mut patch, id as u16, &v, 2) {
            Err(BridgeError::StyleKind { .. }) => (1, 0),
            Err(BridgeError::FontStack { index, .. }) => (2, index as u64),
            Ok(S::FontFamily) => (3, f64::from(patch.font_family).to_bits()),
            Ok(S::Rotate) => (7, 0),
            Ok(style) => match if style == S::Width {
                patch.width.clone()
            } else {
                patch.height.clone()
            } {
                Dimension::Auto => (5, 0),
                Dimension::Percent(n) => (6, f64::from(n).to_bits()),
                Dimension::Points(n) => (3, f64::from(n).to_bits()),
                _ => unreachable!(),
            },
            other => panic!("{other:?}"),
        };
        let mut w = Wire::default();
        w.words(&[id as u32, init.into()]);
        w.value(&v);
        emit("style", &w.0, tag, &bits.to_le_bytes());
    }
    for (s, written) in [
        ("mode=light", false),
        ("mode=dark", true),
        ("mode=missing", true),
        ("-exact-platform-color(other)", true),
    ] {
        let mut b = new();
        b.axis("mode", &["dark", "light"]);
        let mut x = binding(&mut b, P::Text, "");
        x.id = S::Mode as u16;
        x.written = written;
        let mut patch = StyleProps::default();
        let ok = set_binding_style(&mut patch, &x, &V::str(s), b.plan()).is_ok();
        let mut w = Wire::default();
        w.words(&[written.into()]);
        w.value(&V::str(s));
        w.0.extend(pack::plan(b.plan(), &[]));
        emit(
            "mode",
            &w.0,
            if ok { patch.mode as u64 } else { 0 },
            &[patch.written.has(S::Mode).into()],
        );
    }
    // A binding for a style other than Mode: the written-metric refusal, an
    // unknown id, a platform colour inside and outside the plan's strings.
    // 0 accepted, 8 unknown style, 9 wrong kind.
    for (id, s, written, keep) in [
        (S::Width as u16, V::str("-exact-grouped-section-width"), true, false),
        (S::Width as u16, V::str(" auto "), true, false),
        (S::Height as u16, V::str("-exact-grouped-section-width"), false, false),
        (S::Width as u16, V::str("15%"), true, false),
        (S::Width as u16, V::Number(32.), true, false),
        (S::BackgroundColor as u16, V::str("-exact-platform-color(ios labelColor, #000)"), true, false),
        (S::BackgroundColor as u16, V::str("-exact-platform-color(ios labelColor, #000)"), true, true),
        (S::TextColor as u16, V::str("red"), true, false),
        (S::TextColor as u16, V::str("-exact-grouped-section-width"), true, false),
        (0xfffe, V::str("auto"), true, false),
        (0xfffe, V::str("-exact-grouped-section-width"), true, false),
        (0xfffe, V::str("-exact-platform-color(ios labelColor, #000)"), false, false),
    ] {
        let mut b = new();
        b.axis("mode", &["dark", "light"]);
        if keep {
            b.str(s.text());
        }
        let mut x = binding(&mut b, P::Text, "");
        x.id = id;
        x.written = written;
        let mut patch = StyleProps::default();
        let code = match set_binding_style(&mut patch, &x, &s, b.plan()) {
            Ok(_) => 0,
            Err(BridgeError::UnknownStyle(_)) => 8,
            Err(BridgeError::StyleKind { .. }) => 9,
            Err(e) => panic!("{id} {s:?}: {e:?}"),
        };
        let mut v = Wire::default();
        v.value(&s);
        let mut w = Wire::default();
        w.words(&[id.into(), written.into(), word(v.0.len())]);
        w.0.extend(&v.0);
        w.0.extend(pack::plan(b.plan(), &[]));
        emit("plan_style", &w.0, code, b"");
    }
    for s in [
        "#ff0000",
        "light-dark(red, blue)",
        "none",
        "CanvasText",
        "transparent",
        "red",
        "bad",
        "var(--exact-accent, Canvas)",
        "var(--exact-accent, -exact-label)",
        "var(--exact-accent, var(--exact-linktext))",
        "-exact-label",
    ] {
        let (tag, a, b) = match role_colour(s) {
            Some(C::Fixed(c)) => (1, c.0, 0),
            Some(C::LightDark(a, b)) => (2, a.0, b.0),
            None => (0, 0, 0),
            Some(C::Role(r)) => (3, u32::from(r), 0),
            a => panic!("{s}: {a:?}"),
        };
        emit(
            "role",
            s.as_bytes(),
            tag,
            &[a.to_le_bytes(), b.to_le_bytes()].concat(),
        );
    }
    let build = || {
        let mut b = new();
        b.axis("mode", &["dark", "light"]);
        b.theme_token("paint", "Canvas", "red", 0, &["black", "white"]);
        b.theme_token("family", "", "serif", 6, &[]);
        b.theme_token("heading", "", "italic 400 12px/1.5 serif", 5, &[]);
        b.theme_token("tint", "LinkText", "red", 0, &[]);
        b.node(0, None, None, 0, &[], &[], None);
        b.finish().unwrap()
    };
    let finished = build();
    let p = &finished;
    assert_eq!(role_overrides(p).iter().map(|x|x.0).collect::<Vec<_>>(), [0,2]);
    for tuple in [0, 1, 7] {
        let table = theme_table_at(p, tuple);
        let scope = theme::bind(&table);
        let mut expected = Wire::default();
        for name in ["paint", "Canvas", "family", "heading", "tint", "LinkText"] {
            expected.optional(theme::declared(name).as_deref());
        }
        drop(scope);
        emit("theme", &pack::plan(p, &[]), tuple as u64, &expected.0);
    }
    // Type tokens with one weight too many or a word that is no weight, a
    // colour token naming a stack (only a family or type token resolves
    // one), and a kind past the last, which declares nothing.
    let tokens: &[(&str, u8)] = &[
        ("400 500 12px serif", 5),
        ("italic italic 12px serif", 5),
        ("bold 12px serif", 5),
        ("70000 12px serif", 5),
        ("400 italic 12px serif", 5),
        ("italic 400 12px serif", 5),
        ("12px serif", 5),
        ("serif", 6),
        ("serif", 0),
        ("serif", 1),
        ("serif", 4),
        ("red", 7),
        ("serif", 9),
    ];
    let mut b = new();
    for (i, &(value, kind)) in tokens.iter().enumerate() {
        b.theme_token(&format!("t{i}"), "", value, kind, &[]);
    }
    b.node(0, None, None, 0, &[], &[], None);
    let typed = b.finish().unwrap();
    let table = theme_table_at(&typed, 0);
    let scope = theme::bind(&table);
    let mut expected = Wire::default();
    for i in 0..tokens.len() {
        expected.optional(theme::declared(&format!("t{i}")).as_deref());
    }
    drop(scope);
    emit("typeface", &pack::plan(&typed, &[]), tokens.len() as u64, &expected.0);
    // A second plan's first edits differ from its originals in the value
    // alone or in one slice alone (another plan, so no edit carries over).
    let second = build();
    let sequences: [(&exact_plan::Plan, &[(&str, &str, &[&str])]); 2] = [
        (p, &[
            ("paint", "red", &["black", "white"][..]),
            ("paint", "green", &["green", "yellow"]),
            ("paint", "green", &["green", "yellow"]),
            ("missing", "red", &[]),
            ("paint", "brown", &["purple"]),
            ("paint", "blue", &[]),
            ("", "", &[]),
        ]),
        (&second, &[
            ("paint", "red", &["black", "grey"][..]),
            ("tint", "blue", &[]),
            ("tint", "red", &[]),
            ("paint", "red", &["black", "white"]),
            ("paint", "red", &["black", "white"]),
        ]),
    ];
    for (p, edits) in sequences {
        let mut actions = Wire::default();
        let mut results = Wire::default();
        for &(name, value, slices) in edits {
            let mut token = Wire::default();
            if name.is_empty() {
                let _ = role_overrides(p);
                results.words(&[0]);
            } else {
                token.blob(name.as_bytes());
                token.blob(value.as_bytes());
                token.words(&[word(slices.len())]);
                for s in slices {
                    token.blob(s.as_bytes());
                }
                results.words(&[edit_token(p, name, value, slices).into()]);
            }
            actions.blob(&token.0);
            let old = set_tuple(1);
            let table = theme_table(p);
            let scope = theme::bind(&table);
            results.blob(theme::declared("paint").unwrap().as_bytes());
            results.words(&[std::sync::Arc::ptr_eq(&table, &theme_table(p)).into()]);
            drop(scope);
            set_tuple(old);
        }
        let mut w = Wire::default();
        w.blob(&actions.0);
        w.0.extend(pack::plan(p, &[]));
        emit("edits", &w.0, 0, &results.0);
    }
    for css in [
        "bad",
        "from {opacity:0} to {opacity:1}",
        "to {opacity:.75} from {opacity:.1; animation-timing-function: ease-in}",
        "50% { color:red } 70% { scale:2 }",
        "40%{ opacity: .5; animation-timing-function:steps(2,end) }",
        "wrong {opacity:1}",
        "to {???}",
        "from {opacity:0",
        "to {height:0}",
    ] {
        let mut b = new();
        b.keyframes("bounce", css);
        let table = keyframes(b.plan());
        let mut expected = Wire::default();
        for _ in 0..2 {
            let mut animations = exact_motion::Animations::parse("1s bounce, 2s absent").unwrap();
            let lines = table.resolve(&mut animations);
            expected.words(&[word(animations.0.len())]);
            for a in &animations.0 {
                let rule = exact_motion::Keyframes::parse(css).unwrap();
                assert_eq!(a.keyframes, rule);
                expected.words(&[word(rule.0.len())]);
                for f in rule.0.iter() {
                    expected.0.extend(f.offset.to_bits().to_le_bytes());
                    expected.words(&[word(f.values.len()), word(f.dark.len())]);
                    for (property, v) in f.values.iter().chain(&f.dark) {
                        expected.words(&[*property as u32]);
                        for n in [v.x, v.y, v.z, v.w] {
                            expected.0.extend(n.to_bits().to_le_bytes());
                        }
                        expected.words(&[v.oklab.into()]);
                    }
                }
            }
            for line in lines {
                expected.blob(line.as_bytes());
            }
        }
        emit(
            "frames",
            &pack::plan(b.plan(), &[]),
            exact_motion::Keyframes::parse(css).is_ok() as u64,
            &expected.0,
        )
    }
}
fn paint(p: &exact_plan::Plan, s: &str) {
    use exact_kernel_style::PropValue;
    let mut refused = vec![];
    let text = atom_face_paint(p, P::AtomFaces, PropValue::Str(s.into()), &mut refused);
    let mut w = Wire::default();
    w.blob(s.as_bytes());
    w.0.extend(pack::plan(p, &[]));
    let mut exp = Wire::default();
    exp.blob(text.as_str().unwrap().as_bytes());
    for line in refused {
        exp.blob(line.as_bytes());
    }
    emit("paint", &w.0, 0, &exp.0);
}
pub fn paints() {
    use exact_kernel_style::PropValue;
    let mut b = new();
    b.theme_entry("ink", "", "#122334");
    b.node(0, None, None, 0, &[], &[], None);
    let p = b.finish().unwrap();
    role_overrides(&p);
    for s in [
        "no",
        "null",
        "{}",
        "[]",
        " [ true , false , null, 3.75, [\"x\",{}] ] ",
        r##"[{"color":"red","backgroundColor":"#fff8","title":"ab"}]"##,
        r##"[{"color":"invalid","backgroundColor":"bad!"},{"color":"   "},{"color":"#f00"}]"##,
        r##"[{"backgroundColor":"light-dark(black, white)","color":"CanvasText"}]"##,
        r##"[{"color":"red","color":"blue","x":{"name":1},"z":[]},{"color":15}]"##,
        r##"[{"color":"ink","backgroundColor":"-exact-platform-color(ios:foo)"}]"##,
        r##"[{"color":"-exact-label","backgroundColor":"-apple-system-secondary-label"}]"##,
    ] {
        paint(&p, s);
    }
    // Token names that are not identifiers (audit finding 2): a hex
    // literal stays a literal, a name with a space or '#' names no token,
    // a blank face is neither painted nor refused, a synthetic name with a
    // parenthesis is read whole, and a token whose value is no colour
    // leaves the face's text to the legacy parser.
    let mut b = new();
    for (name, value) in [
        ("x", "red"),
        ("y", "color(display-p3 1 0 0)"),
        ("a b", "blue"),
        ("#fff", "red"),
        ("red", "blue"),
        ("", "red"),
        ("lime", "nonsense"),
        ("tint(1)", "#123456"),
        ("a#b", "red"),
    ] {
        b.theme_entry(name, "", value);
    }
    b.node(0, None, None, 0, &[], &[], None);
    let p = b.finish().unwrap();
    for s in [
        r##"[{"color":"#fff","backgroundColor":"a b"},{"color":"","backgroundColor":"  "}]"##,
        "[{\"color\":\"\u{3000}\",\"backgroundColor\":\"Z\"}]",
        r##"[{"color":"red","backgroundColor":" x "},{"color":"lime","backgroundColor":"a#b"}]"##,
        "[{\"color\":\"tint(1)\",\"backgroundColor\":\"\u{3000}x\u{3000}\"}]",
    ] {
        paint(&p, s);
    }
    // A row whose role follows the accent is no entry, so a later row of
    // the same name answers; a document that is no array stays as written.
    let mut b = new();
    for (name, role, value) in [("x", "LinkText", "blue"), ("x", "", "red"), ("Canvas", "LinkText", "blue")] {
        b.theme_entry(name, role, value);
    }
    b.node(0, None, None, 0, &[], &[], None);
    let p = b.finish().unwrap();
    for s in [
        r##"[{"color":"x","backgroundColor":"Canvas"}]"##,
        r##" {"color" : "red"} "##,
    ] {
        paint(&p, s);
    }
    for s in [
        "",
        "{",
        "[",
        "not json",
        "{\"x\":}",
        "[1,]",
        "x",
        "[1 2]",
        "[1e500]",
        "{\"a\":2,}",
        "[truX]",
        "\"\\x\"",
        "{\"x\" 1}",
    ] {
        let message = crate::kh::decorations::decode(s).unwrap_err();
        emit(
            "syntax",
            s.as_bytes(),
            0,
            message.strip_prefix("decorations: ").unwrap().as_bytes(),
        );
    }
}

// The typed kernel owns intern handles. Feed the actual stored wire text
// back as the completion when replaying the K state machine in isolation.
pub fn scoped() {
    use exact_kernel_style::{PropValue, gradient::{color_text,ColorText}};
    use crate::kh::decorations::face_color;
    for s in ["color(display-p3 1 0 0)", "light-dark(red, color(display-p3 1 0 0))",
        "-exact-platform-color(ios labelColor, light-dark(red, blue))",
        "color(--rec709 0.1 0.2 0.3)", "color(--missing 0 0 1)"] {
        let c=face_color(s);
        assert_eq!(role_colour(s),c);
        let tag=match c {
            Some(C::Wide(_))=>4,
            Some(C::Platform(_))=>5,
            Some(C::Profiled(_))=>6,
            None if s.contains("--missing")=>6,
            _=>panic!("{s} {c:?}")
        };
        let mut reply=String::new();
        if let Some(c)=c {color_text(&mut reply,c,ColorText::Wire);}
        let mut b=new();
        b.str(s);
        let p=b.plan();
        let data=format!(r#"[{{"color":"{s}","backgroundColor":"bad"}},{{"color":"red"}}]"#);
        let mut bad=vec![];
        let text=atom_face_paint(p,P::AtomFaces,PropValue::Str(data.as_str().into()),&mut bad);
        let mut w=Wire::default();
        for v in [s,reply.as_str(),data.as_str()] { w.blob(v.as_bytes()); }
        w.0.extend(pack::plan(p,&[]));
        let mut exp=Wire::default();
        exp.blob(text.as_str().unwrap().as_bytes());
        for v in bad { exp.blob(v.as_bytes()); }
        emit("handle",&w.0,tag,&exp.0);
    }
    // A token's value is parsed as written: U+3000 is not trimmed from it
    // (audit finding 2), so the profile interner refuses it.
    let ink="\u{3000}color(--rec709 0.1 0.2 0.3)\u{3000}";
    let mut b=new();
    b.theme_entry("ink","",ink);
    b.node(0, None, None, 0, &[], &[], None);
    let p=b.finish().unwrap();
    let c=exact_kernel_style::style::profiled::parse_profiled(ink);
    let mut reply=String::new();
    if let Some(c)=c {color_text(&mut reply,c,ColorText::Wire);}
    let data=r#"[{"color":"ink","backgroundColor":"bad"}]"#;
    let mut bad=vec![];
    let text=atom_face_paint(&p,P::AtomFaces,PropValue::Str(data.into()),&mut bad);
    let mut w=Wire::default();
    for v in [ink,reply.as_str(),data] { w.blob(v.as_bytes()); }
    w.0.extend(pack::plan(&p,&[]));
    let mut exp=Wire::default();
    exp.blob(text.as_str().unwrap().as_bytes());
    for v in bad { exp.blob(v.as_bytes()); }
    emit("handle",&w.0,6,&exp.0);
    // A request for a later field resumes there, not at the first face.
    let s="color(display-p3 1 0 0)";
    let mut reply=String::new();
    color_text(&mut reply,face_color(s).unwrap(),ColorText::Wire);
    let mut b=new();
    b.str(s);
    let p=b.plan();
    let data=format!(r#"[{{"color":"red"}},{{"color":"bad","backgroundColor":"{s}"}}]"#);
    let mut bad=vec![];
    let text=atom_face_paint(p,P::AtomFaces,PropValue::Str(data.as_str().into()),&mut bad);
    let mut w=Wire::default();
    for v in [s,reply.as_str(),data.as_str()] { w.blob(v.as_bytes()); }
    w.0.extend(pack::plan(p,&[]));
    let mut exp=Wire::default();
    exp.blob(text.as_str().unwrap().as_bytes());
    for v in bad { exp.blob(v.as_bytes()); }
    emit("handle",&w.0,4,&exp.0);
    // face_color with a bound theme reads a token only where Rust's
    // resolved does; each name below is a token, so it is read exactly
    // when the text names one.
    {
        let tokens=[(ink,"ink"),("red","#fff"),("blue","a b"),("red",""),("red","x"),("nonsense","lime"),("blue","red"),("green","tint(1)"),("red","a#b")];
        let _scope=theme::declarations(tokens.iter().map(|(v,n)| (*n,*v,false)));
        for s in ["ink","#fff","a b","","\u{3000}","x"," x ","\u{3000}x","lime","red","tint(1)","a#b"," #fff"] {
            let named=theme::resolved(s,|_| ()).is_some();
            emit("scoped",s.as_bytes(),named as u64,format!("{:?}",face_color(s)).as_bytes());
        }
    }
    let _scope=theme::declarations([("token","#123456",false)]);
    assert_eq!(face_color("token"),face_color("#123456"));
    let mut bad=vec![];
    let result=atom_face_paint(new().plan(),P::AtomFaces,r#"[{"color":"token"}]"#.into(),&mut bad);
    assert!(bad.is_empty());
    assert_eq!(result.as_str(),Some(r##"[{"color":"#123456ff"}]"##));
}

pub fn limits() {
    use exact_kernel_style::style::roles;
    let mut b = new();
    b.theme_token("paint", "Canvas", "red", 0, &[]);
    let mut x = binding(&mut b, P::Text, "");
    x.id = S::FontFamily as u16;
    let mut patch = StyleProps::default();
    for written in [true, false] {
        x.written = written;
        assert!(matches!(set_runtime_font_style(&mut patch, &x, 1, 2), Ok(S::FontFamily)));
        assert_eq!(patch.font_family, 1);
        assert_eq!(patch.written.has(S::FontFamily), written);
        x.written = !written;
        assert!(matches!(set_runtime_font_style(&mut patch, &x, 2, 2), Err(BridgeError::FontStack{..})));
        assert_eq!(patch.font_family, 1);
        assert_eq!(patch.written.has(S::FontFamily), written);
    }
    b.node(0, None, None, 0, &[], &[], None);
    let table = set_role_overrides(&b.finish().unwrap());
    assert!(std::rc::Rc::ptr_eq(&table, &roles::installed().unwrap()));
    assert_eq!(table.overrides(), vec![(0, role_colour("red").unwrap())]);
}
