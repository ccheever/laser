use std::{
    env, fs,
    path::{Path, PathBuf},
};
#[path = "src/build_sources.rs"]
mod sources;

fn main() {
    let mut plans = Vec::new();
    let mut dir = PathBuf::new();
    let mut source = String::new();
    let mut links = String::new();
    let mut error = None;
    for cursor in 0.. {
        let mut path = [0; 64];
        let req = sources::k::cc_build(cursor, error.is_none(), &mut path).unwrap();
        if req == u32::MAX {
            panic!("build refused: {error:?}")
        }
        let name = std::str::from_utf8(&path[..(req >> 24) as usize]).unwrap();
        let slot = ((req >> 8) & 255) as usize;
        let result: Result<(), String> = (|| {
            match req & 255 {
                1 => {
                    dir = env::var_os("OUT_DIR")
                        .ok_or("Cargo output directory")?
                        .into()
                }
                2 => println!("cargo:rerun-if-changed={name}"),
                3 => source = fs::read_to_string(name).map_err(|e| e.to_string())?,
                4 => plans.push(
                    contract::compile(&sources::edit(&source, (req >> 16) & 255))
                        .map_err(|e| format!("{e:?}"))?,
                ),
                5 => plans
                    .push(contract::compile_path(Path::new(name)).map_err(|e| format!("{e:?}"))?),
                6 => fs::write(dir.join(name), plans[slot].encode()).map_err(|e| e.to_string())?,
                7 => links = exact_core_link::emit(&plans[slot]).map_err(|e| format!("{e:?}"))?,
                8 => fs::write(dir.join(name), &links).map_err(|e| e.to_string())?,
                0 => {}
                _ => unreachable!(),
            }
            Ok(())
        })();
        if req == 0 {
            break;
        }
        error = result.err();
    }
}
