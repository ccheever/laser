use crate::{Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
use std::fmt::Write;

fn hex(s: &[u8]) -> String {
    let mut text = String::new();
    for x in s {
        write!(text, "{x:02x}").unwrap();
    }
    text
}
pub(crate) fn record(
    op: &str,
    p: &[u32],
    a: &str,
    b: &str,
    c: &str,
    d: &str,
    code: u32,
    output: &[u8],
) {
    let words = p.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    println!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}!",
        op,
        hex(&words),
        hex(a.as_bytes()),
        hex(b.as_bytes()),
        hex(c.as_bytes()),
        hex(d.as_bytes()),
        code,
        hex(output)
    )
}
#[path = "count_input.rs"]
mod count_input;
use contract_syntax::{CollectionDecl, File, ServedFrom};
fn counts(rows: &[CollectionDecl]) {
    let input = rows.iter().take(2).collect::<Vec<_>>();
    let flags = count_input::flags(&input);
    let name = |i: usize| input.get(i).map_or("", |x| x.name.as_str());
    let first = input.first().map_or(String::new(), |x| x.span.to_string());
    let (code, msg) = match crate::collection_count_error(rows.iter()) {
        None => (0, String::new()),
        Some((e, at)) => {
            assert_eq!((at, e.span), (input[0].span, input[1].span));
            (
                match e.id {
                    "type-collection-count" => 1,
                    "lower-collection-source" => 2,
                    _ => panic!("{e:?}"),
                },
                e.message,
            )
        }
    };
    record(
        "count",
        &flags,
        name(0),
        &first,
        name(1),
        "",
        code,
        msg.as_bytes(),
    )
}
fn window(name: &str) {
    let at = Span::at(15, 1, 7, 2);
    let e = crate::collections::window_error(name, at);
    assert_eq!((e.id, e.span), ("type-collection-window", at));
    record("window", &[], name, "", "", "", 1, e.message.as_bytes())
}
fn visit(f: &File) {
    crate::collections::lookup_cases::visit(f);
    crate::collections::window_cases::visit(f);
    crate::collections::register_cases::visit(f);
    crate::collections::write_cases::visit(f);
    crate::collections::place_cases::visit(f);
    crate::collections::binding_cases::visit(f);
    counts(f.collections());
    for row in f.collections() {
        window(&row.name)
    }
}
pub fn check(f: &File, style: fn(&str) -> bool) -> Result<crate::Checked<'_>, TypeError> {
    visit(f);
    crate::check(f, style)
}
pub fn check_all(
    f: &File,
    mapped: bool,
    style: fn(&str) -> bool,
    strings: Option<std::sync::Arc<crate::strings::Strings>>,
) -> Result<crate::Checked<'_>, Vec<TypeError>> {
    visit(f);
    crate::check_all(f, mapped, style, strings)
}
pub fn origin() -> File {
    contract_syntax::parse("type Note = {\n  id: string\n  title: string }\ncollection notes: Note key id origin:\n  order (id)\ncomponent Notes\n  view\n    text \"ok\"\n").unwrap()
}
fn samples() {
    let first = origin().collections()[0].clone();
    let mut seed = 0xD65463A9u32;
    for i in 0..127 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let mut rows = vec![];
        for j in 0..i % 4 {
            let mut r = first.clone();
            r.name = format!("集{i}_{j}_{seed}");
            r.span = Span::at(i, 2, 3, j);
            if seed & (1 << j) != 0 {
                r.served = Some(ServedFrom {
                    source: "feed".into(),
                    span: r.span,
                    arguments: vec![],
                })
            }
            rows.push(r);
        }
        counts(&rows)
    }
    for n in ["", "x", "$a", "名", &"y".repeat(500)] {
        window(n)
    }
}
include!("shape_cases.rs");
pub fn run() {
    crate::collections::lookup_cases::extra();
    crate::collections::window_cases::extra();
    crate::collections::register_cases::extra();
    crate::collections::write_cases::extra();
    crate::collections::binding_cases::additional();
    samples();
    shape_cases();
    suites();
}
