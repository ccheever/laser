use crate::*;
use contract_syntax::{Attr, Expr, Span};
fn lit(s: impl AsRef<[u8]>) -> String {
    let mut out = String::from("b\"");
    for &b in s.as_ref() {
        if (32..127).contains(&b) && !matches!(b, b'"' | b'\\') {
            out.push(b as char);
        } else {
            out.push_str(&format!("\\x{b:02x}"));
        }
    }
    out.push('"');
    out
}
fn answer(group: &str, test: String) {
    println!("\nATTR_VECTOR {group} {test}");
}
#[test]
fn wrappers() {
    let mut seed = 1153u32;
    for tag in ["view","column","row","rows","Row","table","dl","","列","view\0"] {
        for _ in 0..4 {
            let t = if seed % 2 == 0 {tag.to_string()} else {format!("{tag}{}",seed%11)};
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            answer("div",format!("cl_tables_is_div({})=={}",lit(&t),tables::is_div(&t)));
        }
    }
}
