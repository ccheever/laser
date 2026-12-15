use crate::{err, infer, Scope, Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
use ct_ffi::strings::ffi as k;
#[path = "string_wire.rs"]
mod wire;
use wire::n;

impl Strings {
    /// Borrow the table selected by the K locale lookup.
    pub fn base_table(&self) -> &BTreeMap<String, String> {
        table(&self.base, &self.tables)
    }
}
fn table<'a>(
    base: &str,
    tables: &'a BTreeMap<String, BTreeMap<String, String>>,
) -> &'a BTreeMap<String, String> {
    let mut names = Vec::new();
    let ends: Vec<_> = tables
        .keys()
        .map(|x| {
            names.extend(x.as_bytes());
            n(names.len())
        })
        .collect();
    let i = k::ct_strings_base_table(base.as_bytes(), &names, &ends).unwrap();
    tables
        .values()
        .nth(i as usize)
        .expect("no entry found for key")
}
/// Resolve a text call against the current scope.
pub fn is_text_call(name: &str, scope: &Scope) -> bool {
    k::ct_strings_is_text_call(name.as_bytes(), 99).unwrap()
        && k::ct_strings_is_text_call(
            name.as_bytes(),
            wire::binding(scope.lookup(name).map(|(r, _)| r)),
        )
        .unwrap()
}
fn drive(
    locale: bool,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    shapes: &Shapes,
) -> Result<(), TypeError> {
    let base = shapes.strings.as_ref().map_or("", |s| s.base.as_str());
    let mut w = wire::Wire::args(base, args);
    let mut present = if shapes.strings.is_some() { 2 } else { 0 };
    let mut used = vec![0; args.len()];
    let mut info = [0; 2];
    let mut dst = Vec::new();
    loop {
        dst.resize(192 + 2 * w.data.len(), 0);
        let code = k::ct_strings_step(
            locale as u32,
            present,
            n(args.len()),
            n(base.len()),
            &w.data,
            &w.rows,
            &mut used,
            &mut info,
            &mut dst,
        )
        .unwrap();
        let id = match code {
            0 => return Ok(()),
            1 => {
                let i = info[0] as usize - 1;
                w.typed(i, &infer(wire::child(&args[i], locale), scope, shapes)?);
                continue;
            }
            16 => {
                w.table(table(base, &shapes.strings.as_ref().unwrap().tables));
                present = 1;
                continue;
            }
            2 | 3 => "type-set-locale",
            4 | 9 => "type-strings-missing",
            5 => "type-strings-key",
            6 | 7 | 8 | 13 => "type-strings-argument",
            10 | 11 => "type-strings-unknown-key",
            12 => "type-strings-placeholder",
            _ => panic!("invalid strings transport"),
        };
        dst.truncate(info[1] as usize);
        return err(
            id,
            String::from_utf8(dst).unwrap(),
            wire::span(args, span, info[0]),
        );
    }
}
pub(crate) fn set_locale_args(
    args: &[Expr],
    scope: &Scope,
    shapes: &Shapes,
    span: Span,
) -> Result<(), TypeError> {
    drive(true, args, span, scope, shapes)
}
pub(crate) fn check_call(
    args: &[Expr],
    span: Span,
    scope: &Scope,
    shapes: &Shapes,
) -> Result<Ty, TypeError> {
    drive(false, args, span, scope, shapes).map(|()| Ty::String)
}
