use super::*;
use contract_syntax::{File, StyleDecl};
use exact_kernel_style::PropId;
use std::collections::BTreeMap;
enum Ty {
    String,
}
#[derive(Default)]
struct Scope;
#[derive(Default)]
struct Lowerer<'a> {
    atoms: BTreeMap<String, Declared>,
    atom_scopes: BTreeMap<u32, Vec<(String, String)>>,
    calls: Vec<String>,
    marker: std::marker::PhantomData<&'a ()>,
}
impl Lowerer<'_> {
    fn check_style(
        &self,
        _: &Attr,
        _: &[StyleId],
        _: &Ty,
        _: &[()],
        _: &Scope,
    ) -> Result<(), LowerError> {
        Ok(())
    }
    fn typed_code(&mut self, value: &Expr, _: &Scope, _: u16) -> Result<(Code, ()), LowerError> {
        let Expr::Str(text, _) = value else { panic!() };
        self.calls.push(text.clone());
        Ok((
            Code {
                offset: self.calls.len() as u32,
                len: 8,
            },
            (),
        ))
    }
}
mod values {
    use super::*;
    pub enum PropSyntax {
        Atoms,
        Other,
    }
    pub fn prop_syntax(_: &str, _: PropId) -> PropSyntax {
        PropSyntax::Atoms
    }
}
mod style {
    pub(super) use super::AtomStyle;
}
include!("atom_style_body.rs");
include!("atom_registry_body.rs");
type Decl<'a> = (&'a str, u8, &'a str, &'a str, &'a [(&'a str, &'a str)]);
fn sample(names: &str, decls: &[Decl]) {
    let span = Span::point(2, 7);
    let attr = |key: &str, text: &str| Attr {
        name: key.into(),
        span,
        value: Expr::Str(text.into(), span),
        written: true,
    };
    let mut lower = Lowerer::default();
    let mut input = vec![decls.len() as u8];
    let mut data = vec![];
    for &(name, kind, value, role, rows) in decls {
        input.extend([
            name.len() as u8,
            kind,
            value.len() as u8,
            role.len() as u8,
            rows.len() as u8,
        ]);
        for s in [name, value, role] {
            input.extend(s.as_bytes());
        }
        let mut attrs = vec![attr(if kind == 1 { "link" } else { "prefix" }, value)];
        if !role.is_empty() {
            attrs.push(attr("role", role));
        }
        for &(key, text) in rows {
            input.extend([key.len() as u8, text.len() as u8]);
            input.extend(key.as_bytes());
            input.extend(text.as_bytes());
            attrs.push(attr(key, text));
        }
        let mut file = File::default();
        file.atoms.push(StyleDecl {
            name: name.into(),
            attrs,
            span,
            params: vec![],
            base: None,
            reduced_motion: vec![],
        });
        match lower.declare_atoms(&file) {
            Ok(()) => data.push(3),
            Err(e) => {
                assert_eq!(e.id, "lower-atom-duplicate");
                data.push(4);
            }
        }
    }
    let mut bindings = vec![];
    lower
        .bind_atoms(&attr("atoms", names), &Scope, 0, &mut bindings)
        .unwrap();
    assert_eq!(lower.calls.len(), 2);
    for text in lower.calls {
        data.extend((text.len() as u32).to_le_bytes());
        data.extend(text.as_bytes());
    }
    emit("atom_registry", names, &input, 1, &data);
}
pub fn run() {
    let a: Decl = ("mention", 2, "@", "button", &[]);
    let b: Decl = (
        "citation",
        1,
        "t3:",
        "link",
        &[
            ("padding-inline", "2px"),
            ("border", "1px solid red"),
            ("gap", "0.2em"),
            ("-exact-icon-size", "1em"),
        ],
    );
    let c: Decl = (
        "界",
        2,
        "💠",
        "",
        &[(":checked border-radius", "2px"), (":hover color", "red")],
    );
    let d: Decl = (
        "mention",
        1,
        "relative",
        "link",
        &[
            (":hover color", "blue"),
            ("color", "red"),
            ("outline", "solid"),
            ("border-style", "solid"),
        ],
    );
    let e: Decl = (
        "citation",
        2,
        "#",
        "",
        &[
            ("outline-offset", "-2px"),
            ("border", "solid 0"),
            (":hover outline", "none"),
        ],
    );
    sample("", &[]);
    for decls in [
        &[a, b, c][..],
        &[c, b, a],
        &[a, b, c, d],
        &[a, b, c, d, e],
        &[e, d, c, b, a],
        &[e, c, b, d, a, b, d],
    ] {
        for names in [
            "",
            "mention",
            "citation",
            "界",
            "citation mention",
            "mention 界",
            "界 citation mention",
            "mention\u{3000}citation 界",
        ] {
            sample(names, decls);
        }
    }
}
