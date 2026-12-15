//! Quick mutation screen only. Use the checkout's unmodified K frontend
//! and checked C backend on the complete replay. check.sh separately runs
//! Lean and all three test arms on the port and its permanent test seeds.
use laser_emit_c::{compile_c_to_executable, emit_module, EmitOptions};
use laser_ir::{elaborate_k, PointerWidth};
use std::{fmt::Write, io::Read, path::Path};

fn main() {
    let mut src = String::new();
    std::io::stdin().read_to_string(&mut src).unwrap();
    let (beam, asm) = laser_syntax::compact::lower_with_asm(&src).unwrap();
    assert!(asm.is_empty());
    let (module, _) = elaborate_k("replay", &beam, &[], Some(PointerWidth::W64));
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let mut c = emit_module(
        &module,
        EmitOptions {
            force_all_checks: true,
            static_internal: false,
            header_inline: false,
            ..Default::default()
        },
    )
    .c_source;
    c.push_str("\n#include <stdio.h>\nint main(void) {\n");
    let mut count = 0;
    for f in &module.functions {
        let name = &f.name;
        if name.starts_with("test_") && f.params.is_empty() {
            writeln!(c, "{{bool ok=false; unsigned st=laser_{name}(&ok); if(st||!ok){{printf(\"FAIL {name} %u\\n\",st);return 1;}}}}").unwrap();
            count += 1;
        }
    }
    assert!(count > 0);
    writeln!(c, "puts(\"{count} passed\");return 0;}}").unwrap();
    compile_c_to_executable(&c, Path::new("screen"), "-O0", false).unwrap();
}
