#[cfg(adapted)]
use crate::ses_bindings as k;
use contract_syntax::{Attr, Expr, File, Node, Span, UnOp};
use exact_plan::{Opcode, Operand};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
include!("fixture.rs");
include!("compiled.rs");
include!("resolution.rs");
use contract::resolved_use::UseViews;
use exact_plan::NodesId;
include!("views.rs");
include!("theme.rs");
include!("style.rs");
use exact_plan::ComponentUsesId;
include!("choice_types.rs");
include!("expression.rs");
include!("candidate_input.rs");
include!("target_cases.rs");
include!("arg_cases.rs");
include!("value_cases.rs");
include!("css_cases.rs");
include!("restore_cases.rs");
include!("apply_cases.rs");
include!("recorded_cases.rs");
include!("locate_cases.rs");
include!("check_cases.rs");
#[cfg(not(adapted))]
include!("derives.rs");
include!("literal_input.rs");
include!("literal.rs");
include!("domains.rs");
#[cfg(not(adapted))]
include!("stock_calls.rs");
#[cfg(adapted)]
include!("call_projection.rs");

fn simple(code: &[u8]) {
    let answer = single_value(code).map(|ins| {
        [
            ins.pc as u64,
            ins.op as u64,
            ins.args[0],
            ins.args[1],
            ins.args[2],
            ins.number.to_bits(),
        ]
    });
    println!("{}", serde_json::json!(["single", code, answer]));
}

fn instructions() {
    // All opcodes, including integer and float operands and invalid enum values.
    for op in Opcode::ALL {
        let mut code = vec![op as u8];
        for (i, operand) in op.operands().iter().enumerate() {
            let width = match operand {
                Operand::U8 | Operand::Enum(_) => 1,
                Operand::U16 => 2,
                Operand::U32 | Operand::Str | Operand::Idx(_) => 4,
                Operand::F64 => 8,
            };
            code.extend_from_slice(&(0x80206010900af13bu64 + i as u64).to_le_bytes()[..width]);
        }
        code.push(Opcode::Return as u8);
        simple(&code);
    }
    let ret = Opcode::Return as u8;
    for code in [
        vec![],
        vec![ret],
        vec![255, ret],
        vec![2, 1, ret],
        vec![2, 0, 0, 0, 0],
        vec![ret, 255],
        vec![ret, 2, 0, 0, 0, 0],
        vec![ret, ret, ret],
        vec![ret, ret, 255],
        vec![ret, 0, 0],
    ] {
        simple(&code);
    }
    for num in [
        0u64,
        1,
        1 << 63,
        u64::MAX,
        0x7ff0000000000000,
        0x7ff8000000000032,
    ] {
        let mut code = vec![Opcode::Number as u8];
        code.extend_from_slice(&num.to_le_bytes());
        code.push(ret);
        simple(&code);
    }
}

fn numbers() {
    let pos = Span::point(1, 1);
    let num = Expr::Number(4.0, pos);
    let s = Expr::Str("4".into(), pos);
    let neg = |value| Expr::Unary(UnOp::Neg, Box::new(value), pos);
    for (tag, child, expr) in [
        (0, 0, s.clone()),
        (1, 0, num.clone()),
        (2, 1, neg(num.clone())),
        (2, 0, neg(s)),
        (2, 2, neg(neg(num.clone()))),
        (3, 1, Expr::Unary(UnOp::Not, Box::new(num), pos)),
    ] {
        println!(
            "{}",
            serde_json::json!(["numeric", tag, child, numeric_argument(&expr)])
        );
    }
}

pub fn cases() {
    walk_cases();
    rank_cases();
    file_cases();
    mapped_records();
    domain_cases();
    style_cases();
    literal_cases();
    component_target_cases();
    argument_cases();
    value_cases();
    css_cases();
    restore_cases();
    apply_cases();
    location_cases();
    opening_cases();
    check_cases();
    timing_cases();
    instructions();
    numbers();
    for count in [1, 3, 50, 400] {
        let source = fixture(count);
        let mut files = SourceFiles::new();
        let paths = if count == 3 {
            vec!["a", "b", "z"]
        } else {
            vec!["app.contract"]
        };
        for path in &paths {
            files.insert(
                path.into(),
                (&source, contract_syntax::parse(&source).unwrap()),
            );
        }
        let mut visits = 0;
        let calls = Calls::new(&files, || visits += 1);
        let mut rows = Vec::new();
        let mut queries = Vec::new();
        let mut input = Vec::new();
        let mut origins = Vec::new();
        for (f, (path, (_, file))) in files.iter().enumerate() {
            for node in nodes(file) {
                let pos = node.span();
                let (tag, size) = match node {
                    Node::Use { args, .. } => (1, args.len() as u32),
                    _ => (0, 0),
                };
                input.extend([tag, f as u32 + 1, pos.line, pos.col, size]);
                if let Node::Use { span, args, .. } = node {
                    origins.extend([(input.len() / 5) as u32, args.len() as u32]);
                    let n = rows.len() / 3 + 1;
                    rows.extend([f as u32, span.line, span.col]);
                    let (found, got) = calls.get(path, *span).unwrap();
                    assert_eq!(*span, found);
                    assert!(same_start(*span, found));
                    assert!(!same_start(*span, Span::point(found.line, found.col + 1)));
                    assert!(!same_start(*span, Span::point(found.line + 1, found.col)));
                    assert!(std::ptr::eq(args.as_slice(), got));
                    queries.extend([f as u32, span.line, span.col, n as u32]);
                }
            }
            for at in [Span::point(1, 1), Span::point(4, 8), Span::point(500, 7)] {
                assert!(calls.get(path, at).is_none());
                queries.extend([f as u32, at.line, at.col, 0]);
            }
        }
        assert_eq!(visits, rows.len() / 3);
        println!(
            "{}",
            serde_json::json!(["calls", visits, rows, queries, input, origins])
        );
    }
}
