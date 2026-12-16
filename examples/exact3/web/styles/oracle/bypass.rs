// Compiled in the reference tree beside the stock modules. The sibling
// adapters are private copies with one selectable early return at a time.
use super::{probe_styles as adapted, styles as original};
use exact_kernel_style::{
    style_tree::{StyleOp, StyleTree},
    NodeType, StyleId, StyleProps, StyleValue,
};
use exact_plan::{
    BindingKind, BindingsRange, BindingsRow, Code, KeyframesRow, NodesRow, SlotsRow, StrId,
    TypeKind, TypesId, TypesRow,
};

thread_local! {
    static ADAPTED:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};
    static FAULT:std::cell::Cell<u32>=const {std::cell::Cell::new(0)};
    static SKIP:std::cell::Cell<&'static str>=const {std::cell::Cell::new("")};
}
pub(crate) fn stock(name: &str) {
    assert!(!ADAPTED.get(), "adapter called the original Rust {name}");
}
pub(super) fn mask_fault() -> u32 {
    FAULT.get()
}
pub(super) fn skip(name: &str) -> bool {
    SKIP.get() == name
}

#[test]
fn harvest_styles_vectors_bypass() {
    let mut rejected = Vec::new();
    macro_rules! compare {
        ($entry:ident,$reference:expr,$actual:expr) => {{
            let want = $reference;
            ADAPTED.set(true);
            let got = $actual;
            ADAPTED.set(false);
            assert_eq!(want, got, stringify!($entry));
            SKIP.set(stringify!($entry));
            let bad = $actual;
            SKIP.set("");
            assert_ne!(want, bad, "skip survived {}", stringify!($entry));
            rejected.push(stringify!($entry));
        }};
    }
    let id = StyleId::Width;
    let mut style = StyleProps::default();
    style
        .set_dynamic(id, &StyleValue::Text("23px".into()))
        .unwrap();
    let mut p = exact_plan::Plan::default();
    for s in ["red", "fade", "to{opacity:1}", "fade 1s"] {
        p.strings.push(s);
    }
    for (kind, elem) in [
        (TypeKind::String, None),
        (TypeKind::Option, Some(TypesId(0))),
    ] {
        p.types.push(TypesRow {
            kind,
            elem,
            fields: Default::default(),
            name: StrId(0),
        });
    }
    p.code = vec![2, 0, 0, 0, 0, 5, 40, 2, 3, 0, 0, 0, 40].into();
    p.slots.push(SlotsRow {
        name: StrId(0),
        ty: TypesId(1),
        init: Code { offset: 0, len: 7 },
        owner: None,
        late: false,
        persist: false,
    });
    p.keyframes.push(KeyframesRow {
        name: StrId(1),
        css: StrId(2),
    });
    p.bindings.to_mut().push(BindingsRow {
        kind: BindingKind::Style,
        id: StyleId::Animation as u16,
        expr: Code { offset: 7, len: 6 },
        written: true,
    });
    p.nodes.to_mut().push(NodesRow {
        node_type: 0,
        parent: None,
        arm: None,
        order: 0,
        handlers: Default::default(),
        bindings: BindingsRange { start: 0, len: 1 },
        surface: None,
    });
    let plan = crate::plan::Plan::new(&p);
    compare!(
        payload,
        crate::option_color::payload(&plan, 0),
        super::probe_options::payload(&plan, 0)
    );
    compare!(
        stylesheet,
        crate::keyframes::stylesheet(&plan),
        super::probe_frames::stylesheet(&plan)
    );
    compare!(
        html_css,
        original::html_css("<", original::HtmlCss::Attribute),
        adapted::html_css("<", adapted::HtmlCss::Attribute)
    );
    compare!(css_name, original::css_name(id), adapted::css_name(id));
    compare!(
        disposition,
        format!("{:?}", original::disposition(id)),
        format!("{:?}", adapted::disposition(id))
    );
    compare!(
        unsupported,
        original::unsupported(StyleId::Translate),
        adapted::unsupported(StyleId::Translate)
    );
    compare!(
        pattern_length,
        original::pattern_length(id),
        adapted::pattern_length(id)
    );
    compare!(
        part,
        original::part(StyleId::PressColor),
        adapted::part(StyleId::PressColor)
    );
    compare!(iter, original::STYLES.len(), adapted::STYLES.iter().count());
    compare!(
        into_iter,
        original::STYLES.len(),
        (&adapted::STYLES).into_iter().count()
    );
    compare!(
        value,
        original::value(&style, id, original::Printer::Length, &plan),
        adapted::value(&style, id, adapted::Printer::Length, &plan)
    );
    compare!(
        declaration,
        original::declaration(&style, id, &plan),
        adapted::declaration(&style, id, &plan)
    );
    compare!(
        paired_value,
        original::paired_value(style.get(id)),
        adapted::paired_value(style.get(id))
    );
    compare!(
        paired_shadow,
        original::paired_shadow(&style),
        adapted::paired_shadow(&style)
    );
    compare!(
        root_value,
        original::root_value(&style),
        adapted::root_value(&style)
    );
    compare!(
        font_faces,
        original::font_faces(&plan),
        adapted::font_faces(&plan)
    );
    let local = "var(--exact-safe-area-inset-top)";
    // Change the returned ABI word without changing the CSS or stock answer.
    for css in ["23px", local, "var(--exact-keyboard-inset-bottom)"] {
        let want = original::reads_local_inset(css);
        for fault in [1, 0x8000_0000] {
            FAULT.set(fault);
            let got = adapted::reads_local_inset(css);
            FAULT.set(0);
            assert_eq!(got, want ^ fault, "discarded K mask for {css}");
        }
    }
    compare!(
        reads_local_inset,
        original::reads_local_inset(local),
        adapted::reads_local_inset(local)
    );
    compare!(
        local_insets,
        {
            let mut out = String::new();
            original::local_insets(&mut out, "body", 1);
            out
        },
        {
            let mut out = String::new();
            adapted::local_insets(&mut out, "body", 1);
            out
        }
    );
    let mut host = original::LayoutDefaults::default();
    let mut client = adapted::LayoutDefaults::default();
    compare!(
        mark,
        host.mark("h2", true, false, style.mask),
        client.mark("h2", true, false, style.mask)
    );
    compare!(css, host.css(), client.css());
    compare!(
        control_paint,
        original::control_paint(&plan, &mut Default::default()),
        adapted::control_paint(&plan, &mut Default::default())
    );
    for handle in [0, 1, 123, u16::MAX] {
        let mut missing = StyleProps::default();
        missing.mask.set(StyleId::FontFamily);
        missing.font_family = handle;
        let want = original::value(
            &missing,
            StyleId::FontFamily,
            original::Printer::FontStack,
            &plan,
        );
        assert!(want.is_err());
        assert_eq!(
            want,
            adapted::value(
                &missing,
                StyleId::FontFamily,
                adapted::Printer::FontStack,
                &plan
            )
        );
    }
    let mut tree = StyleTree::new();
    tree.apply(&[
        StyleOp::CreateView {
            id: 1,
            node_type: NodeType::View,
        },
        StyleOp::SetStyle {
            id: 1,
            patch: Box::new(style),
        },
    ])
    .unwrap();
    let node = tree.node(1).unwrap();
    compare!(
        node_styles,
        original::node_styles(&node, 0, &plan, &mut Default::default(), None, None),
        adapted::node_styles(&node, 0, &plan, &mut Default::default(), None, None)
    );
    std::fs::write(
        std::path::Path::new(&std::env::var("TMPDIR").unwrap()).join("refused.txt"),
        rejected.join("\n"),
    )
    .unwrap();
}

