// What `one.py build rows.one --js` made, run on Ibex's own heap, beside the other ways to get at the same objects.
//     cargo run --release -- FOLDER/rows.dylib
use ibex_compile::{CompileOptions, compile_source};
use ibex_heap::{ArrayCell, CellHeader};
use ibex_seam::serde_bridge::{SerdeLimits, from_js_with_limits};
use ibex_seam::{ArrayView, ContractShape as C, register_record_shape};
use ibex_value::Value;
use ibex_vm::{Vm, VmConfig};
use serde::Deserialize;
use std::ffi::{CString, c_char, c_void};
use std::hint::black_box;
unsafe extern "C" {
    fn clock_gettime(id: i32, t: *mut [i64; 2]) -> i32;
    fn dlopen(p: *const c_char, m: i32) -> *mut c_void;
    fn dlsym(h: *mut c_void, s: *const c_char) -> *mut c_void;
}
const JS: &str = r#"
function make(n) {
  const out = [];
  for (let i = 0; i < n; i++) out.push({ id: i, price: i % 997, qty: i % 13, active: i % 3 !== 0 });
  return out;
}
function total(rows) {
  let sum = 0;
  for (let i = 0; i < rows.length; i++) { const r = rows[i]; if (r.active) sum += r.price * r.qty; }
  return sum;
}
function count(rows) {
  let sum = 0;
  for (let i = 0; i < rows.length; i++) { const r = rows[i]; if (r.active) sum += r.qty; }
  return sum;
}
function spoil(how) {
  const rows = make(40), r = rows[25];
  if (how === 0) r.qty = 1.5;
  if (how === 1) r.qty = -1;
  if (how === 2) r.qty = "7";
  if (how === 3) r.active = 1;
  if (how === 4) r.active = undefined;
  if (how === 5) rows[25] = null;
  if (how === 6) rows[25] = 7;
  if (how === 7) rows[25] = [1, 2, 3, true];
  if (how === 8) rows[25] = { qty: 1, price: 2, id: 3, active: true };
  if (how === 9) r.more = 1;
  if (how === 10) delete r.qty;
  if (how === 11) rows[25] = "text";
  if (how === 12) rows[50] = rows[0];
  if (how === 13) r.qty = 4000000000;
  if (how === 14) rows[25] = { id: 3, price: 2, get qty() { return 1; }, active: true };
  return rows;
}
"#;
#[derive(Deserialize)]
struct Row { #[allow(dead_code)] id: u32, price: u32, qty: u32, active: bool }
type Read = unsafe extern "C" fn(*const u32, u32, u32, u32, u32, u32, u32, u32, u32, *mut u64, u32) -> u32;
fn now() -> f64 { let mut t = [0i64; 2]; unsafe { clock_gettime(16, &mut t) }; t[0] as f64 * 1e9 + t[1] as f64 }
fn word(p: *const u8) -> u32 { unsafe { (p as *const u32).read() } }

/// Where the list lies, and the shape and the slots of its first object, looked up at every call.
fn door(vm: &Vm, list: Value, names: &[u32]) -> Option<(u32, u32, u32, [u32; 4])> {
    let arr = unsafe { &*(vm.heap.ptr_to_raw(list.as_ptr()?) as *const ArrayCell) };
    let (n, store) = (arr.header.extra, arr.storage.raw());
    if n == 0 { return Some((0, 0, 0, [0; 4])); }
    let first = word(unsafe { vm.heap.cage_base().add(store as usize + 16) });
    if first & 7 != 0 { return None; }
    let shape = unsafe { *(vm.heap.cage_base().add(first as usize) as *const CellHeader) }.extra;
    if vm.shapes.has_accessor(shape) { return None; }
    let mut slots = [0; 4];
    for (s, &name) in slots.iter_mut().zip(names) { *s = vm.shapes.lookup(shape, name)?.slot; }
    Some((store / 4 + 4, n, shape, slots))
}

fn main() {
    let lib = CString::new(std::env::args().nth(1).expect("the library")).unwrap();
    let lib = unsafe { dlopen(lib.as_ptr(), 2) };
    assert!(!lib.is_null(), "no such library");
    let find = |n: &str| -> Read { let f = unsafe { dlsym(lib, CString::new(n).unwrap().as_ptr()) }; assert!(!f.is_null(), "no {n}"); unsafe { std::mem::transmute(f) } };
    let bytes = 256usize << 20;
    let mut vm = Vm::new(VmConfig { max_heap_bytes: bytes, fuel_budget: u64::MAX, ..VmConfig::default() }).unwrap();
    vm.run_module(compile_source(JS, &CompileOptions::default()).unwrap()).unwrap();
    let row = register_record_shape(&mut vm, &[("id", C::Number), ("price", C::Number), ("qty", C::Number), ("active", C::Bool)].map(|(n, s)| (n.to_string(), s)));
    let names: Vec<u32> = row.fields.iter().map(|f| f.0).collect();
    let limits = SerdeLimits { max_nodes: 10_000_000, max_bytes: 1 << 30, ..SerdeLimits::default() };
    let mut root = |name: &str| { let v = vm.get_global(name); vm.push_root(v) };
    let (make, spoil, js) = (root("make"), root("spoil"), [root("total"), root("count")]);
    let lent = [find("total"), find("count")];
    let read = |vm: &Vm, list: Value, k: usize| -> Result<u64, u32> {
        let Some((at, n, shape, s)) = door(vm, list, &names) else { return Err(65536) };
        let mut out = 0u64;
        match unsafe { lent[k](vm.heap.cage_base() as *const u32, (bytes / 4) as u32, at, n, shape, s[0], s[1], s[2], s[3], &mut out, 1) } { 0 => Ok(out), code => Err(code) }
    };
    print!("lists that are not what the type says:");
    for how in 0..15 {
        let f = vm.root_at(spoil);
        let list = vm.call_value(f, Value::UNDEFINED, &[Value::from_f64(how as f64)]).unwrap();
        let got = read(&vm, list, 0);
        print!(" {how}:{}", if got.is_err() { "refused" } else { "READ" });
    }
    println!();
    for (k, name) in ["total", "count"].iter().enumerate() { for n in [0usize, 10, 1000, 20_000] {
        let f = vm.root_at(make);
        let list = vm.call_value(f, Value::UNDEFINED, &[Value::from_f64(n as f64)]).unwrap();
        let keep = vm.push_root(list);
        let truth = { let (f, l) = (vm.root_at(js[k]), vm.root_at(keep)); vm.call_value(f, Value::UNDEFINED, &[l]).unwrap().as_f64().unwrap() as u64 };
        let reps = (200_000 / n.max(1)).clamp(4, 20_000);
        let mut time: Vec<(&str, Vec<f64>)> = ["TypeScript, interpreted", "copied by serde, then Rust", "Ibex's RecordView", "read in place, from the one source", "  the same again"].map(|s| (s, vec![])).into();
        for round in 0..41 { for v in 0..5 { let v = (v + round) % 5; let mut got = 0u64; let t = now();
            for _ in 0..reps { got = match v {
                0 => { let (f, l) = (vm.root_at(js[k]), vm.root_at(keep)); vm.call_value(f, Value::UNDEFINED, &[l]).unwrap().as_f64().unwrap() as u64 }
                1 => { let r: Vec<Row> = from_js_with_limits(&vm, vm.root_at(keep), limits).unwrap(); r.iter().filter(|r| r.active).map(|r| if k == 0 { r.price as u64 * r.qty as u64 } else { r.qty as u64 }).sum() }
                2 => { let mut s = 0.0; for r in ArrayView::new(&vm, vm.root_at(keep)).unwrap().iter_records(&row) { let r = r.unwrap(); if r.get_bool(3).unwrap() { s += if k == 0 { r.get_f64(1).unwrap() * r.get_f64(2).unwrap() } else { r.get_f64(2).unwrap() }; } } s as u64 }
                _ => read(&vm, vm.root_at(keep), k).unwrap(),
            }; black_box(got); }
            let t = (now() - t) / (reps * n.max(1)) as f64; assert_eq!(got, truth, "{name} {n} {v}"); time[v].1.push(t);
        } }
        println!("\n{name}, {n} objects: ns per object, median and quartiles of 41 interleaved rounds");
        let base = { time[1].1.clone() };
        for (what, t) in time.iter_mut() {
            let mut ratio: Vec<f64> = base.iter().zip(t.iter()).map(|(b, x)| b / x).collect();
            t.sort_by(f64::total_cmp); ratio.sort_by(f64::total_cmp);
            println!("  {what:<36} {:>8.2} [{:.2}, {:.2}]   copying takes {:>5.1} times as long [{:.1}, {:.1}]", t[20], t[10], t[30], ratio[20], ratio[10], ratio[30]);
        }
        vm.pop_roots(keep);
    } }
}
