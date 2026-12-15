use std::io::{self, Read, Write};
mod lib {
    include!("abi/emit.rs");
}
fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut cursor = input.as_slice();
    while !cursor.is_empty() {
        let mode = u32::from_le_bytes(cursor[..4].try_into().unwrap());
        let n = u32::from_le_bytes(cursor[4..8].try_into().unwrap()) as usize;
        let size = u32::from_le_bytes(cursor[8..12].try_into().unwrap()) as usize;
        let p = &cursor[12..12 + n];
        cursor = &cursor[12 + n..];
        let mut dst = vec![0; size];
        let result = match mode {
            16 => lib::cli_module_rust(p, &mut dst),
            17 => lib::cli_typescript(p, &mut vec![0; n], &mut dst),
            20 => lib::cli_typescript_exporting(p, &mut vec![0; n], &mut dst),
            21 => lib::cli_emit_invalid(p, &mut dst),
            18 => lib::cli_rust(p, &mut dst),
            19 => lib::cli_rust_json(p, &mut dst),
            _ => lib::cli_rust_with_options(p, mode, &mut dst),
        }
        .unwrap();
        io::stdout().write_all(&result.to_le_bytes()).unwrap();
        if result >= 0 {
            io::stdout().write_all(&dst[..result as usize]).unwrap();
        }
    }
}
