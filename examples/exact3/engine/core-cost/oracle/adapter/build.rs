use std::{
    env, fs,
    path::{Path, PathBuf},
};
#[path = "src/sources.rs"]
mod sources;

fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let paths = [
        "../../apps/hello/app.contract",
        "../cost/src/rows.contract",
        "../../apps/notes/app.contract",
    ];
    for path in paths.into_iter().chain(["src/sources.rs"]) {
        println!("cargo:rerun-if-changed={path}");
    }
    for i in 0..8 {
        let mut stem = [0; 6];
        let request = sources::k::cc_product(i, &mut stem).unwrap();
        let name = std::str::from_utf8(&stem[..(request & 255) as usize]).unwrap();
        let src = (request >> 16) as usize;
        let path = paths[src];
        let plan = if src == 2 {
            contract::compile_path(Path::new(path)).unwrap()
        } else {
            let text = fs::read_to_string(path).unwrap();
            contract::compile(&sources::edit(&text, (request >> 8) & 255)).unwrap()
        };
        fs::write(output.join(format!("{name}.plan")), plan.encode()).unwrap();
        fs::write(
            output.join(format!("{name}.links.rs")),
            exact_core_link::emit(&plan).unwrap(),
        )
        .unwrap();
    }
}
