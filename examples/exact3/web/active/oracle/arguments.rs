// A stand-in compiler records exactly which arguments build.rs requested.
// Separate integration tests run the real compiler and compare its results.
use std::{env, fs::OpenOptions, io::Write};
fn main() {
    let out = env::var("OUT_DIR").unwrap();
    let args = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .join("\0")
        .replace(&format!("{out}/libexact_markdown.rlib"), "@library")
        .replace(&format!("{out}/reader.wasm"), "@wasm");
    let reader = args.contains("--crate-type=cdylib");
    match env::var("FAIL_STAGE").as_deref() {
        Ok("spawn-reader") => std::fs::remove_file(env::current_exe().unwrap()).unwrap(),
        Ok("exit-markdown") if !reader => std::process::exit(7),
        Ok("exit-reader") if reader => std::process::exit(8),
        _ => {}
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(env::var_os("ARG_LOG").unwrap())
        .unwrap();
    writeln!(f, "{args}").unwrap();
}
