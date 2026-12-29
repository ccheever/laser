//! An Ibex with the library of `rows.lsrr` and the odd values of `odd.js` in it.
#![allow(dead_code)]
use ibex_compile::{CompileOptions, compile_source};
use ibex_value::Value;
use ibex_vm::{Vm, VmConfig};
use laser_js::Library;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

/// Built once for each run of the tests, from the text as it is now.
pub fn library() -> &'static Library {
    static LIB: OnceLock<&'static Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let tool = std::env::var("LASER").unwrap_or(here.join("../../../r/laser.py").to_string_lossy().into());
        let folder = std::env::temp_dir().join(format!("laser_js_{}_rows", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let out = folder.join("rows.dylib");
        let done = Command::new("python3").args(["-B", &tool, "build"]).arg(here.join("rows.lsrr")).args(["--js", "-o"]).arg(&out).output().expect("python3");
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        let lib = laser_js::load(out.to_str().unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&folder);           // it is in memory now
        lib
    })
}

pub fn vm() -> Vm {
    let mut vm = Vm::new(VmConfig { max_heap_bytes: 256 << 20, fuel_budget: u64::MAX, ..VmConfig::default() }).unwrap();
    #[cfg(feature = "shared")]
    ibex_shared_mem::install(&mut vm, Default::default()).unwrap();
    let lib = laser_js::install(&mut vm, library()).unwrap();
    vm.set_global("lib", lib).unwrap();
    run(&mut vm, include_str!("../odd.js"));
    vm
}

pub fn run(vm: &mut Vm, text: &str) {
    if let Err(e) = vm.run_module(compile_source(text, &CompileOptions::default()).expect("this is no JavaScript")) {
        panic!("{e}");
    }
}

/// Call a function of the page. What it gives is held by the root that comes back.
pub fn page(vm: &mut Vm, name: &str, args: &[f64]) -> usize {
    let f = vm.get_global(name);
    let args: Vec<Value> = args.iter().map(|x| Value::from_f64(*x)).collect();
    match vm.call_value(f, Value::UNDEFINED, &args) {
        Ok(v) => vm.push_root(v),
        Err(e) => panic!("{name}{args:?} throws {}", said(vm, Err(e))),
    }
}

/// Everything that JavaScript can see of a result, as text. NaN is told by its bits, and there is only one.
pub fn said(vm: &mut Vm, got: Result<Value, Value>) -> String {
    match got {
        Ok(v) => shown(vm, v),
        Err(e) if !e.is_object() => format!("throws {}", shown(vm, e)),
        Err(e) => {
            let at = vm.push_root(e);
            let mut text = String::from("throws");
            for part in ["name", "message"] {
                let v = ibex_seam::get_plain_prop(vm, e, part).unwrap();
                text += &format!(" {}", shown(vm, v));
            }
            vm.pop_roots(at);
            text
        }
    }
}

fn shown(vm: &Vm, v: Value) -> String {
    if let Some(n) = v.as_f64() {
        assert!(!n.is_nan() || v.raw() == Value::from_f64(f64::NAN).raw(), "a NaN with bits of its own: {:x}", v.raw());
        return format!("{n:?}");
    }
    if let Some(b) = v.as_bool() {
        return b.to_string();
    }
    if v.is_string() {
        return ibex_seam::as_str_cow(vm, v).unwrap().to_string();
    }
    if v.is_bigint() {
        return ibex_vm::bigint::bigint_to_string(vm, v.as_ptr().unwrap(), 10) + "n";
    }
    if v.is_object() {
        let all = ibex_seam::plain_object_entries(vm, v).unwrap();
        return format!("{{{}}}", all.iter().map(|(k, v)| format!("{k}: {}", shown(vm, *v))).collect::<Vec<_>>().join(", "));
    }
    format!("{v:?}")
}

/// Threads, each with a share of the work and an Ibex of its own.
pub fn share(all: u64, threads: u64, job: impl Fn(u64, u64) + Sync) {
    library();
    std::thread::scope(|s| {
        let job = &job;
        let all: Vec<_> = (0..threads).map(|k| std::thread::Builder::new().stack_size(16 << 20).spawn_scoped(s, move || job(k * all / threads, (k + 1) * all / threads)).unwrap()).collect();
        for t in all {
            if let Err(e) = t.join() {
                std::panic::resume_unwind(e);
            }
        }
    });
}
