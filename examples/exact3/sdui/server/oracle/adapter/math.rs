use exact_sdui_wire::math_layout::{MathBox, MathLayout};
use ss_bindings::ffi;
pub const MAX_TEX_INPUT_BYTES: usize = 4096;

fn tex_error(v: u64, tex: &str, pool: &[u8]) -> String {
    let mut message = vec![0; ss_bindings::extent(tex.len() + 128)];
    let detail = if v as u32 == 11 {
        &pool[..(v >> 32) as usize]
    } else {
        tex.as_bytes()
    };
    let n =
        ss_bindings::routes::ffi::ss_tex_message(v as u32, (v >> 32) as u32, detail, &mut message)
            .unwrap();
    assert!(n > 0 && n as usize <= message.len());
    message.truncate(n as usize);
    String::from_utf8(message).unwrap()
}

pub fn compile_tex_to_wire(tex: &str) -> Result<Vec<u8>, String> {
    let mut dst = vec![0; 16384];
    let v = ffi::ss_compile_tex_to_wire(tex.as_bytes(), &mut dst).unwrap();
    if v as u32 != 0 {
        return Err(tex_error(v, tex, &dst));
    }
    dst.truncate((v >> 32) as usize);
    Ok(dst)
}

// Rehydrate the validated MathBox tape directly. Rust's wire decoder
// imposes a smaller matrix bound than the public parser does.
pub fn parse_tex_to_math_ast(tex: &str) -> Result<MathBox, String> {
    fn box_value(t: &mut std::slice::Iter<'_, u64>, pool: &[u8]) -> MathBox {
        use MathBox::*;
        fn word(t: &mut std::slice::Iter<'_, u64>) -> u64 {
            *t.next().unwrap()
        }
        let text = |s: u64| {
            let start = s as u32 as usize;
            std::str::from_utf8(&pool[start..start + (s >> 32) as usize])
                .unwrap()
                .to_owned()
        };
        match word(t) {
            0 => Row((0..word(t)).map(|_| box_value(t, pool)).collect()),
            1 => Ident(text(word(t))),
            2 => Number(text(word(t))),
            3 => Op(text(word(t))),
            4 => Text(text(word(t))),
            5 => Frac {
                num: Box::new(box_value(t, pool)),
                den: Box::new(box_value(t, pool)),
            },
            6 => {
                let idx = word(t);
                Sqrt {
                    body: Box::new(box_value(t, pool)),
                    index: (idx != 0).then(|| Box::new(box_value(t, pool))),
                }
            }
            7 => Sup {
                base: Box::new(box_value(t, pool)),
                sup: Box::new(box_value(t, pool)),
            },
            8 => Sub {
                base: Box::new(box_value(t, pool)),
                sub: Box::new(box_value(t, pool)),
            },
            9 => SubSup {
                base: Box::new(box_value(t, pool)),
                sub: Box::new(box_value(t, pool)),
                sup: Box::new(box_value(t, pool)),
            },
            10 => Delimited {
                open: text(word(t)),
                close: text(word(t)),
                body: Box::new(box_value(t, pool)),
            },
            11 => Matrix {
                rows: (0..word(t))
                    .map(|_| (0..word(t)).map(|_| box_value(t, pool)).collect())
                    .collect(),
            },
            _ => unreachable!(),
        }
    }
    let mut pool = vec![0; 65536];
    let mut tape = vec![0; 2048];
    let v = ffi::ss_parse_tex_to_math_ast(tex.as_bytes(), &mut tape, &mut pool).unwrap();
    if v as u32 != 0 {
        return Err(tex_error(v, tex, &pool));
    }
    let mut it = tape[..(v >> 32) as usize].iter();
    let result = box_value(&mut it, &pool);
    assert!(it.next().is_none());
    Ok(result)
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
        let n = ffi::ss_rule_message(v, &mut dst).unwrap();
        assert_ne!(n, 0);
        dst.truncate(n as usize);
        return Err(String::from_utf8(dst).unwrap());
    }
    dst.truncate((v >> 32) as usize);
    Ok(dst)
}
