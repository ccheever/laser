//! What a call costs. `../../README.md` has the workloads and the rule, and they were there before this ran.
//!
//!     cargo run --release --offline --example clock -- LIBRARY THE_SAME_AGAIN OUT.csv
use ibex_compile::{CompileOptions, compile_source};
use ibex_seam::serde_bridge::{SerdeLimits, from_js_with_limits};
use ibex_seam::{ArrayView, ContractShape as C, register_record_shape};
use ibex_value::Value;
use ibex_vm::{Vm, VmConfig};
use laser_js::{Function, call, call_slowly, way};
use serde::Deserialize;
use std::hint::black_box;
use std::io::Write;

unsafe extern "C" {
    fn clock_gettime(id: i32, t: *mut [i64; 2]) -> i32;
}
/// Nanoseconds that this thread has had a processor.
fn now() -> f64 {
    let mut t = [0i64; 2];
    unsafe { clock_gettime(if cfg!(target_os = "macos") { 16 } else { 3 }, &mut t) };
    t[0] as f64 * 1e9 + t[1] as f64
}

const JS: &str = r#"
function rows(n) { const out = []; for (let i = 0; i < n; i++) out.push({ id: i, price: i % 997, qty: i % 13, active: i % 3 !== 0 }); return out }
function last_is_odd(n) { const out = rows(n), r = out[n - 1]; out[n - 1] = { active: r.active, id: r.id, price: r.price, qty: r.qty }; return out }
function more(n) { const out = []; for (let i = 0; i < n; i++) out.push({ id: i, price: i % 997, qty: i % 13, active: i % 3 !== 0, note: {} }); return out }
function odd_more(n) { const out = rows(n); return out.map(r => ({ ...r, note: new Uint8Array(1) })) }
function moneys(n) { const out = []; for (let i = 0; i < n; i++) out.push({ at: i + 0.5, rate: i % 7 / 4, kind: i % 200, step: i % 300 - 150, low: i % 100 - 50, high: i % 5000, left: i - 500, on: i % 3 !== 0 }); return out }
function floats(n) { return new Float64Array(n).map((_, i) => i + 0.5) }
function none() { return 0 }
function js_total(rows) { let sum = 0; for (let i = 0; i < rows.length; i++) { const r = rows[i]; if (r.active) sum += r.price * r.qty } return sum }
function js_count(rows) { let sum = 0; for (let i = 0; i < rows.length; i++) { const r = rows[i]; if (r.active) sum += r.qty } return sum }
function page_js(f, xs, times) { let x; for (let i = 0; i < times; i++) x = f(xs); return x }
"#;

#[derive(Deserialize)]
struct Row {
    #[allow(dead_code)]
    id: u32,
    price: u32,
    qty: u32,
    active: bool,
}
#[derive(Deserialize)]
struct Money {
    at: f64,
    rate: f32,
    kind: u8,
    step: i16,
    low: i8,
    high: u16,
    left: i32,
    on: bool,
}
const LIMITS: SerdeLimits = SerdeLimits { max_depth: 64, max_nodes: 10_000_000, max_bytes: 1 << 30 };

/// A way to get an answer: it does a call so many times, and gives the last answer.
type Go<'a> = Box<dyn Fn(&mut Vm, Value, usize) -> f64 + 'a>;

fn again(times: usize, mut f: impl FnMut() -> f64) -> f64 {
    let mut x = 0.0;
    for _ in 0..times {
        x = black_box(f());
    }
    x
}

struct Clock {
    csv: std::fs::File,
    vm: Vm,
}

