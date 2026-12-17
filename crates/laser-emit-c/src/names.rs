//! @ref LLP 0043.011#foreign-spelling — only foreign spellings change.
//! The IR, field indices, calling convention and link names stay intact.
use laser_ir::{IrFunction, IrModule, RecordDef, VariantDef};
use std::borrow::Cow;

fn c_reserved(name: &str) -> bool {
    matches!(
        name,
        "auto"
            | "break"
            | "case"
            | "char"
            | "const"
            | "continue"
            | "default"
            | "do"
            | "double"
            | "else"
            | "enum"
            | "extern"
            | "float"
            | "for"
            | "goto"
            | "if"
            | "inline"
            | "int"
            | "long"
            | "register"
            | "restrict"
            | "return"
            | "short"
            | "signed"
            | "sizeof"
            | "static"
            | "struct"
            | "switch"
            | "typedef"
            | "union"
            | "unsigned"
            | "void"
            | "volatile"
            | "while"
            | "_Alignas"
            | "_Alignof"
            | "_Atomic"
            | "_Bool"
            | "_Complex"
            | "_Generic"
            | "_Imaginary"
            | "_Noreturn"
            | "_Static_assert"
            | "_Thread_local"
            | "bool"
            | "true"
            | "false"
            | "NULL"
            | "NAN"
            | "INFINITY"
            | "alignas"
            | "alignof"
            | "static_assert"
            | "thread_local"
            | "asm"
            | "typeof"
            | "nullptr"
            | "constexpr"
    )
}

pub(crate) fn rust_reserved(name: &str) -> bool {
    matches!(
        name,
        "_" | "as"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
            | "async"
            | "await"
            | "dyn"
            | "abstract"
            | "become"
            | "box"
            | "do"
            | "final"
            | "macro"
            | "override"
            | "priv"
            | "typeof"
            | "unsized"
            | "virtual"
            | "yield"
            | "try"
            | "gen"
    )
}

// @ref LLP 0043.011#revisions — normal names win, even if they look
// generated. A numeric fallback cannot be another keyword's first choice.
fn field<'a>(
    name: &'a str,
    index: usize,
    reserved: fn(&str) -> bool,
    taken: impl Fn(&str) -> bool,
) -> Cow<'a, str> {
    if !reserved(name) {
        return Cow::Borrowed(name);
    }
    let mut label = format!("laser_field_{name}");
    if taken(&label) {
        label = format!("laser_field_{index}");
        while taken(&label) {
            label.push('_');
        }
    }
    Cow::Owned(label)
}

pub(crate) fn c_field(row: &RecordDef, i: usize) -> Cow<'_, str> {
    field(&row.fields[i].name, i, c_reserved, |candidate| {
        row.fields.iter().any(|f| f.name == candidate)
    })
}

pub(crate) fn rust_field(row: &RecordDef, i: usize) -> Cow<'_, str> {
    field(&row.fields[i].name, i, rust_reserved, |candidate| {
        row.fields.iter().any(|f| f.name == candidate)
    })
}

pub(crate) fn c_payload(v: &VariantDef, i: usize) -> Cow<'_, str> {
    field(&v.fields[i].0, i, c_reserved, |candidate| {
        v.fields.iter().any(|f| f.0 == candidate)
    })
}

/// Prototype labels are optional. A typedef hidden by an earlier
/// parameter stops being a type in the remainder of that prototype.
pub(crate) fn prototype_arg(mut ty: String, name: &str, m: &IrModule) -> String {
    if !c_reserved(name)
        && !matches!(
            name,
            "out_ret" | "uint8_t" | "uint32_t" | "uint64_t" | "int32_t" | "int64_t" | "size_t"
        )
        && !name.starts_with("Laser")
        && !name.starts_with("SlabView_")
        && !m.records.iter().any(|r| r.name == name)
        && !m.sums.iter().any(|s| s.name == name)
    {
        ty.push(' ');
        ty.push_str(name);
    }
    ty
}

/// Allocate one binding per ID for both declarations and every use.
/// All slice temporaries start with _len_, no binding may do so.
pub(crate) fn rust_params<'a>(f: &'a IrFunction, prefix: &str) -> Vec<Cow<'a, str>> {
    let callee = |s: &str| s.strip_prefix(prefix) == Some(f.name.as_str());
    let params = || {
        f.params
            .iter()
            .map(|id| f.locals[id.0 as usize].name.as_str())
    };
    params()
        .zip(&f.params)
        .map(|(name, id)| {
            if !rust_reserved(name)
                && !callee(name)
                && !name.starts_with("_len_")
                && !matches!(name, "out_ret" | "Ok" | "Err" | "Some" | "None")
            {
                return Cow::Borrowed(name);
            }
            let mut arg = format!("laser_arg_{}", id.0);
            while callee(&arg) || params().any(|other| other == arg) {
                arg.push('_');
            }
            Cow::Owned(arg)
        })
        .collect()
}
