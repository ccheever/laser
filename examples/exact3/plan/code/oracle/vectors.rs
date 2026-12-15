use exact_plan::{bytecode::*, Opcode, Stdlib};
use std::fs::write;

fn main() {
    // Includes the entire stdlib_tables_and_transitive_walk_agree roster.
    let mut rows = Vec::new();
    for b in 0..=255u8 {
        if let Some(f) = Stdlib::from_wire(b) {
            rows.push(stdlib_list_stepped(f) as u8
                      | ((stdlib_checks_string_extent(f) as u8) << 1)
                      | ((stdlib_returns_option(f) as u8) << 2));
        }
    }
    write("flags.bin", rows).unwrap();
    let mut ops = Vec::new();
    for b in 0..=255u8 {
        if let Some(op) = Opcode::from_wire(b) {
            let text = js_binary_operator(op).unwrap_or("").as_bytes();
            ops.extend_from_slice(text);
            ops.resize(ops.len() + 2 - text.len(), 0);
        }
    }
    write("ops.bin", ops).unwrap();
}
