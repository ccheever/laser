//! Identical observation code compiled beside the reference and the adapter.
#![allow(missing_docs)]
use super::*;
use crate::ast::vnext::RefinementTarget;
use std::fmt::Write;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub static SKIP: AtomicBool = AtomicBool::new(false);
pub static CALLED: AtomicBool = AtomicBool::new(false);
pub fn counted<T>(x: T) -> T {
    CALLED.store(true, Relaxed);
    x
}

pub fn run(mode: &str, src: &str, i: u32, seed: u32) -> Option<String> {
    let mut p = Parser::new(Lexer::tokenize_at(src, Span::at(1 + i % 17, 1, 1, i)).ok()?);
    if seed & 1 == 0 {
        p.cst = Some(blocks::CstSink::default())
    }
    p.in_block = seed & 2 != 0;
    p.stop_before_strict_eq = seed & 4 != 0;
    let flag = seed & 8 != 0;
    let at = p.peek().span;
    let mut attrs = vec![];
    let mut nodes = vec![];
    let mut pos = vec![];
    let mut out = String::new();
    macro_rules! put {
        ($value:expr) => {
            write!(out, "{:?}|", $value).unwrap()
        };
    }
    let n = match i % 1024 {
        0 => -0.0,
        1 => f64::MAX,
        2 => f64::from_bits(1),
        3 => -1.0e15,
        _ => f64::from(seed as i32) / 17.0,
    };
    let tag = [
        "button", "a", "img", "link", "div", "h1", "text", "other", "scroll", "input",
    ][(seed >> 8) as usize % 10];
    match mode {
        "expr" => put!(p.expr()),
        "parse_match_pattern" => put!(p.parse_match_pattern(at)),
        "id_type" => {
            p.next();
            put!(p.id_type(at))
        }
        "parse_duration_expr" => put!(p.parse_duration_expr()),
        "arrow_params" => put!(p.arrow_params()),
        "arrow" => put!(p.arrow()),
        "arrow_ahead" => put!(p.arrow_ahead()),
        "is_enum_match_ahead" => put!(p.is_enum_match_ahead()),
        "is_slate_enum_eq_ahead" => put!(p.is_slate_enum_eq_ahead()),
        "at_slashdash" => put!(p.at_slashdash()),
        "eat_block_colon" => put!(p.eat_block_colon()),
        "built" => put!(p.built((seed % 104) as usize, at)),
        "record_expression" => {
            p.next();
            let mut value = Expr::Number(n, at);
            if flag {
                p.expression_ranges.push((at, at));
                value.mark_expression(std::num::NonZeroU32::new(1).unwrap());
            }
            if flag && p.tokens.len() > 2 {
                p.next();
            }
            p.record_expression(0, &mut value);
            put!(value)
        }
        "apply_physical_unit" => {
            p.next();
            put!(p.apply_physical_unit(Expr::Number(n, at)))
        }
        "canonical_html_tag" => put!(vnext::canonical_html_tag(if flag {
            src.into()
        } else {
            tag.into()
        })),
        "format_unit_number" => put!(vnext::format_unit_number(n)),
        "wrap_for_empty" => put!(p.wrap_for_empty(
            Expr::Number(n, at),
            Node::Empty(at),
            if flag { vec![Node::Empty(at)] } else { vec![] },
            at
        )),
        "slate_type_decl" => put!(p.slate_type_decl()),
        "slate_enum_eq_decl" => put!(p.slate_enum_eq_decl()),
        "eat_tag_hash_id" => {
            p.next();
            put!(p.eat_tag_hash_id(at, &mut attrs))
        }
        "parse_slate_style_when" => put!(p.parse_slate_style_when("owner", flag, &mut attrs)),
        "eat_block_colon_newline" => put!(p.eat_block_colon_newline()),
        "apply_optional_suffix" => {
            p.next();
            put!(p.apply_optional_suffix(TypeExpr::Named("x".into(), at), at))
        }
        "parse_optional_refinement" => put!(p.parse_optional_refinement(RefinementTarget::Prop {
            component: "C".into(),
            prop: "x".into()
        })),
        "parse_enum_vocab" => put!(p.parse_enum_vocab("X".into(), at)),
        "parse_action_type" => put!(p.parse_action_type(at)),
        "parse_component_inline_params" => put!(p.parse_component_inline_params("C")),
        "parse_directional_member" => {
            let mut c = Component {
                name: "C".into(),
                ..Default::default()
            };
            put!(p.parse_directional_member(&mut c, src.split_whitespace().next().unwrap()));
            put!(c.props)
        }
        "parse_paren_element_args" => put!(p.parse_paren_element_args(tag, &mut pos, &mut attrs)),
        "parse_component_call_args" => put!(p.parse_component_call_args()),
        "skip_slashdash_node" => put!(p.skip_slashdash_node(flag)),
        "node_hole" => put!(p.node_hole(&mut nodes)),
        "node_empty" => put!(p.node_empty(at, &mut nodes)),
        "view_rest_let" => {
            p.view_depth = (seed % 258) as usize;
            put!(p.view_rest_let(&mut nodes))
        }
        "parse_view_let_header" => put!(p.parse_view_let_header(flag)),
        "node_section" => put!(p.node_section(flag, &mut nodes)),
        "node_with_style" => put!(p.node_with_style(flag, &mut nodes)),
        "finalize_element" => {
            p.view_depth = (seed % 258) as usize;
            p.next();
            let mut body = if seed & 16 != 0 {
                vec![Node::Empty(at)]
            } else {
                vec![]
            };
            let args = vec![Expr::Str(src.into(), at); (seed % 3) as usize];
            put!(p.finalize_element(tag.into(), flag, at, args, vec![], &mut body, &mut nodes));
            put!(body)
        }
        _ => panic!("{mode}"),
    }
    put!((p.pos, p.depth, p.last, p.opt_seq, p.view_depth));
    if let Some(s) = p.cst {
        for e in s.events {
            put!((e.start_raw, e.end_raw, e.kind, e.seq))
        }
    }
    if !nodes.is_empty() || !pos.is_empty() || !attrs.is_empty() {
        put!((nodes, pos, attrs))
    }
    if !p.expression_ranges.is_empty() {
        put!(p.expression_ranges)
    }
    if p.names != NameSpans::default() {
        put!(p.names)
    }
    if !p.free.is_empty() || !p.methods.is_empty() || !p.retired.is_empty() || !p.edits.is_empty() {
        put!((p.methods, p.free, p.retired, p.edits))
    }
    Some(out)
}
