//! @ref LLP 0043.034.002#bits-on-the-wire — checked status and
//! value in one reply. No host-visible output pointer.
use super::{HostUnit, Wire};
use std::fmt::Write as _;

fn wire(t: Wire) -> &'static str {
    match t.tag {
        "bool" | "u8" => "uint32_t",
        _ => t.c,
    }
}
fn invalid(t: Wire) -> Option<u32> {
    match t.tag {
        "bool" => Some(1),
        "u8" => Some(255),
        _ => None,
    }
}

// @ref LLP 0043.034.002#narrow-success-marker — zero is never a
// valid narrow reply. In particular, a missing JS return becomes zero.
pub(super) fn reply(t: Wire) -> &'static str {
    if invalid(t).is_some() {
        "tag8"
    } else {
        "tag32"
    }
}
fn transport(t: Wire) -> (&'static str, u32, u64) {
    if invalid(t).is_some() {
        ("uint32_t", 8, 65536)
    } else {
        ("uint64_t", 32, 1 << 48)
    }
}
pub(super) fn emit(unit: &HostUnit, c: &mut String) {
    let prefix = &unit.prefix;
    c.push_str("\nstatic volatile uint32_t laserk_host_active;\n");
    for (i, s) in unit.imports.iter().enumerate() {
        let name = &s.name;
        let mut args = s.parameters(|_, t| wire(t).into());
        if args.is_empty() {
            args.push_str("void");
        }
        let ty = s.result.c;
        let (word, shift, marker) = transport(s.result);
        writeln!(
            c,
            r#"__attribute__((import_module("{prefix}"),import_name("{name}")))
extern {word} laserk_import_{i}({args});
static uint32_t laserk_hook_{name}(void *ctx{}, {ty} *out) {{
    {word} pair = laserk_import_{i}({});
    if (pair == (({word})2 << {shift})) return 101;
    pair ^= ({word}){marker}ull;
    if (pair >> {shift}) return 102;"#,
            super::after(&s.c_decl()),
            s.values()
        )
        .unwrap();
        if let Some(max) = invalid(s.result) {
            writeln!(c, "    if (pair > {max}) return 102;").unwrap();
        }
        writeln!(c, "    *out = ({ty})(uint32_t)pair;\n    return 0;\n}}").unwrap();
    }
    for s in &unit.entries {
        let name = &s.name;
        let mut args = s.parameters(|i, t| format!("{} a{i}", wire(t)));
        if args.is_empty() {
            args.push_str("void");
        }
        let (word, shift, marker) = transport(s.result);
        writeln!(c,"{word} {prefix}{name}({args}) {{\n    if (laserk_host_active) return ({word})4 << {shift};").unwrap();
        for (i, (_, t)) in s.args.iter().enumerate() {
            if let Some(max) = invalid(*t) {
                writeln!(c, "    if (a{i} > {max}) return ({word})3 << {shift};").unwrap();
            }
        }
        writeln!(
            c,
            "    laserk_host_active = 1;
    {} value = 0;
    uint32_t status = laserk_body_{name}(NULL{}, &value);
    laserk_host_active = 0;
    if (status) return ({word})(status == 101 ? 2 : status == 102 ? 3 : 1) << {shift};
    return (uint32_t)value | ({word}){marker}ull;
}}",
            s.result.c,
            super::after(&s.values())
        )
        .unwrap();
    }
}