impl Clock {
    /// One workload: the list that a function of the page makes, and the ways, the first of which all ratios are about.
    fn run(&mut self, what: &str, make: &str, n: usize, per: usize, ways: Vec<(&str, Go)>) {
        let vm = &mut self.vm;
        let f = vm.get_global(make);
        let list = vm.call_value(f, Value::UNDEFINED, &[Value::from_f64(n as f64)]).unwrap();
        let root = vm.push_root(list);
        let truth = { let v = vm.root_at(root); ways[0].1(vm, v, 1) };
        let turn = |vm: &mut Vm, k: usize, times: usize| {
            let v = vm.root_at(root);
            let t = now();
            let got = ways[k].1(vm, v, times);
            let t = now() - t;
            assert_eq!(got.to_bits(), truth.to_bits(), "{what}: {}", ways[k].0);
            t / times as f64
        };
        let times: Vec<usize> = (0..ways.len()).map(|k| {
            turn(vm, k, 20);
            ((100_000.0 / turn(vm, k, 50).max(1.0)) as usize).clamp(1, 100_000)
        }).collect();
        let mut all = vec![vec![0.0; 41]; ways.len()];
        for round in 0..41 {
            for k in 0..ways.len() {
                let k = (k + round) % ways.len();
                all[k][round] = turn(vm, k, times[k]);
            }
        }
        for (k, w) in ways.iter().enumerate() {
            for (round, t) in all[k].iter().enumerate() {
                writeln!(self.csv, "{what},{n},{},{round},{},{t:.3}", w.0, times[k]).unwrap();
            }
        }
        println!("\n{what}: ns for {}, and how much of the others that is", if per == 1 { "a call" } else { "an object" });
        for (k, w) in ways.iter().enumerate() {
            let (m, _, _) = middle(all[k].iter().map(|t| t / per as f64));
            let (r, low, high) = middle((0..41).map(|i| all[0][i] / all[k][i]));
            println!("  {:<40} {m:>10.2}   {r:.3} [{low:.3}, {high:.3}]", w.0);
        }
        vm.pop_roots(root);
    }
}

