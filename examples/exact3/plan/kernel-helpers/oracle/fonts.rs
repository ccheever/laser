use crate::{
    P, PlanBuilder, binding, emit,
    kh::bridge::*,
    pack::{self, Wire, word},
};
use exact_plan::{BindingKind, StackMemberKind as Kind, Value as V};
pub fn all() {
    for s in [
        "",
        "a",
        "a,",
        "a,,b",
        "'a",
        "b\\",
        "'a,b', serif",
        "a\\,b",
        "a\\\"b",
        "''",
        " \u{3000}Élan\u{a0},'serif'",
        "9x",
        "--",
        "-2",
        "-α",
        "x1",
        "A B",
        "a.b",
        "\\30 2",
        "\\0000301",
        "\\\n",
        "serif X",
        "SeRiF",
        "inherit",
        "default",
        "INITIAL",
        "revert-layer",
        "inherit X",
        "math y",
        // Every generic family before a second word, and every keyword alone.
        "sans-serif y",
        "Cursive y",
        "fantasy y",
        "monospace y",
        "system-UI y",
        "mathy y",
        "unset",
        "Revert",
        "revert y",
        "SERIF,system-ui",
        "foo, \"bar\"",
        "a\"b\"",
        "-",
        "'foo\\'bar'",
        "a \\x",
        "a,b,c",
        &vec!["a"; 64].join(","),
        &vec!["a"; 65].join(","),
    ] {
        let mut w = Wire::default();
        for r in runtime_family_members(s) {
            w.blob(r.name.as_bytes());
            w.words(&[r.quoted.into()]);
        }
        emit("members", s.as_bytes(), 0, &w.0);
    }
    let mut fonts = RuntimeFonts::default();
    let mut ops = Wire::default();
    let mut exp = Wire::default();
    for (s, n) in [
        ("z", 3),
        ("a", 3),
        ("bad!", 3),
        ("a", 9),
        ("é", 65534),
        ("b", 65533),
        ("", 1),
        ("b", 3),
        ("a", 3),
        ("c", 65536),
        ("", 0),
        ("X", 65535),
    ] {
        ops.blob(s.as_bytes());
        ops.words(&[n]);
        if s.is_empty() {
            fonts.truncate(n as usize);
        } else {
            exp.words(&[fonts.intern(s, n as usize).map_or(u32::MAX, u32::from)]);
        }
        exp.words(&[word(fonts.names().len())]);
        for name in fonts.names() {
            exp.blob(name.as_bytes());
        }
        for (name, id) in fonts.interned() {
            exp.blob(name.as_bytes());
            exp.words(&[id.into()]);
        }
    }
    emit("intern", &ops.0, 0, &exp.0);
    let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    let f = b.font_family("Foo Bar", &[]);
    b.font_stack(&[(Kind::Family, Some(f)), (Kind::Serif, None)]);
    let root = b.node(0, None, None, 0, &[], &[], None);
    let child = b.node(0, Some(root), None, 0, &[], &[], None);
    b.axis("mode", &["dark", "light"]);
    b.theme_token("type", "", "abc", 5, &["abc", "def"]);
    b.theme_token("family", "", "foo", 6, &[]);
    b.theme_entry("color", "", "red");
    let mut bind = binding(&mut b, P::Text, "");
    let p = b.plan();
    for s in [
        "serif",
        "'serif'",
        "-apple-system",
        "system-ui",
        "FOO bar, serif",
        "'Foo Bar', SERIF",
        "foo bar, 'serif'",
        "Foo  Bar, serif",
        "unknown",
        "",
    ] {
        let mut w = Wire::default();
        w.blob(s.as_bytes());
        w.0.extend(pack::plan(p, &[]));
        emit(
            "stack",
            &w.0,
            plan_stack(p, s).map_or(u32::MAX, u32::from) as u64,
            &[],
        );
    }
    for (s, id, node, style) in [
        ("type", 67, root, true),
        ("family", 67, root, true),
        (" type ", 65, root, true),
        ("type", 65, root, false),
        ("type", 69, child, true),
        ("type", 68, root, true),
        ("color", 67, root, true),
        ("x", 67, root, true),
        ("1", 67, root, true),
    ] {
        binding_case(p, &mut bind, s, id, node, style);
    }
    // A region under a node is one of its children: only the region's own
    // parent counts, never another node's region.
    let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    let first = b.node(0, None, None, 0, &[], &[], None);
    let second = b.node(0, None, None, 1, &[], &[], None);
    b.axis("mode", &["dark", "light"]);
    b.theme_token("type", "", "abc", 5, &["abc", "def"]);
    let mut bind = binding(&mut b, P::Text, "");
    b.region(
        exact_plan::RegionKind::When,
        Some(second),
        None,
        0,
        bind.expr,
        bind.expr,
        1,
    );
    let p = b.plan();
    for node in [first, second] {
        binding_case(p, &mut bind, "type", 67, node, true);
    }
}

fn binding_case(
    p: &exact_plan::Plan,
    bind: &mut exact_plan::BindingsRow,
    s: &str,
    id: u16,
    node: exact_plan::NodesId,
    style: bool,
) {
    {
        bind.id = id;
        bind.kind = if style {
            BindingKind::Style
        } else {
            BindingKind::Prop
        };
        let text = V::str(s);
        let value = V::some(text.clone());
        let fonts = std::cell::RefCell::new(RuntimeFonts::default());
        let (inner, stack) = family_binding(p, Some(&fonts), bind, &value);
        let mut w = Wire::default();
        w.words(&[id.into(), node.0, style.into()]);
        w.value(&value);
        w.0.extend(pack::plan(p, &[]));
        let flags = names_font_token(p, s) as u64
            + 2 * inherited_varying(p, bind, &text, node).is_err() as u64
            + 4 * (inner == &text) as u64;
        emit(
            "binding",
            &w.0,
            flags,
            &stack.map_or(u32::MAX, u32::from).to_le_bytes(),
        );
    }
}

pub fn limits() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    for live in [false, true] {
        for n in [0, 1, 2, u32::MAX as usize + 1, usize::MAX] {
            let mut f = RuntimeFonts::default();
            if live {
                assert_eq!(f.intern("abc", 0), Some(0));
                assert_eq!(f.intern("abc", usize::MAX), Some(0));
                assert_eq!(f.intern("xyz", usize::MAX), None);
            }
            let panic = catch_unwind(AssertUnwindSafe(|| f.truncate(n))).is_err();
            let mut data = n.to_le_bytes().to_vec();
            data.push(live.into());
            assert_eq!(f.names().len(), f.interned().len());
            emit("truncate", &data, panic.into(), &[u8::try_from(f.names().len()).unwrap()]);
        }
    }
}
