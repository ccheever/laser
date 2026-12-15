use super::{link, projection::size};
use exact_plan::{asm::Asm, *};
mod columns {
    extern crate alloc;
    include!("../vendor/engine/core-plan/bytecode/oracle/adapter/tables.rs");
}
fn case(p: &Plan) {
    let q = columns::Tables::new(p);
    let mut mask = 0u32;
    for (bit, active) in [
        link::plan_uses_element_scroll(p),
        link::plan_uses_field_commands(p),
        link::plan_uses_window_commands(p),
        link::plan_uses_host_commands(p),
        link::plan_uses_set_scheme(p),
        link::plan_uses_open_window(p),
        false,
        false,
        link::plan_uses_dialogs(p),
        link::plan_uses_hrefs(p),
    ]
    .into_iter()
    .enumerate()
    {
        if active {
            mask |= 1 << bit;
        }
    }
    mask |= match probes::clip(p) {
        "None" => 0,
        "Some(exact_core_plan::admit_clipboard::<false>)" => 1024,
        "Some(exact_core_plan::admit_clipboard::<true>)" => 2048,
        _ => unreachable!(),
    };
    mask |= match link::clipboard_writer(p, &serde_json::json!({"grants":["clipboard.write"]})) {
        Ok(false) => 0,
        Ok(true) => 4096,
        Err(s) if s == "copyText takes one text argument" => 12288,
        _ => unreachable!(),
    };
    println!(
        "{}",
        serde_json::json!(["queries", q.p, q.text, &p.code[..], mask])
    );
}
fn append(p: &mut Plan, bytes: &[u8]) -> Code {
    let offset = size(p.code.len());
    p.code.to_mut().extend_from_slice(bytes);
    Code {
        offset,
        len: size(bytes.len()),
    }
}
pub fn cases() {
    let mut p=contract::compile("component App:\n  action copy:\n    copyText(\"hi\")\n  view:\n    button \"Copy\" press=copy\n").unwrap();
    case(&p);
    let other = contract::compile_path(std::path::Path::new(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/fixtures/standard_modules/clipboard.contract"
    )))
    .unwrap();
    assert!(!other.modules.is_empty());
    case(&other);
    let mixed=contract::compile("component App:\n  action copy:\n    copyText(\"hi\")\n    focus()\n  view:\n    button \"Copy\" press=copy\n").unwrap();
    case(&mixed);
    for name in [
        "copyText",
        "close",
        "showModal",
        "blur",
        "openWindow",
        "focus",
        "scrollBy",
        "setScheme",
        "no",
    ] {
        let sid = StrId(size(p.strings.len()));
        p.strings.push(name);
        for argc in [0, 1, 3] {
            let mut a = Asm::new();
            a.command(sid, argc);
            p.actions[0].body = append(&mut p, &a.finish());
            case(&p);
        }
    }
    for (id, word) in [
        (14, ""),
        (14, "/"),
        (14, "//"),
        (14, "/local"),
        (14, "//host"),
        (14, "a"),
        (14, "a/"),
        (14, "https://e"),
        (14, "λ"),
        (13, "a"),
        (15, "a"),
        (21, "alertdialog"),
        (33, "dialog"),
        (69, ""),
        (238, ""),
        (45, ""),
        (46, ""),
    ] {
        let sid = StrId(size(p.strings.len()));
        p.strings.push(word);
        let mut a = Asm::new();
        a.str(sid);
        let expr = append(&mut p, &a.finish());
        for kind in [BindingKind::Prop, BindingKind::Style] {
            p.bindings.to_mut()[0] = BindingsRow {
                kind,
                id,
                expr,
                written: true,
            };
            case(&p)
        }
    }
    for raw in [
        &[3, 40][..],
        &[1, 1, 40],
        &[2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 40],
    ] {
        let expr = append(&mut p, raw);
        p.bindings.to_mut()[0] = BindingsRow {
            kind: BindingKind::Prop,
            id: 14,
            expr,
            written: true,
        };
        case(&p);
    }
}
fn surface(p: &Plan) {
    let q = columns::Tables::new(p);
    let mask = link::plan_uses_material(p) as u32 + 2 * link::plan_uses_scroll_edge(p) as u32;
    let angles = p
        .bindings
        .iter()
        .filter_map(|b| exact_core_plan::presentation::planar_rotation(p, &b))
        .map(f32::to_bits)
        .collect::<Vec<_>>();
    println!(
        "{}",
        serde_json::json!([
            "surface",
            q.p,
            q.text,
            &p.code[..],
            mask,
            link::plan_uses_standalone_translate(p),
            angles,
            link::plan_uses_android_transforms(p)
        ])
    );
}
pub fn surfaces() {
    let mut p = contract::compile("component App:\n  view:\n    text \"Hello\"\n").unwrap();
    let initial = p.code.len();
    for (kind, id, words) in [
        (
            BindingKind::Prop,
            54,
            &["glass", "ultra-thin", "other", "dark", "selection", ""] as &[_],
        ),
        (
            BindingKind::Prop,
            217,
            &["filled", "glass", "prominent-glass", "plain", "n/a"],
        ),
        (BindingKind::Prop, 303, &["true"]),
        (BindingKind::Prop, 216, &["1"]),
        (
            BindingKind::Style,
            234,
            &["none", " iNiTial ", "\u{2003}unSET", "", "red"],
        ),
        (
            BindingKind::Style,
            168,
            &[
                "automatic",
                "none",
                "soft",
                "hard",
                "left hard, right soft",
                "left soft, start automatic",
                "top soft, top hard",
            ],
        ),
        (
            BindingKind::Style,
            255,
            &[
                "none",
                "bottom",
                "top bottom",
                "bottom bottom",
                "no",
                "left\tend",
            ],
        ),
        (
            BindingKind::Style,
            62,
            &["1deg", "0deg", "360deg", "-0.5turn", "none", "5"],
        ),
        (BindingKind::Style, 157, &["y 90deg", "z 45deg", "none"]),
    ] {
        for &word in words {
            let sid = StrId(size(p.strings.len()));
            p.strings.push(word);
            let mut a = Asm::new();
            a.str(sid);
            p.code.to_mut().truncate(initial);
            let expr = append(&mut p, &a.finish());
            p.bindings.to_mut()[0] = BindingsRow {
                kind,
                id,
                expr,
                written: true,
            };
            surface(&p);
        }
        for bytes in [
            &[3u8, 40][..],
            &[1, 1, 40],
            &[1, 0, 40],
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, 40],
            &[0, 0, 0, 0, 0, 0, 0, 240, 127, 40],
        ] {
            p.code.to_mut().truncate(initial);
            let expr = append(&mut p, bytes);
            p.bindings.to_mut()[0] = BindingsRow {
                kind,
                id,
                expr,
                written: true,
            };
            surface(&p);
        }
    }
}