/// The median, and between which two the true one is in 97 of 100 cases.
fn middle(x: impl Iterator<Item = f64>) -> (f64, f64, f64) {
    let mut x: Vec<f64> = x.collect();
    x.sort_by(f64::total_cmp);
    (x[20], x[13], x[27])
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let libs = [&args[1], &args[2]].map(|p| laser_js::load(p).unwrap());
    let mut vm = Vm::new(VmConfig { max_heap_bytes: 256 << 20, fuel_budget: u64::MAX, ..VmConfig::default() }).unwrap();
    vm.run_module(compile_source(JS, &CompileOptions::default()).unwrap()).unwrap();
    let lib = laser_js::install(&mut vm, libs[0]).unwrap();
    vm.set_global("lib", lib).unwrap();
    let row = register_record_shape(&mut vm, &[("id", C::Number), ("price", C::Number), ("qty", C::Number), ("active", C::Bool)].map(|(n, s)| (n.to_string(), s)));
    let mut c = Clock { csv: std::fs::File::create(&args[3]).unwrap(), vm };
    writeln!(c.csv, "workload,n,way,round,calls,ns_per_call").unwrap();

    let num = |r: Result<Value, Value>| r.unwrap().as_f64().unwrap();
    let laser = |copy: usize, name: &str| -> Go {
        let f: &'static Function = libs[copy].function(name).unwrap();
        Box::new(move |vm, v, times| again(times, || num(call(vm, f, &[black_box(v)]))))
    };
    let slowly = |name: &str| -> Go {
        let f: &'static Function = libs[0].function(name).unwrap();
        Box::new(move |vm, v, times| again(times, || num(call_slowly(vm, f, &[black_box(v)]))))
    };
    let copying = |k: usize| -> Go {
        Box::new(move |vm, v, times| again(times, || {
            let rows: Vec<Row> = from_js_with_limits(vm, black_box(v), LIMITS).unwrap();
            let sum: u64 = rows.iter().filter(|r| r.active).map(|r| if k == 0 { r.price as u64 * r.qty as u64 } else { r.qty as u64 }).sum();
            num(Ok(Value::from_f64(sum as f64)))
        }))
    };
    let view = |k: usize| -> Go {
        let row = &row;
        Box::new(move |vm, v, times| again(times, || {
            let mut sum = 0.0;
            for r in ArrayView::new(vm, black_box(v)).unwrap().iter_records(row) {
                let r = r.unwrap();
                if r.get_bool(3).unwrap() {
                    sum += if k == 0 { r.get_f64(1).unwrap() * r.get_f64(2).unwrap() } else { r.get_f64(2).unwrap() };
                }
            }
            num(Ok(Value::from_f64(sum)))
        }))
    };
    // The same function from a loop in JavaScript.
    let page = |f: &'static str| -> Go {
        Box::new(move |vm, v, times| {
            let run = vm.get_global("page_js");
            let f = match f.strip_prefix("lib.") {
                Some(f) => { let lib = vm.get_global("lib"); ibex_seam::get_plain_prop(vm, lib, f).unwrap() }
                None => vm.get_global(f),
            };
            num(vm.call_value(run, Value::UNDEFINED, &[f, v, Value::from_f64(times as f64)]))
        })
    };
    let limits = |k: usize| -> Vec<(&str, Go)> {
        let name = ["total", "count"][k];
        vec![("Laser", laser(0, name)), ("the second copy of Laser", laser(1, name)), ("copying", copying(k)), ("the view", view(k)), ("Laser the slow way", slowly(name)),
            ("Laser from JavaScript", page(["lib.total", "lib.count"][k])), ("JavaScript in Ibex", page(["js_total", "js_count"][k]))]
    };
    for (k, name) in ["total", "count"].iter().enumerate() {
        for n in [1000, 10] {
            c.run(&format!("{name} of {n} objects"), "rows", n, n, limits(k));
        }
    }
    c.run("total of 0 objects", "rows", 0, 1, limits(0));
    c.run("total of 1 object", "rows", 1, 1, limits(0));
    let slow = || vec![("Laser", laser(0, "total")), ("the second copy of Laser", laser(1, "total")), ("copying", copying(0)), ("Laser the slow way", slowly("total"))];
    for n in [1000, 10] {
        c.run(&format!("total of {n} objects and the last is odd"), "last_is_odd", n, n, slow());
        assert_eq!(way().slow, 1);
        c.run(&format!("total of {n} objects with an object in them"), "more", n, n, slow());
        c.run(&format!("total of {n} objects with a typed array in them"), "odd_more", n, n, slow());
        assert_eq!(way().slow, 1);
    }
    // Without a limit.
    let piece = |copy: usize| -> Go {
        let f: &'static Function = libs[copy].function("total_of").unwrap();
        Box::new(move |vm, v, times| again(times, || num(call(vm, f, &[black_box(v), Value::from_f64(0.0), Value::from_f64(1000.0)]))))
    };
    c.run("a piece of 1000 objects", "rows", 1000, 1000, vec![("Laser", piece(0)), ("the second copy of Laser", piece(1)), ("copying", copying(0)), ("the view", view(0))]);
    assert!(way().slow == 0);
    let money: Go = Box::new(|vm, v, times| again(times, || {
        let all: Vec<Money> = from_js_with_limits(vm, black_box(v), LIMITS).unwrap();
        let mut sum = 0.0;
        for m in all.iter().filter(|m| m.on) {
            sum += m.at * m.rate as f64 + m.kind as f64 - m.step as f64 * m.low as f64 + m.high as f64 + m.left as f64;
        }
        num(Ok(Value::from_f64(sum)))
    }));
    c.run("money of 1000 objects with floats", "moneys", 1000, 1000, vec![("Laser", laser(0, "money")), ("the second copy of Laser", laser(1, "money")), ("copying", money), ("Laser the slow way", slowly("money"))]);
    let sum: Go = Box::new(|vm, v, times| again(times, || {
        let p = black_box(v).as_ptr().unwrap();
        let ta = unsafe { &*(vm.heap.ptr_to_raw(p) as *const ibex_heap::TypedArrayCell) };
        let (base, _) = vm.heap.ept.resolve_buffer_ro(ta.ept_handle).unwrap();
        let v = unsafe { std::slice::from_raw_parts(base.add(ta.byte_offset as usize) as *const f64, ta.header.extra as usize) };
        num(Ok(Value::from_f64(v.iter().sum())))
    }));
    c.run("a typed array of 1000 floats", "floats", 1000, 1, vec![("Laser", laser(0, "sum_f64")), ("the second copy of Laser", laser(1, "sum_f64")), ("Rust that knows what it gets", sum)]);
    let two = |copy: usize, name: &str, args: [f64; 2]| -> Go {
        let f: &'static Function = libs[copy].function(name).unwrap();
        Box::new(move |vm, _, times| again(times, || match call(vm, f, &args.map(Value::from_f64)) { Ok(v) => v.as_f64().unwrap() - 3.0, Err(_) => 0.0 }))
    };
    c.run("a call with two words", "none", 0, 1, vec![("Laser", two(0, "divide", [6.0, 2.0])), ("the second copy of Laser", two(1, "divide", [6.0, 2.0])), ("a stop and its error", two(0, "divide", [1.0, 0.0])), ("a word that does not fit and its error", two(0, "divide", [1.5, 1.0]))]);
}
