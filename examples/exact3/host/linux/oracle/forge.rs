// Host operations and workspace loans for the K build machine.
mod linux;
use std::{env, fs, path::PathBuf};
const FONT: &str = "fonts/born2bsportyv2-16.bdf";

fn main() {
    let mut failure = None;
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
                Err(e) => {
                    failure = Some(e);
                    success = false;
                }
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
                failure = fs::write(
                    dir.take().unwrap().join("glyphs.rs"),
                    &out[..result as usize],
                )
                .err();
                success = failure.is_none();
            }
            102 => panic!("read the BDF font: {:?}", failure.unwrap()),
            106 => panic!("OUT_DIR"),
            107 => panic!("write the table: {:?}", failure.unwrap()),
            203..=214 => panic!(
                "{}",
                std::str::from_utf8(&out[..result as u32 as usize]).unwrap()
            ),
            _ => unreachable!(),
        }
    }
}
