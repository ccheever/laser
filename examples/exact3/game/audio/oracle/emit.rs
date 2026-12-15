use laser_emit_c::{emit_module, EmitOptions};
fn main() {
    let raw = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let (src, _) = laser_syntax::compact::lower_with_asm(&raw).unwrap();
    let m = laser_ir::elaborate_source("audio", &src);
    assert!(!m.has_errors());
    let checked = emit_module(
        &m,
        EmitOptions {
            force_all_checks: true,
            static_internal: false,
            header_inline: false,
            ..Default::default()
        },
    );
    print!("{}", checked.c_source);
}
