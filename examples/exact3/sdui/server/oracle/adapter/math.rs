use exact_sdui_wire::math_layout::{decode_math_ast, MathBox, MathLayout};
use ss_bindings::ffi;

pub const MAX_TEX_INPUT_BYTES: usize = 4096;

pub fn compile_tex_to_wire(tex: &str) -> Result<Vec<u8>, String> {
    let mut dst = vec![0; 16384];
    let v = ffi::ss_compile_tex_to_wire(tex.as_bytes(), &mut dst).unwrap();
    if v as u32 != 0 {
        let mut message = vec![0; tex.len() + 128];
        let n = ss_bindings::routes::ffi::ss_tex_message(
            v as u32,
            (v >> 32) as u32,
            tex.as_bytes(),
            &mut message,
        )
        .unwrap();
        if n != 0 && n != u32::MAX {
            message.truncate(n as usize);
            return Err(String::from_utf8(message).unwrap());
        }
        return Err(format!("TeX error {} at token {}", v as u32, v >> 32));
    }
    dst.truncate((v >> 32) as usize);
    Ok(dst)
}

pub fn parse_tex_to_math_ast(tex: &str) -> Result<MathBox, String> {
    decode_math_ast(&compile_tex_to_wire(tex)?).map_err(|e| format!("{e:?}"))
}

pub fn lower_math_rules_to_vector(layout: &MathLayout) -> Result<Vec<u8>, String> {
    let mut input = vec![];
    input.extend(layout.width.to_le_bytes());
    input.extend(layout.height.to_le_bytes());
    for rule in &layout.rules {
        input.extend(rule.thickness.to_le_bytes());
        input.extend(u32::try_from(rule.points.len()).unwrap().to_le_bytes());
        for (x, y) in &rule.points {
            input.extend(x.to_le_bytes());
            input.extend(y.to_le_bytes());
        }
    }
    let mut dst = vec![0; 65536];
    let v = ffi::ss_lower_math_rules_to_vector(&input, &mut dst).unwrap();
    if v as u32 != 0 {
        return Err(format!("math rule vector rejected: {}", v as u32));
    }
    dst.truncate((v >> 32) as usize);
    Ok(dst)
}
