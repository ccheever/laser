//! What sharing costs in Ibex. `one/js/share/share.py` builds and runs this, and LLP 0068.012 has the limits, from before this ran.
//!
//!     share FOLDER THE_SAME_AGAIN PLAIN_C.dylib OUT.csv
use ibex_compile::{CompileOptions, compile_file};
use ibex_heap::TypedArrayCell;
use ibex_value::Value;
use ibex_vm::{Vm, VmConfig};
use std::ffi::{CString, c_char, c_void};
use std::io::Write;
use std::path::Path;

unsafe extern "C" {
    fn clock_gettime(id: i32, t: *mut [i64; 2]) -> i32;
    fn dlopen(path: *const c_char, how: i32) -> *mut c_void;
    fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
}
/// Nanoseconds that this thread has had a processor.
fn now() -> f64 {
    let mut t = [0i64; 2];
    unsafe { clock_gettime(if cfg!(target_os = "macos") { 16 } else { 3 }, &mut t) };
    t[0] as f64 * 1e9 + t[1] as f64
}

type Way = Box<dyn Fn(&mut Vm, usize)>;

/// `go(work[name], times)` in the page.
fn js(root: usize, go: usize, name: &str) -> Way {
    let name = name.to_string();
    Box::new(move |vm, times| {
        let (all, go) = (vm.root_at(root), vm.root_at(go));
        let f = ibex_seam::get_plain_prop(vm, all, &name).unwrap();
        if let Err(e) = vm.call_value(go, Value::UNDEFINED, &[f, Value::from_f64(times as f64)]) {
            let v = ibex_seam::get_plain_prop(vm, e, "message").unwrap();
            panic!("{name}: {}", ibex_seam::as_str_cow(vm, v).unwrap());
        }
    })
}

fn array(vm: &Vm, of: Value) -> *mut u8 {
    let ta = unsafe { &*(vm.heap.ptr_to_raw(of.as_ptr().unwrap()) as *const TypedArrayCell) };
    unsafe { vm.heap.ept.resolve_buffer_rw(ta.ept_handle).unwrap().0.add(ta.byte_offset as usize) }
}

