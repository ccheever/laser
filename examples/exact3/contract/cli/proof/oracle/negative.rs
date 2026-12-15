use super::{k, lean, packet};
use contract_syntax::{
    Expr, Node, Stmt,
    ast::vnext::{EnumMatchArm, MatchPattern},
};
use contract_types::Checked;
use std::fs;

pub fn check() {
    let file=contract_syntax::parse("component App\n  state n = 1\n  action inc\n    n = n + 1\n  view\n    button press=inc\n      text \"add\"\n").unwrap();
    let original =
        contract_types::check_all(&file, false, contract_lower::tags::style, None).unwrap();
    let span = file.components[0].states[0].span;
    let lit = Expr::Number(1.0, span);
    for kind in 0..8 {
        let mut mutant = file.clone();
        let c = &mut mutant.components[0];
        let mut types = original.types.clone();
        match kind {
            0 => c.states[0].expr = Expr::Hole(span),
            1 => c.view = vec![Node::Hole(span)],
            2 => {
                c.actions[0].body = vec![Stmt::More {
                    target: "foo".into(),
                    span,
                }]
            }
            3 => {
                c.actions[0].body = vec![Stmt::MatchArms {
                    subject: lit.clone(),
                    outcome: None,
                    arms: vec![],
                    span,
                }]
            }
            4 => {
                if let Node::Element { attrs, .. } = &mut c.view[0] {
                    attrs[0].value = lit.clone()
                }
            }
            5 => {
                c.states[0].expr = Expr::RecordUpdate {
                    base: Box::new(lit.clone()),
                    fields: vec![],
                    span,
                }
            }
            6 => {
                types.shapes.strings = Some(Default::default());
                c.states[0].expr = Expr::Call(
                    "t".into(),
                    vec![Expr::Str("key".into(), span), lit.clone()],
                    span,
                );
            }
            _ => {
                c.states[0].expr = Expr::EnumMatch {
                    subject: Box::new(lit.clone()),
                    outcome: None,
                    span,
                    arms: vec![
                        EnumMatchArm {
                            pattern: MatchPattern::StrLits(vec![]),
                            body: lit.clone(),
                            span,
                        },
                        EnumMatchArm {
                            pattern: MatchPattern::Wildcard,
                            body: lit.clone(),
                            span,
                        },
                    ],
                }
            }
        }
        let checked = Checked {
            file: &mutant,
            types,
            expanded: original.expanded.clone(),
        };
        let expected = lean::emit_checked(&checked, "app").unwrap_err();
        let (mut typed, _) = contract_syntax::expand_typed(&mutant);
        typed.root.view = contract_lower::expand_row_deletes(&typed.root.view, &mutant.styles);
        let packet = packet::Packet::new(&checked);
        let args = packet.document(Some(&typed.root), false);
        let p = super::snapshot(&args);
        let mut dst = vec![0; 8192];
        let mut fault = [0];
        let code = k::cli_emit_checked(&p, b"app", &mut dst, &mut fault).unwrap();
        let n = k::cli_proof_diagnostic(code, b"", &mut dst).unwrap();
        assert!(n > 0, "{kind}: {code} {expected:?}");
        assert_eq!(expected.pass, "lean");
        assert_eq!(expected.id, "lean-unexpanded");
        assert_eq!(&dst[..n as usize], expected.message.as_bytes());
        let mut info = [0; 6];
        let count =
            k::cli_proof_render(35, &args.words, &args.text, b"app", &mut dst, &mut info).unwrap();
        assert_eq!((count, info[0] as i64, info[5]), (n, -code, fault[0]));
        assert_eq!(&dst[..count as usize], expected.message.as_bytes());
        assert_eq!(
            contract_syntax::Span::at(info[1], info[2], info[3], info[4]),
            expected.span
        );
        println!("{kind}\t{code}\t{}\t{}", fault[0], expected.message);
        if std::env::var_os("SAVE").is_some() {
            super::save_args(&format!("refusal{kind}.4"), &args);
            fs::write(format!("cases/refusal{kind}.4.in"), p).unwrap();
            let mut v = code.to_le_bytes().to_vec();
            v.extend(fault[0].to_le_bytes());
            v.extend(expected.message.as_bytes());
            fs::write(format!("cases/refusal{kind}.4.out"), v).unwrap();
        }
    }
}
