//! `r/tests/js/table.mjs` in Ibex: every kind of value, 10,000 of each. The same file runs in Node, and `r/tests/js.py` compares what the
//! two say. The first line of the program that this runs is the one import that everybody writes.
//!
//!     COUNT=300 cargo test --offline --features shared --test table -- --nocapture
use ibex_compile::{CompileOptions, compile_file};
use ibex_value::Value;
use ibex_vm::{Vm, VmConfig};
use std::path::{Path, PathBuf};
use std::process::Command;

fn built(name: &str) -> (PathBuf, &'static laser_js::Library) {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tool = std::env::var("LASER").unwrap_or(here.join("../../../r/laser.py").to_string_lossy().into());
    let to = std::env::temp_dir().join(format!("laser_js_{}_{name}", std::process::id()));
    std::fs::create_dir_all(&to).unwrap();
    let out = to.join(format!("{name}.dylib"));
    let done = Command::new("python3").args(["-B", &tool, "build"]).arg(here.join(format!("../../../r/tests/js/{name}.lsrr"))).args(["--js", "-o"]).arg(&out).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let lib = laser_js::load(out.to_str().unwrap()).unwrap();
    (to, lib)
}

fn collect(vm: &mut Vm, _this: Value, _args: &[Value], _op: u16) -> Result<Value, Value> {
    let (was, page) = (vm.heap.minor_gcs + vm.heap.major_gcs, "x".repeat(2000));
    while vm.heap.minor_gcs + vm.heap.major_gcs == was {    // Ibex collects while JavaScript runs only if there is no room left
        vm.alloc_str(&page).map_err(|_| Value::UNDEFINED)?;
    }
    Ok(Value::UNDEFINED)
}

fn vm(name: &str, lib: &'static laser_js::Library) -> Vm {
    let mut vm = Vm::new(VmConfig { max_heap_bytes: 256 << 20, fuel_budget: u64::MAX, ..VmConfig::default() }).unwrap();
    ibex_shared_mem::install(&mut vm, Default::default()).unwrap();
    laser_js::add(&mut vm, name, lib).unwrap();
    let id = ibex_vm::host::register_external_native(&mut vm, collect);
    let f = ibex_vm::host::alloc_external_native_method(&mut vm, "collect", id, 0).unwrap();
    vm.set_global("collect", Value::from_object(f)).unwrap();
    vm
}

fn run(vm: &mut Vm, file: &Path) {
    let code = compile_file(file, &CompileOptions::default()).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    if let Err(e) = vm.run_module(code) {
        panic!("{e}");
    }
}

#[test]
fn every_kind_of_value() {
    let (to, lib) = built("kinds");
    let file = to.join("table.mjs");
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../r/tests/js/table.mjs"), &file).unwrap();
    let mut vm = vm("kinds", lib);
    let count = std::env::var("COUNT").map_or(10_000.0, |n| n.parse().unwrap());
    vm.set_global("COUNT", Value::from_f64(count)).unwrap();
    if let Ok(only) = std::env::var("ONLY") {
        let s = vm.alloc_str(&only).unwrap();
        vm.set_global("ONLY", Value::from_string(s)).unwrap();
    }
    if std::env::var_os("COLLECT").is_some() {              // a collection at each allocation, so whatever is held without a root is found
        vm.heap.gc_stress = true;
        vm.state.gc_stress = true as _;
    }
    run(&mut vm, &file);
    let table = vm.get_global("table");
    let text = ibex_seam::as_str_cow(&vm, table).unwrap().to_string();
    println!("{text}");
    if let Ok(to) = std::env::var("TABLE") {
        std::fs::write(to, &text).unwrap();
    }
    let _ = std::fs::remove_dir_all(to);
    assert!(text.ends_with("all right"));
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Blocks {
    blocks: u32,
    bytes: usize,
    most: usize,
    taken: usize,
}
unsafe extern "C" {
    fn malloc_zone_statistics(zone: *const u8, stats: *mut Blocks);
}
fn blocks() -> (u32, usize) {
    let mut b = Blocks::default();
    unsafe { malloc_zone_statistics(std::ptr::null(), &mut b) };
    (b.blocks, b.bytes)
}

/// `r/tests/js/left.mjs`: whatever ends a call early leaves nothing behind. `stops.rs` says why this starts itself again.
#[test]
fn nothing_is_left() {
    if std::env::var_os("MallocNanoZone").is_none_or(|x| x != "0") {
        let done = Command::new(std::env::current_exe().unwrap()).args(["--exact", "nothing_is_left", "--nocapture"]).env("MallocNanoZone", "0").output().unwrap();
        print!("{}", String::from_utf8_lossy(&done.stdout).lines().filter(|l| l.contains("10,000")).map(|l| l.to_string() + "\n").collect::<String>());
        return assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    }
    let (to, lib) = built("kinds");
    let file = to.join("left.mjs");
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../r/tests/js/left.mjs"), &file).unwrap();
    let mut vm = vm("kinds", lib);
    run(&mut vm, &file);
    let _ = std::fs::remove_dir_all(to);
    let mut most = 0;
    let mut some = |vm: &mut Vm, n: usize| {
        for _ in 0..n {
            let turns = vm.get_global("turns");
            if let Err(e) = vm.call_value(turns, Value::UNDEFINED, &[Value::from_f64(1000.0)]) {
                let v = ibex_seam::get_plain_prop(vm, e, "message").unwrap();
                panic!("{}", ibex_seam::as_str_cow(vm, v).unwrap());
            }
            most = most.max(laser_js::held::count());
            vm.collect_major().unwrap();
            laser_js::held::sweep();
            assert_eq!(laser_js::held::count(), 0, "something that JavaScript let go of has not ended");
        }
        blocks()
    };
    let (before, after) = (some(&mut vm, 3), some(&mut vm, 10));
    println!("before 10,000 turns {} blocks with {} bytes, after them {} with {}. At most {most} things were held", before.0, before.1, after.0, after.1);
    assert_eq!(after, before);
}