fn run(csv: &mut std::fs::File, vm: &mut Vm, what: &str, ways: Vec<(&str, Way)>) {
    let turn = |vm: &mut Vm, k: usize, times: usize| {
        let t = now();
        ways[k].1(vm, times);
        (now() - t) / times as f64
    };
    let times: Vec<usize> = (0..ways.len()).map(|k| {
        turn(vm, k, 3);
        ((300_000.0 / turn(vm, k, 10).max(1.0)) as usize).clamp(2, 100_000)
    }).collect();
    for round in 0..41 {
        for k in 0..ways.len() {
            let k = (k + round) % ways.len();
            let t = turn(vm, k, times[k]);
            writeln!(csv, "{what},{},{round},{},{t:.3}", ways[k].0, times[k]).unwrap();
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut vm = Vm::new(VmConfig { max_heap_bytes: 512 << 20, fuel_budget: u64::MAX, ..VmConfig::default() }).unwrap();
    let mut page = |folder: &str| {                         // each copy of the library has an Ibex page of its own, with data of its own
        let lib = laser_js::load(&format!("{folder}/rows.dylib")).unwrap();
        laser_js::add(&mut vm, "rows", lib).unwrap();
        let code = compile_file(&Path::new(folder).join("race.mjs"), &CompileOptions::default()).unwrap();
        if let Err(e) = vm.run_module(code) {
            panic!("{e}");
        }
        let (all, go) = (vm.get_global("all"), vm.get_global("go"));
        (vm.push_root(all), vm.push_root(go))
    };
    let (a, b) = (page(&args[1]), page(&args[2]));
    let c = CString::new(args[3].as_str()).unwrap();
    let c = unsafe { dlopen(c.as_ptr(), 2) };
    let find = |name: &str| { let n = CString::new(name).unwrap(); let p = unsafe { dlsym(c, n.as_ptr()) }; assert!(!p.is_null(), "{name}"); p };
    let scale: unsafe extern "C" fn(*mut u8, u32, f32) = unsafe { std::mem::transmute(find("plain_scale")) };
    let total: unsafe extern "C" fn(*const u8, *const u8, *const u8, u32) -> f64 = unsafe { std::mem::transmute(find("plain_total")) };
    let careful: unsafe extern "C" fn(*const u8, *const u8, *const u8, u32) -> f64 = unsafe { std::mem::transmute(find("careful_total")) };
    let mut csv = std::fs::File::create(&args[4]).unwrap();
    writeln!(csv, "workload,way,round,calls,ns_per_call").unwrap();
    let laser = |name: &str| js(a.0, a.1, name);
    let again = |name: &str| js(b.0, b.1, name);
    let field = move |vm: &mut Vm, of: &str, name: Option<&str>| {
        let all = vm.root_at(a.0);
        let v = ibex_seam::get_plain_prop(vm, all, of).unwrap();
        let v = match name { Some(n) => ibex_seam::get_plain_prop(vm, v, n).unwrap(), None => v };
        array(vm, v)
    };
    let c_scale: Way = Box::new(move |vm, times| { let p = field(vm, "large", None); for _ in 0..times { unsafe { scale(p, std::hint::black_box(1_000_000), 1.0000001) } } });
    let by_hand = |total: unsafe extern "C" fn(*const u8, *const u8, *const u8, u32) -> f64| -> Way {
        Box::new(move |vm, times| {
            let [p, q, x] = ["price", "qty", "active"].map(|n| field(vm, "c", Some(n)));
            for _ in 0..times { std::hint::black_box(unsafe { total(p, q, x, std::hint::black_box(1000)) }); }
        })
    };
    let copy = "the second copy of Laser";
    let csv = &mut csv;
    run(csv, &mut vm, "a million floats changed in place", vec![("Laser", laser("scale")), (copy, again("scale")), ("C", c_scale)]);
    run(csv, &mut vm, "total of 1000 rows in columns", vec![("Laser", laser("total_c")), (copy, again("total_c")), ("C", by_hand(total)), ("C that looks if the sum fits", by_hand(careful)), ("JavaScript over objects", laser("loop_1000")), ("JavaScript over columns", laser("loop_c"))]);
    run(csv, &mut vm, "the same where the sum may go round", vec![("Laser", laser("wrapped")), (copy, again("wrapped")), ("C", by_hand(total))]);
    run(csv, &mut vm, "total of 10 rows in columns", vec![("Laser", laser("total_c10")), (copy, again("total_c10")), ("JavaScript over objects", laser("loop_10"))]);
    run(csv, &mut vm, "total of 1000 objects", vec![("Laser", laser("total_1000")), (copy, again("total_1000")), ("JavaScript", laser("loop_1000"))]);
    run(csv, &mut vm, "total of 10 objects", vec![("Laser", laser("total_10")), (copy, again("total_10")), ("JavaScript", laser("loop_10"))]);
    run(csv, &mut vm, "total of no objects", vec![("Laser", laser("total_0")), (copy, again("total_0"))]);
    run(csv, &mut vm, "two words", vec![("Laser", laser("two")), (copy, again("two")), ("JavaScript", laser("two_js"))]);
    run(csv, &mut vm, "a method of something held", vec![("Laser", laser("take")), (copy, again("take"))]);
    run(csv, &mut vm, "a text of 40 letters", vec![("Laser", laser("text")), (copy, again("text")), ("JavaScript", laser("text_js"))]);
    run(csv, &mut vm, "100 calls of a function of JavaScript", vec![("Laser", laser("ask")), (copy, again("ask"))]);
    run(csv, &mut vm, "1000 floats as a result", vec![("Laser", laser("squares")), (copy, again("squares")), ("JavaScript", laser("squares_js"))]);
    run(csv, &mut vm, "100 objects as a result", vec![("Laser", laser("made")), (copy, again("made")), ("JavaScript", laser("made_js"))]);
    run(csv, &mut vm, "a fault", vec![("Laser", laser("fault")), (copy, again("fault")), ("JavaScript", laser("fault_js"))]);
    run(csv, &mut vm, "begin and end one", vec![("Laser", laser("held")), (copy, again("held"))]);
}
