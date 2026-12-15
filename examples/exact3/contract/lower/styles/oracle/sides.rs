use super::*;
use contract_syntax::TemplatePart;
use exact_kernel_style::style::sides as box_sides;
include!("side_split.rs");
include!("literal_functions.rs");
include!("text_box.rs");
include!("timeline.rs");
include!("vertical.rs");
mod vertical_cases { include!("vertical_cases.rs"); }
mod timeline_cases { include!("timeline_cases.rs"); }
include!("check_text_box.rs");
mod trim_cases { include!("trim_cases.rs"); }
include!("columns.rs");
mod column_cases { include!("column_cases.rs"); }
include!("decoration.rs");
mod decoration_cases { include!("decoration_cases.rs"); }
include!("font.rs");
mod font_cases { include!("font_cases.rs"); }
mod box_cases { include!("box_cases.rs"); }
mod choice_input { include!("choice_input.rs"); }
mod state_choice_cases { include!("state_choice_cases.rs"); }
mod choices { include!("choices.rs"); }
mod computed { include!("computed.rs"); include!("reference_roots.rs"); }
mod computed_cases { include!("computed_cases.rs"); }
mod branches { include!("branches.rs"); }
mod templates { include!("templates.rs"); }

pub fn run() {
    timeline_cases::run();
    vertical_cases::run();
    trim_cases::run();
    column_cases::run();
    font_cases::run();
    decoration_cases::run();
    box_cases::run();
    choices::run();
    state_choice_cases::run();
    computed_cases::run();
    branches::run();
    templates::run();
    let at = Span::point(55, 1);
    let items = [
        "",
        "  ",
        "0",
        "1px",
        "2.5",
        "a b",
        "1. 2px",
        "a b c",
        "a b c d",
        "1 2 3 4 5",
        "1 2 3 4 5 6 7 8 9 10",
        "1px 2px 3px",
        "10px/3px",
        "10px / 20px",
        "1/2 3 4 5 6",
        "calc(10px / 2) 0",
        "1px\u{85}2px\u{a0}3px",
        "1px\r\n\u{c}2px",
        "1px\u{b}2px",
        "x ) y (a b",
        "a(b (c d)) e",
        " 1px\t 2rem 3em 4% ",
        "1e2 3.e2px",
        "+.5px -.5",
        "1e400 NaNpx",
        "-0px 0",
        "1PX 1px",
        "1\0 2",
        "𝜋 田",
    ];
    for name in [
        "padding",
        "margin",
        "border-radius",
        "gap",
        "overflow",
        "overscroll-behavior",
        "padding-inline",
        "padding-block",
        "margin-inline",
        "margin-block",
        "border-color",
    ] {
        for &s in &items {
            for force in [false, true] {
                if force && is_symmetric_logical(name) {
                    continue;
                }
                let mut value = Expr::Str(s.into(), at);
                if force {
                    value = Expr::Ternary(
                        Box::new(Expr::Ident("condition".into(), at)),
                        Box::new(value),
                        Box::new(Expr::Str("0 0".into(), at)),
                        at,
                    );
                }
                let mut bytes = vec![];
                let code = match sides(name, &value) {
                    Ok(None) => 0,
                    Err(e) => {
                        assert_eq!(e.span, at);
                        bytes = format!("{}\0{}", e.id, e.message).into_bytes();
                        (1u64 << 32) | bytes.len() as u64
                    }
                    Ok(Some(rows)) => {
                        let count = rows.len() as u64;
                        for row in rows {
                            let item = if force {
                                let Expr::Ternary(_, yes, _, _) = row else {
                                    panic!()
                                };
                                *yes
                            } else {
                                row
                            };
                            match item {
                                Expr::Str(t, span) => {
                                    assert_eq!(span, at);
                                    bytes.push(1);
                                    bytes.extend((t.len() as u32).to_le_bytes());
                                    bytes.extend(t.as_bytes());
                                }
                                Expr::Number(n, span) => {
                                    assert_eq!(span, at);
                                    bytes.push(2);
                                    bytes.extend(n.to_le_bytes());
                                }
                                _ => panic!(),
                            }
                        }
                        count
                    }
                };
                emit(
                    if force { "side_arm" } else { "sides" },
                    name,
                    s.as_bytes(),
                    code,
                    &bytes,
                );
            }
        }
    }
}
