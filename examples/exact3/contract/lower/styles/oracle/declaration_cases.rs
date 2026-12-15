use super::*;
use contract_syntax::{File, StyleDecl, state::state_of};
use std::collections::BTreeMap;
include!("declaration_project.rs");

thread_local! { static REQUESTS:std::cell::RefCell<Vec<u8>>=const{std::cell::RefCell::new(Vec::new())}; }
fn reply(index: u8, key: &str, result: Option<String>) -> Option<String> {
    REQUESTS.with(|log| {
        let mut bytes = log.borrow_mut();
        bytes.push(index);
        bytes.push(u8::try_from(key.len()).unwrap());
        bytes.extend(key.as_bytes());
        if let Some(value) = &result {
            bytes.extend(u16::try_from(value.len()).unwrap().to_le_bytes());
            bytes.extend(value.as_bytes());
        } else {
            bytes.extend(0u16.to_le_bytes());
        }
    });
    result
}
mod service {
    include!("declaration_hints.rs");
}
pub mod fields {
    pub fn placeholder_hint(name: &str) -> Option<String> {
        super::reply(1, "", super::service::placeholder_hint(name))
    }
}
pub mod lint {
    pub fn css_hint(name: &str) -> Option<String> {
        super::reply(2, "", super::service::css_hint(name))
    }
    pub fn active_migration_hint(name: &str, target: &str) -> String {
        super::reply(
            3,
            target,
            Some(super::service::active_migration_hint(name, target)),
        )
        .unwrap()
    }
}
include!("index_cases.rs");
struct Capture {
    capture_omissions: bool,
}
#[derive(Default)]
struct Lowerer {
    sites: Option<Capture>,
    errors: Vec<LowerError>,
    styles: Store,
    omitted_styles: Store,
}
impl Lowerer {
    fn partition_inherited(&self, attrs: &[Attr], capture: bool) -> (Vec<Attr>, Vec<Attr>) {
        if capture { (attrs[..1].to_vec(),attrs[1..].to_vec()) }
        else { (attrs.to_vec(),vec![]) }
    }
}
include!("declaration_body.rs");

fn sample(name: &str, value: Expr) {
    let at = Span::point(10, 4);
    let (text, nodes, _) = project(&value);
    let mut input = vec![
        u8::try_from(text.len()).unwrap(),
        u8::try_from(nodes.len()).unwrap(),
    ];
    input.extend(text);
    input.extend(nodes.iter().map(|n| u8::try_from(*n).unwrap()));
    let style = StyleDecl {
        name: "S/é".into(),
        base: None,
        params: vec![],
        attrs: vec![Attr {
            name: name.into(),
            value,
            span: at,
            written: true,
        }],
        reduced_motion: vec![],
        span: Span::point(9, 1),
    };
    let mut file = File::default();
    file.styles.push(style);
    let mut cx = Lowerer::default();
    cx.declare_styles(&file);
    assert_eq!(cx.styles.len(), 1);
    input.extend(REQUESTS.with(|log| log.take()));
    let bytes = match cx.errors.as_slice() {
        [] => vec![],
        [e] => {
            assert_eq!(e.span, at);
            format!("{}\0{}", e.id, e.message).into_bytes()
        }
        _ => unreachable!(),
    };
    emit("class_check", name, &input, bytes.len() as u64, &bytes);
}
pub fn run() {
    let at = Span::point(10, 11);
    let text = |word: &str| Expr::Str(word.into(), at);
    let ident = || Expr::Ident("size".into(), at);
    for name in [
        "width",
        "color",
        "flex",
        "font",
        "onPress",
        "buttonStyle",
        "glassGroup",
        "backgroundMaterial",
        "listStyle",
        "testId",
        "alertPart",
        "accessibilityLabel",
        "-exact-press-opacity-to",
        ":active -exact-press-opacity-to",
        ":hover color",
        ":active opacity",
        ":focus width",
        ":active testId",
        ":hover listStyle",
        "opacity",
        "writing-mode",
        "word-break",
        "margin-x",
        "border-collapse",
        "placeholderColor",
        "::placeholder opacity",
        "placeholder-color",
        "-exact-press-color",
        "fontSize",
        "size",
        "fontStyle",
        "widht",
        "colr",
        "unknown-thing",
        "é",
        "",
        "appearance",
        "outline",
        "resize",
        "list-style",
        "list-style-type",
        "background",
        "border",
        "font-weight",
        "list-style-position",
    ] {
        for value in [
            Expr::None(at),
            ident(),
            text("none"),
            text("solid"),
            text("4px"),
            Expr::Ternary(
                Box::new(ident()),
                Box::new(text("none")),
                Box::new(text("1px")),
                at,
            ),
        ] {
            sample(name, value);
        }
    }
    for &(name, _, _) in contract_lower::style_names::STYLE_NAMES {
        sample(name, text("20px"));
        sample(&format!(":hover {name}"), ident());
    }
}
