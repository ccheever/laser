// Host operations and workspace loans for the K build machine.
mod linux;
use std::{env, fs, path::PathBuf};
const FONT: &str = "fonts/born2bsportyv2-16.bdf";

fn main() {
    let mut phase = 0;
    let mut success = true;
    let mut result = 0;
    let mut src = Vec::new();
    let mut table = Vec::new();
    let mut out = Vec::new();
    let mut dir = None;
    loop {
        phase = linux::lx_build_step(phase, success, result).unwrap();
        match phase {
            0 => return,
            1 => println!("cargo:rerun-if-changed={FONT}"),
            2 => match fs::read(FONT) {
                Ok(bytes) => src = bytes,
                Err(_) => success = false,
            },
            3 => result = linux::lx_compile_font(&src, &mut table, &mut out).unwrap(),
            4 => table.resize(
                (result as u32 as usize).max(table.len().saturating_mul(2).min(u32::MAX as usize)),
                0,
            ),
            5 => out.resize(result as u32 as usize, 0),
            6 => {
                dir = env::var_os("OUT_DIR").map(PathBuf::from);
                success = dir.is_some();
            }
            7 => {
                success = fs::write(
                    dir.take().unwrap().join("glyphs.rs"),
                    &out[..result as usize],
                )
                .is_ok()
            }
            102 | 203 => panic!("read the BDF font"),
            106 => panic!("OUT_DIR"),
            107 => panic!("write the table"),
            204 => panic!("{FONT}:{}: needs a number", result as u32),
            205 => panic!("{FONT}: FONT_ASCENT and FONT_DESCENT come first"),
            206 => panic!("a bitmap row is hexadecimal"),
            207 => panic!("{FONT}: glyph is wider than the 16 columns a row holds"),
            208 => panic!("the font has a glyph"),
            209 => panic!("{FONT}: the glyphs are one unbroken range"),
            _ => panic!("font is too large for the portable index"),
        }
    }
}
