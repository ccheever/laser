//! Run a module of JavaScript in Ibex with libraries of Laser: run FILE.mjs LIBRARY.dylib…
use ibex_compile::{CompileOptions, compile_file};
use ibex_vm::{Vm, VmConfig};
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [file, libs @ ..] = &args[..] else { panic!("run FILE.mjs LIBRARY.dylib…") };
    let mut vm = Vm::new(VmConfig { max_heap_bytes: 1 << 30, fuel_budget: u64::MAX, ..VmConfig::default() }).unwrap();
    for lib in libs {
        let name = Path::new(lib).file_stem().unwrap().to_str().unwrap();
        laser_js::add(&mut vm, name, laser_js::load(lib).unwrap_or_else(|e| panic!("{e}"))).unwrap();
    }
    let code = compile_file(Path::new(file), &CompileOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    if let Err(e) = vm.run_module(code) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
