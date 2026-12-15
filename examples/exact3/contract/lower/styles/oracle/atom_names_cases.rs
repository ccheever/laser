use super::*;
use exact_kernel_style::PropId;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
type Scope = ();

mod values {
    use super::*;
    pub enum PropSyntax {
        Atoms,
        Other,
    }
    pub fn prop_syntax(name: &str, _: PropId) -> PropSyntax {
        if name == "atoms" {
            PropSyntax::Atoms
        } else {
            PropSyntax::Other
        }
    }
}
#[derive(Default)]
struct Lowerer<'a> {
    atoms: BTreeMap<String, Declared>,
    atom_scopes: BTreeMap<u32, Vec<(String, String)>>,
    calls: Vec<String>,
    fail_at: usize,
    marker: std::marker::PhantomData<&'a ()>,
}
impl Lowerer<'_> {
    fn typed_code(&mut self, value: &Expr, _: &Scope, _: u16) -> Result<(Code, ()), LowerError> {
        let Expr::Str(text, _) = value else { panic!() };
        self.calls.push(text.clone());
        if self.calls.len() == self.fail_at {
            return err("fixture-type-failure", "refusal", value.span());
        }
        Ok((
            Code {
                offset: self.calls.len() as u32,
                len: 8,
            },
            (),
        ))
    }
}
include!("atom_names_body.rs");
include!("atom_inputs.rs");
include!("atom_scopes.rs");

fn sample(names: &str, mode: u8, syntax: bool, literal: bool) {
    let mut span = Span::point(14, 7);
    span.source_id = 0x80000007;
    let mut lower = Lowerer::default();
    if mode != 4 {
        for (key, form, value) in [
            ("mention", "prefix", "@💭"),
            ("mark", "prefix", "💬"),
            ("分", "prefix", "分💭"),
            ("x", "link", "relative"),
            ("a", "link", "x:"),
            ("a-", "link", "x:"),
            ("z", "prefix", "x:"),
            ("a0", "prefix", "_"),
            ("q", "prefix", "@💬"),
        ] {
            let row = json!({"name":key,(form):value,"target":key})
                .as_object()
                .unwrap()
                .clone();
            lower.atoms.insert(
                key.to_string(),
                Declared {
                    row,
                    paint: vec![("", vec![])],
                },
            );
        }
    }
    if mode == 1 || mode == 2 {
        let aliases = [
            ("x", "mention"),
            ("a", "mark"),
            ("a", "x"),
            ("a-", "分"),
            ("a0", "a"),
            ("b", "a-"),
            ("lost", "nowhere"),
            ("q", "q"),
            ("分", "x"),
        ];
        lower.atom_scopes.insert(
            span.source_id + u32::from(mode == 2),
            aliases
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
        );
    } else if mode == 3 {
        lower.atom_scopes.insert(span.source_id, vec![]);
    }
    if !lower.atom_scopes.is_empty() {
        for id in [0, u32::MAX] {
            lower.atom_scopes.insert(id, vec![("x".into(), "q".into())]);
        }
    }
    let (keys, aliases, scope) = atom_inputs(&lower.atoms, &lower.atom_scopes, span.source_id);
    let mut input = vec![scope as u8, syntax.into(), literal.into()];
    input.extend((keys.len() as u32).to_le_bytes());
    let mut scoped = input.clone();
    scoped[0] = 0;
    scoped.extend(&keys);
    scoped.extend(span.source_id.to_le_bytes());
    scoped.extend(atom_scopes(&lower.atom_scopes));
    input.extend(keys);
    input.extend(aliases);
    let attr = Attr {
        name: if syntax {
            "atoms".into()
        } else {
            "media".into()
        },
        value: if literal {
            Expr::Str(names.into(), span)
        } else {
            Expr::Ident(names.into(), span)
        },
        span,
        written: true,
    };
    let mut data = vec![];
    let mut bindings = vec![];
    let status = match lower.bind_atoms(&attr, &(), 0, &mut bindings) {
        Ok(()) => {
            assert_eq!(lower.calls.len(), 2);
            let rows: Vec<Value> = serde_json::from_str(&lower.calls[0]).unwrap();
            let parts: Vec<_> = names.split_whitespace().collect();
            assert_eq!(parts.len(), rows.len());
            for (name, row) in parts.iter().zip(rows) {
                assert_eq!(name, &row["name"].as_str().unwrap());
                let index = lower
                    .atoms
                    .keys()
                    .position(|k| k == row["target"].as_str().unwrap())
                    .unwrap();
                let at = name.as_ptr() as usize - names.as_ptr() as usize;
                for x in [at, name.len(), index] {
                    data.extend((x as u32).to_le_bytes());
                }
            }
            1
        }
        Err(e) => {
            assert_eq!(e.span, span);
            assert!(bindings.is_empty() && lower.calls.is_empty());
            data.extend(format!("{}\0{}", e.id, e.message).as_bytes());
            2
        }
    };
    emit("atom_names", names, &input, status, &data);
    emit("atom_scope", names, &scoped, status, &data);
}

pub fn run() {
    let span = Span::point(14, 7);
    for failure in 0..=2 {
        for written in [false, true] {
            let mut lower = Lowerer {
                fail_at: failure,
                ..Default::default()
            };
            let mut rows = vec![];
            let attr = Attr {
                name: "atoms".into(),
                value: Expr::Str("".into(), span),
                span,
                written,
            };
            let result = lower.bind_atoms(&attr, &(), 0, &mut rows);
            assert_eq!(lower.calls[0], "[]");
            if lower.calls.len() == 2 {
                assert_eq!(lower.calls[1], "{}");
            }
            let status = match result {
                Ok(()) => 3,
                Err(e) => {
                    assert_eq!(e.span, span);
                    assert_eq!(e.id, "fixture-type-failure");
                    4
                }
            };
            let mut data = vec![lower.calls.len() as u8, rows.len() as u8];
            for row in rows {
                assert!(matches!(row.kind, BindingKind::Prop));
                data.extend(row.id.to_le_bytes());
                data.extend(row.expr.offset.to_le_bytes());
                data.extend(row.expr.len.to_le_bytes());
                data.push(row.written.into());
            }
            emit(
                "atom_publish",
                "",
                &[failure as u8, written.into()],
                status,
                &data,
            );
        }
    }
    for mode in 0..=4 {
        for names in [
            "",
            " \u{2003}\t",
            "x",
            "a",
            "a a-",
            "a- a",
            "a- x",
            "x a",
            "q",
            "x x",
            "x 分",
            "a0 b",
            "z a",
            "a z x",
            "mention 分",
            "mention mark",
            "mark mention q",
            "mention mark q",
            "分 mark",
            "分 分",
            "a0 a",
            "\u{85}x\n\u{3000}a\u{a0}",
            "lost",
            "unknown",
            "z ignored",
            "(a x)",
            "分\0",
            "x lost",
            "x a a-",
            "x a- a",
        ] {
            sample(names, mode, true, true);
        }
        sample("x", mode, true, false);
        sample("x", mode, false, true);
    }
}