// Shuffle bindings independently of the rules. Every fourth binding repeats
// and every fourth rule is unused. Duplicate rule rows must still be emitted.
#[test]
fn harvest_styles_vectors_scale() {
    use std::time::Instant;
    let mut samples = Vec::new();
    for n in [512u32, 1024, 2048, 4096, 8192] {
        let mut p = exact_plan::Plan::default();
        let mut code = Vec::new();
        for i in 0..n {
            p.strings.push(&format!("frame{i:05}"));
        }
        p.strings.push("to{opacity:1}");
        for i in 0..n {
            let rule = KeyframesRow {
                name: StrId(n - 1 - i),
                css: StrId(n),
            };
            p.keyframes.push(rule.clone());
            if i % 16 == 0 {
                p.keyframes.push(rule);
            }
            let name = (i * 157) % n;
            let name = if name % 4 == 0 { name + 1 } else { name };
            let offset = code.len() as u32;
            code.push(2);
            code.extend(name.to_le_bytes());
            code.push(40);
            p.bindings.to_mut().push(BindingsRow {
                kind: BindingKind::Style,
                id: StyleId::Animation as u16,
                expr: Code { offset, len: 6 },
                written: true,
            });
        }
        p.code = code.into();
        p.nodes.to_mut().push(NodesRow {
            node_type: 0,
            parent: None,
            arm: None,
            order: 0,
            handlers: Default::default(),
            bindings: BindingsRange { start: 0, len: n },
            surface: None,
        });
        let plan = crate::plan::Plan::new(&p);
        let start = Instant::now();
        let want = crate::keyframes::stylesheet(&plan);
        let rust_ns = start.elapsed().as_nanos();
        assert_eq!(want.matches("@keyframes ").count(), (n * 13 / 16) as usize);
        let start = Instant::now();
        let got = super::probe_frames::stylesheet(&plan);
        let linked_ns = start.elapsed().as_nanos();
        assert!(want == got, "keyframe bytes differ at {n} bindings");
        samples.push(serde_json::json!({
            "names":n,"distinct_used":n*3/4,"rules":n+n/16,
            "bytes":got.len(), "rust_ns":rust_ns,"linked_ns":linked_ns
        }));
    }
    std::fs::write(
        std::path::Path::new(&std::env::var("TMPDIR").unwrap()).join("scale.json"),
        serde_json::to_string(&samples).unwrap(),
    )
    .unwrap();
}
