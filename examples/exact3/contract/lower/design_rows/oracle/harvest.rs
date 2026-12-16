use crate::theme::rows::*;
use contract_syntax::Span;
use serde_json::{Value, json};

#[test]
fn harvest_design_rows() {
    let mut cases: Vec<Value> = vec![];
    let mut seed = 71u32;
    for line in [0, 2, 7, 128, u32::MAX].into_iter().chain((0..8).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    })) {
        let p = Place::plain(Span::at(line, 3, 9, 0));
        cases.push(json!([
            "rows_plain",
            [line],
            [
                p.row.line,
                p.at.line,
                p.literal.line,
                p.element,
                p.order,
                p.index
            ]
        ]));
    }
    for name in [
        "font",
        "font-style",
        "font-weight",
        "font-family",
        "font-size",
        "Font",
        "",
        "padding",
        "font-family ",
        "font-variation-settings",
    ] {
        cases.push(json!(["rows_font_row", [name], font_row(name)]));
    }
    crate::theme::inherit::harvester::harvest(&mut cases);
    crate::dr_controls::controls(&mut cases);
    crate::theme::rows::harvester::harvest(&mut cases);
    crate::theme::rows::harvester::timestamps(&mut cases);
    crate::theme::rows::harvester::ordering(&mut cases);
    crate::theme::rows::harvester::materialize(&mut cases);
    crate::theme::rows::harvester::packets(&mut cases);
    crate::dr_controls::floats(&mut cases);
    crate::dr_controls::audit(&mut cases);
    crate::dr_controls::boundaries(&mut cases);
    std::fs::write(
        std::env::var("DESIGN_VECTORS").unwrap(),
        cases.iter().map(|v| format!("{v}\n")).collect::<String>(),
    )
    .unwrap();
}
