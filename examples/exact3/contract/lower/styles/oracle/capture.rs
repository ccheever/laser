#![allow(dead_code)]
use contract_lower::tags::Tag;
use contract_syntax::{Attr, Expr, Span};
use exact_kernel_style::StyleId;
mod edits;
mod budget_cases;
mod error;
use error::{LowerError, err};
mod attrs;
use attrs::Stream;
mod atoms {
    use super::*;
    include!("atoms.rs");
    include!("words.rs");
    pub fn inspect(s: &str) {
        emit("scheme", s, &[], scheme(s) as u64, &[]);
        split("atom", s, words(s));
    }
}
mod decorations {
    use super::*;
    include!("decorations.rs");
}
mod spelling;
mod declaration_cases;
mod paint_cases;
mod scope_cases;
mod decor_bind_cases;
mod atom_form_cases;
mod atom_faces_cases;
mod atom_names_cases;
mod atom_finish_cases;
mod atom_style_cases;
mod atom_json_cases;
mod atom_paint_cases;
mod atom_registry_cases;
mod decor_json_cases;
use declaration_cases::{fields,lint};
mod tags {
    pub(crate) use crate::spelling::similar_attr;
    pub use contract_lower::tags::renamed;
    pub use contract_lower::tags::{rows,tag,attr,attr_valued,AttrTarget};
    include!("paragraph.rs");
}
include!("shorthands.rs");
include!("axes.rs");
mod anatomy {
    use super::*;
    include!("anatomy.rs");
}
mod class_cases;
use contract_lower::style_names;
mod projection_cases;
mod absolute_cases;
mod select_cases;
use select_cases::{grouped,selection};
mod values {
    use super::*;
    use exact_kernel_style::style::sides as box_sides;
    include!("four_sided.rs");
    pub(super) use crate::projection_cases::flex as flex_component;
}
mod shorthands {
    use super::*;
    include!("pairs.rs");
    pub(super) use crate::projection_cases::{sides,shorthand as component};
}

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn emit(group: &str, name: &str, input: &[u8], code: u64, data: &[u8]) {
    println!(
        "{group}\t{}\t{}\t{code}\t{}",
        hex(name.as_bytes()),
        hex(input),
        hex(data)
    );
}
fn split(group: &str, s: &str, words: Vec<&str>) {
    let mut bytes = vec![];
    for word in words {
        let start = (word.as_ptr() as usize - s.as_ptr() as usize) as u32;
        bytes.extend(start.to_le_bytes());
        bytes.extend((start + word.len() as u32).to_le_bytes());
    }
    emit(group, s, &[], (bytes.len() / 8) as u64, &bytes);
}
fn field(tag: &str, entries: &[(&str, Expr)]) {
    let mut a: Vec<_> = entries
        .iter()
        .map(|(key, value)| Attr {
            name: key.to_string(),
            value: value.clone(),
            span: Span::default(),
            written: true,
        })
        .collect();
    let stream = Stream::attrs(&a);
    for (row, &offset) in a.iter_mut().zip(&stream.offsets) {
        row.span = Span::point(offset, 1);
    }
    for (op, result) in [
        ("atoms", atoms::check_field(tag, &a)),
        ("decorations", decorations::check_field(tag, &a)),
    ] {
        let (code, data) = match result {
            Err(e) => {
                let bytes = format!("{}\0{}", e.id, e.message).into_bytes();
                ((u64::from(e.span.line) << 32) | bytes.len() as u64, bytes)
            }
            Ok(()) => (0, vec![]),
        };
        emit(op, tag, &stream.data, code, &data);
    }
}
mod side_cases { include!("sides.rs"); }
mod states;
mod state_parts_cases;
mod state_route_cases;
mod state_fold_cases;
mod shorthand_bind_cases;
mod style_values_cases;
mod component_cases;
mod border_cases;
mod state_order_cases;
mod state_conditions_cases;
mod state_place_cases;
mod state_choose_cases;
mod disabled_look { use super::*; include!("state_reads.rs"); }
mod state_press_cases;
mod cx {
    pub type LowerCx = std::collections::BTreeMap<String, (exact_forma::Kind, Vec<String>)>;
}
use exact_plan::{BindingKind,BindingsRow,Code};
include!("binding_helpers.rs");
mod binding_cases;
mod stack_cases;
mod named_cases;
mod face_cases;
mod tokens;
use tokens::theme;
fn main() {
    class_cases::run();
    projection_cases::run();
    absolute_cases::run();
    select_cases::run();
    select_cases::pairs();
    select_cases::merges();
    select_cases::covers();
    declaration_cases::run();
    declaration_cases::indices();
    paint_cases::run();
    scope_cases::run();
    decor_bind_cases::run();
    atom_form_cases::run();
    atom_faces_cases::run();
    atom_names_cases::run();
    atom_finish_cases::run();
    atom_style_cases::run();
    atom_style_cases::store_cases();
    atom_json_cases::run();
    atom_paint_cases::run();
    atom_registry_cases::run();
    decor_json_cases::run();
    side_cases::run();
    tokens::run();
    face_cases::run();
    named_cases::run();
    stack_cases::run();
    binding_cases::run();
    states::run();
    state_parts_cases::run();
    state_route_cases::run();
    state_fold_cases::run();
    shorthand_bind_cases::run();
    style_values_cases::run();
    component_cases::run();
    border_cases::run();
    state_order_cases::run();
    state_conditions_cases::run();
    state_place_cases::run();
    state_choose_cases::run();
    state_press_cases::run();
    budget_cases::run();
    let at = Span::default();
    let text = |s: &str| Expr::Str(s.into(), at);
    let dynamic = Expr::Ident("v".into(), at);
    for tag in ["text", "textarea", "input", "p", "view", "Text"] {
        field(tag, &[]);
        field(tag, &[("markup", dynamic.clone())]);
        for name in ["atoms", "atomFaces", "decorations"] {
            let item = (name, dynamic.clone());
            field(tag, std::slice::from_ref(&item));
            for v in [
                text("none"),
                text("markdown"),
                text(" markdown"),
                dynamic.clone(),
                Expr::Bool(true, at),
            ] {
                let markup = ("markup", v);
                field(tag, &[markup.clone(), item.clone()]);
                field(
                    tag,
                    &[
                        item.clone(),
                        markup.clone(),
                        ("markup", text("markdown")),
                        item.clone(),
                    ],
                );
                field(
                    tag,
                    &[
                        ("markup", text("none")),
                        item.clone(),
                        markup,
                        ("atoms", text("")),
                    ],
                );
            }
        }
    }
    let mut values: Vec<String> = [
        "",
        ":",
        "a:",
        "A:",
        "z:",
        "Z:",
        "0:",
        "+:",
        "a",
        "a00+.-:",
        "a9:",
        "a_:",
        "a::",
        "å:",
        "aé:",
        "a\0:",
        "x:a",
        "  a b c ",
        "x\u{b}y\u{c}z",
        "x\u{2003}y\u{a0}z",
        "a ) b ( c",
        "(( x ) y ) z",
        "a(b c",
        "a) b",
        " x\t\r\ny ",
        "a,b",
        "x\0y z",
        "2px solid light-dark(#a, #b)",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    values.extend(include_str!("fixtures.txt").lines().map(str::to_string));
    let alphabet = [
        'a', 'Z', '5', '-', '+', '.', ':', '(', ')', ' ', '\u{85}', 'é', '\t', '_',
    ];
    let mut seed = 1045u32;
    for i in 0..100 {
        let mut s = String::new();
        for _ in 0..i % 19 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(alphabet[(seed >> 16) as usize % alphabet.len()]);
        }
        if i % 3 == 0 {
            s.push(':');
        }
        values.push(s);
    }
    for s in values {
        atoms::inspect(&s);
        split("short", &s, words(&s));
    }
    for key in include_str!("keys.txt").lines() {
        let ids: Vec<_> = rows(key).iter().map(|id| *id as u8).collect();
        emit("rows", key, &[], ids.len() as u64, &ids);
    }
    for key in [
        "",
        "border-",
        "border-width",
        "border-radius",
        "inset",
        "gap",
        "overflow",
        "overscroll-behavior",
        "padding-inline",
        "padding-block",
        "margin-inline",
        "margin-block",
        "padding",
        "margin",
        "é",
        "border-奇",
    ] {
        let bytes = longhands(key).join("\0");
        emit(
            "long",
            key,
            &[],
            is_symmetric_logical(key) as u64,
            bytes.as_bytes(),
        );
    }
    for tag in ["text", "p", "view", "textarea", ""] {
        for key in ["text-box", "text-box-trim", "text-box-edge", ""] {
            for module in [false, true] {
                let message = text_box_trim_refusal(key, tag, module).unwrap_or_default();
                emit(
                    "trim",
                    key,
                    tag.as_bytes(),
                    module as u64,
                    message.as_bytes(),
                );
            }
        }
    }
    for names in [
        vec![],
        vec!["overflow"],
        vec!["overflow-x"],
        vec!["overflow-y"],
        vec!["overflowX"],
        vec!["overscroll-behavior"],
        vec!["outline", "column-count", "width"],
        vec!["flex", "width", "overflow-x"],
        vec!["height", "overflow-y", "overflow"],
    ] {
        let a: Vec<_> = names
            .iter()
            .map(|name| Attr {
                name: name.to_string(),
                value: dynamic.clone(),
                span: at,
                written: true,
            })
            .collect();
        emit(
            "axes",
            "",
            &Stream::attrs(&a).data,
            default_axes(&a) as u64,
            &[],
        );
    }
    eprintln!(
        "Overflow IDs {} {}",
        StyleId::OverflowX as u8,
        StyleId::OverflowY as u8
    );
}
