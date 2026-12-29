//! Does every list give the same answer or the same error, whichever way it goes? Rows 3 and 4 of LLP 0068.001. What the right answer is says
//! `r/tests/js`.
//!
//!     cargo test --offline --features shared --test same                  100,000 lists, and 20,000 more with a collection at every allocation
//!     LISTS=1000 cargo test …                                             fewer
//!     COLLECTING=100000 cargo test …                                      more with a collection at each allocation, which are 20,000 otherwise
mod common;
use common::*;
use ibex_value::Value;
use ibex_vm::Vm;
use laser_js::{Pad, call, call_slowly, way};
use std::sync::atomic::{AtomicU64, Ordering};

fn many(all: u64) -> u64 {
    std::env::var("LISTS").map_or(all, |n| n.parse::<u64>().unwrap().min(all))
}

fn collecting() -> u64 {
    std::env::var("COLLECTING").map_or(many(20_000), |n| n.parse().unwrap())
}
const THREADS: u64 = 6;

fn getters(vm: &mut Vm) -> f64 {
    let f = vm.get_global("ran_so_far");
    vm.call_value(f, Value::UNDEFINED, &[]).unwrap().as_f64().unwrap()
}

/// What each way was taken for, so that a test which looks at one way only is noticed.
#[derive(Default)]
struct Ways {
    in_place: AtomicU64,
    quick: AtomicU64,
    slow: AtomicU64,
    fine: AtomicU64,
    all: AtomicU64,
}
impl Ways {
    fn add(&self, fine: bool) {
        let w = way();
        let n = if w.slow > 0 { &self.slow } else if w.in_place { &self.in_place } else { &self.quick };
        n.fetch_add(1, Ordering::Relaxed);
        self.fine.fetch_add(fine as u64, Ordering::Relaxed);
        self.all.fetch_add(1, Ordering::Relaxed);
    }
    fn share(&self, n: &AtomicU64) -> f64 {
        n.load(Ordering::Relaxed) as f64 / self.all.load(Ordering::Relaxed) as f64
    }
    fn tell(&self, what: &str) {
        let of = |n| 100.0 * self.share(n);
        println!("{what}: {} calls, {:.0}% read in place, {:.0}% written out by the quick pass, {:.0}% the slow way, {:.0}% gave a value", self.all.load(Ordering::Relaxed), of(&self.in_place), of(&self.quick), of(&self.slow), of(&self.fine));
    }
}

/// The same call both ways, as JavaScript makes it and without the quick pass. No getter may run in either.
fn both_ways(vm: &mut Vm, name: &str, roots: &[usize], ways: &Ways, what: &dyn Fn() -> String) -> String {
    let f = library().function(name).unwrap();
    let ran = getters(vm);
    let args: Vec<Value> = roots.iter().map(|r| vm.root_at(*r)).collect();
    let lib = vm.get_global("lib");
    let from_page = ibex_seam::get_plain_prop(vm, lib, name).unwrap();
    let args = if args.is_empty() { args } else { roots.iter().map(|r| vm.root_at(*r)).collect() };
    let got = vm.call_value(from_page, Value::UNDEFINED, &args);
    ways.add(got.is_ok());
    let quick = said(vm, got);
    let args: Vec<Value> = roots.iter().map(|r| vm.root_at(*r)).collect();
    let got = call_slowly(vm, f, &args);
    let slow = said(vm, got);
    assert_eq!(quick, slow, "{name} of {}: first as JavaScript has it, then the slow way", what());
    assert_eq!(getters(vm), ran, "{name} of {} ran a getter", what());
    quick
}

/// With `strict`, there is a collection before each call and at each allocation.
fn strict(vm: &mut Vm, on: bool) {
    vm.heap.gc_stress = on;
    vm.state.gc_stress = on as _;
    if on {
        vm.collect_major().unwrap();
    }
}

fn records(all: u64, first: u64, stress: bool) {
    let ways = Ways::default();
    share(all, THREADS, |from, to| {
        let mut vm = vm();
        for k in from..to {
            let n = first + k;
            let base = vm.push_root(Value::UNDEFINED);
            let one = |vm: &mut Vm, page_of: &str, names: &[(&str, &[f64])]| {
                let list = page(vm, page_of, &[n as f64]);
                for (name, more) in names {
                    let mut roots = vec![list];
                    roots.extend(more.iter().map(|x| vm.push_root(Value::from_f64(*x))));
                    let calm = stress.then(|| both_ways(vm, name, &roots, &Ways::default(), &|| format!("{page_of}({n})")));
                    strict(vm, stress);
                    let collected = vm.heap.minor_gcs + vm.heap.major_gcs;
                    let got = both_ways(vm, name, &roots, &ways, &|| format!("{page_of}({n})"));
                    assert!(!stress || !got.contains(['{', ' ']) || vm.heap.minor_gcs + vm.heap.major_gcs >= collected + 2, "nothing was collected");
                    strict(vm, false);                      // both ways make the value that comes back in the same place, so they would also spoil it alike
                    assert!(calm.is_none_or(|calm| calm == got), "{name} of {page_of}({n}) gives {got} while collecting");
                }
            };
            one(&mut vm, "odd_rows", &[("total", &[]), ("count", &[]), ("pick", &[(n % 9) as f64]), ("best", &[3.0]), ("deep", &[]), ("hash_rows", &[(n % 3) as f64, (n % 7) as f64])]);
            if n % 2 == 0 {
                one(&mut vm, "odd_money", &[("money", &[]), ("hash_money", &[])]);
            }
            if n % 8 == 0 {
                one(&mut vm, "odd_row", &[("some", &[5.0])]);
                one(&mut vm, "odd_outer", &[("outer", &[])]);
                one(&mut vm, "odd_outers", &[("outers", &[])]);
            }
            if n % 4 == 0 {
                let (a, b, c) = (page(&mut vm, "odd_rows", &[n as f64]), page(&mut vm, "odd_rows", &[(n + n % 32) as f64]), page(&mut vm, "odd_money", &[n as f64]));
                let text = page(&mut vm, "odd_numbers", &[n as f64, 0.0]);
                strict(&mut vm, stress);
                both_ways(&mut vm, "same_rows", &[a, b], &ways, &|| format!("two of {n}"));
                both_ways(&mut vm, "both", &[a, c, text], &ways, &|| format!("three of {n}"));
                strict(&mut vm, false);
            }
            vm.pop_roots(base);
        }
    });
    ways.tell(if stress { "records, collecting all the time" } else { "records" });
    assert!(ways.share(&ways.in_place) > 0.15 && ways.share(&ways.quick) > 0.02 && ways.share(&ways.slow) > 0.2 && ways.share(&ways.fine) > 0.3);
}

const NUMBERS: [(&str, &str); 12] = [("sum_u8", "u8"), ("sum_i8", "i8"), ("sum_u16", "u16"), ("sum_i16", "i16"), ("sum_u32", "u32"), ("sum_i32", "i32"), ("sum_f32", "f32"), ("sum_f64", "f64"), ("sum_u64", "u64"), ("sum_i64", "i64"), ("yes", "bool"), ("bytes", "u8")];

/// Lists of numbers and typed arrays. For typed arrays, JavaScript also works out what is right.
fn numbers(all: u64, first: u64, stress: bool) {
    let ways = Ways::default();
    share(all, THREADS, |from, to| {
        let mut vm = vm();
        for n in first + from..first + to {
            let base = vm.push_root(Value::UNDEFINED);
            let (name, kind) = NUMBERS[(n % 12) as usize];
            let kind = vm.alloc_str(kind).unwrap();
            let kind = vm.push_root(Value::from_string(kind));
            let args = [Value::from_f64(n as f64), vm.root_at(kind)];
            let f = vm.get_global("odd_numbers");
            let xs = vm.call_value(f, Value::UNDEFINED, &args).unwrap_or_else(|e| panic!("odd_numbers({n}) {}", said(&mut vm, Err(e))));
            let xs = vm.push_root(xs);
            let named = vm.alloc_str(name).unwrap();
            let named = vm.push_root(Value::from_string(named));
            let sum = |vm: &mut Vm| {
                let (f, args) = (vm.get_global("should_sum"), [vm.root_at(xs)]);
                let sum = vm.call_value(f, Value::UNDEFINED, &args);
                said(vm, sum)
            };
            let want = sum(&mut vm);                        // before the call, because a call that changes the elements must not get away with it
            strict(&mut vm, stress);
            let got = both_ways(&mut vm, name, &[xs], &ways, &|| format!("odd_numbers({n})"));
            strict(&mut vm, false);
            assert_eq!(sum(&mut vm), want, "{name} of odd_numbers({n}) has changed the elements");
            let (f, args) = (vm.get_global("is_right"), [vm.root_at(named), vm.root_at(xs)]);
            if vm.call_value(f, Value::UNDEFINED, &args).unwrap() == Value::TRUE {
                let (f, args) = (vm.get_global("is_gone"), [vm.root_at(xs)]);
                let gone = vm.call_value(f, Value::UNDEFINED, &args).unwrap() == Value::TRUE;
                assert_eq!(gone, got.contains("the memory of this typed array is gone"), "{name} of odd_numbers({n}) gives {got}");
                if gone {
                    vm.pop_roots(base);
                    continue;
                }
                assert!(got == want || got.starts_with("throws Error stopped: the result does not fit"), "{name} of odd_numbers({n}) gives {got}, and JavaScript says {want}");
            }
            vm.pop_roots(base);
        }
    });
    ways.tell(if stress { "numbers, collecting all the time" } else { "numbers" });
    assert!(ways.share(&ways.quick) > 0.4 && ways.share(&ways.slow) > 0.2 && ways.share(&ways.fine) > 0.4);
}

#[test]
fn records_the_same_both_ways() {
    records(many(100_000), 0, false);
}
#[test]
fn records_the_same_while_collecting() {
    records(collecting(), 1 << 32, true);
}
#[test]
fn numbers_the_same_both_ways() {
    numbers(many(100_000), 0, false);
}
#[test]
fn numbers_the_same_while_collecting() {
    numbers(collecting(), 1 << 32, true);
}

const WORDS: [&str; 11] = ["w8", "w16", "w32", "w64", "s8", "s16", "s32", "s64", "whole", "half", "flag"];

#[test]
fn words() {
    let (mut vm, ways) = (vm(), Ways::default());
    for n in 0..many(100_000) {
        let x = page(&mut vm, "odd_word", &[n as f64]);
        let (f, was) = (WORDS[(n % 11) as usize], vm.root_at(x));
        let got = both_ways(&mut vm, f, &[x], &ways, &|| format!("odd_word({n})"));
        if !got.starts_with("throws") && f != "flag" {      // what goes in comes back, and an f32 is rounded
            let was = if f == "half" { Value::from_f64(was.as_f64().unwrap() as f32 as f64) } else { was };
            assert_eq!(got, said(&mut vm, Ok(was)), "{f} of odd_word({n})");
        }
        vm.pop_roots(x);
    }
    ways.tell("words");
}

/// Things that random lists do not say clearly enough.
#[test]
fn by_name() {
    let mut vm = vm();
    run(&mut vm, r#"
const row = (id, price, qty, active) => ({ id, price, qty, active })
const wrong = []
function is(got, want) { const a = JSON.stringify(got, (k, v) => typeof v === 'bigint' ? `${v}n` : v), b = JSON.stringify(want); if (a !== b) wrong.push(`${a} and not ${b}`) }
function throws(f, kind, text) { try { f() } catch (e) { return is([e instanceof Error, e.name, e.message], [true, kind, text]) } wrong.push(`nothing is thrown, and not ${text}`) }
is(lib.total([row(1, 2, 3, true), row(4, 5, 6, false), row(7, 8, 9, true)]), 78)
is(lib.total([]), 0)
is(lib.pick([row(1, 2, 3, true)], 0), { id: 1, price: 2, qty: 3, active: true })
is(lib.pick([row(4294967295, 268435456, 3000000000, false)], 0), { id: 4294967295, price: 268435456, qty: 3000000000, active: false })
is(lib.some(row(1, 2, 3, true), 4), { id: 1, price: 6, qty: 3, active: false })
is(lib.outer({ id: 18446744073709551614n, inner: { a: 1, b: 2 }, x: 0, back: -5n }), { id: '18446744073709551615n', inner: { a: 2, b: 1 }, x: null, back: '5n' })
is(lib.w64(9007199254740993n), '9007199254740993n')
is(lib.s64(-9223372036854775808n), '-9223372036854775808n')
is([lib.nothing(), lib.nothing(1, 2)], [null, null])
is(lib.sum_u8('abc'), '294n')
is(lib.sum_u8('é'), '364n')
is(lib.bytes('é') === lib.bytes(new Uint8Array([0xc3, 0xa9])), true)
is(lib.sum_f64([0.5, 1.25]), 1.75)
is(lib.sum_u64([1n, 2n]), '3n')
is(lib.may_fail(3), 3)
throws(() => lib.may_fail(0), 'Fault', 'Missing')
is(lib.half(0.1), 0.10000000149011612)
is(lib.total([{ id: 1, price: 2, qty: 3, active: true, get more() { throw new Error('nobody asked for this') } }]), 6)
throws(() => lib.total(), 'TypeError', 'total: rows: expected an array of Row, or columns of Row, found undefined')
throws(() => lib.total([row(1, 2, 3, 1)]), 'TypeError', 'total: rows[0].active: expected true or false, found 1')
throws(() => lib.total([row(1, 2, 3, true), { id: 1, price: 2, active: true }]), 'TypeError', 'total: rows[1].qty: expected a whole number from 0 to 4294967295, found undefined')
throws(() => lib.total([{ id: 1, price: 2, get qty() { return 3 }, active: true }]), 'TypeError', 'total: rows[0].qty: this is worked out by a getter, and none runs in Ibex. { ...it } has what it gives')
throws(() => lib.w8(256), 'TypeError', 'w8: x: expected a whole number from 0 to 255, found 256')
throws(() => lib.w32(-0), 'TypeError', 'w32: x: expected a whole number from 0 to 4294967295, found -0')
throws(() => lib.w64(5), 'TypeError', 'w64: x: expected a bigint from 0 to 2n ** 64n - 1n, found 5')
throws(() => lib.w64(-1n), 'TypeError', 'w64: x: expected a bigint from 0 to 2n ** 64n - 1n, found -1n')
throws(() => lib.sum_u8(new Int8Array(1)), 'TypeError', 'sum_u8: xs: expected an array of whole numbers, or a Uint8Array or a string, found Int8Array')
throws(() => lib.divide(1, 0), 'Error', 'stopped: the result does not fit, rows.lsrr:' + LINE)
throws(() => new lib.divide(1, 1), 'TypeError', 'value is not a constructor')
globalThis.wrong_things = wrong.join('\n')
"#.replace("LINE", &format!("{}", 1 + include_str!("../rows.lsrr").lines().position(|l| l.starts_with("pub fn divide")).unwrap())).as_str());
    let wrong = vm.get_global("wrong_things");
    assert_eq!(said(&mut vm, Ok(wrong)), "");
}

/// A typed array whose memory somebody has taken has the length 0, and a loop over it throws. So it is refused, and not taken for an empty list.
/// This has an Ibex of its own: after a `transfer`, Ibex now and then takes the memory of another buffer too.
#[test]
fn memory_that_is_gone() {
    let mut vm = vm();
    run(&mut vm, r#"
let refused = 0
for (const [kind, T] of Object.entries(all_kinds())) {
  const t = new T(5), part = t.subarray(1, 3), text = 'the memory of this typed array is gone, or shorter than it was'
  const shorter = new ArrayBuffer(40, { maxByteLength: 80 }), end = new T(shorter, 8, 1)
  t.buffer.transfer()
  shorter.resize(8)
  for (const x of [t, part, end]) try { lib['sum_' + kind](x) } catch (e) { if (e instanceof TypeError && e.message === `sum_${kind}: xs: ${text}`) refused++ }
}
globalThis.refused = refused
"#);
    assert_eq!(vm.get_global("refused").as_f64(), Some(30.0));
}

/// The answers do not show whether something was copied, so this asks. What somebody else may change or shorten while a call runs is copied, and
/// what lies there as the library wants it is lent. The usual things go the quick way, because the slow way would also give the right answer.
#[test]
fn which_way() {
    let mut vm = vm();
    run(&mut vm, r#"
const rows = list_of_rows(20), big = list_of_rows(20).map(r => ({ ...r, id: r.id + 3000000000 }))
globalThis.lists = [
  new Float64Array(9), new Float64Array(new ArrayBuffer(80), 8, 9), [1.5, 2.5], [1, 2, 3], [1, 2.5, 3], [],
  new Float64Array(new ArrayBuffer(72, { maxByteLength: 80 })), new Float64Array(new SharedArrayBuffer(72)), new Float32Array(9), [1, , 3],
  rows, big, [], rows.map(r => ({ ...r, note: 'x', more: 1.5 })),
  rows.map(r => ({ ...r, note: { a: [1, 'x', { b: null }], c: [0.5] } })), rows.map((r, i) => i === 19 ? { active: true, ...r } : r), rows.map(r => ({ ...r, note: new Uint8Array(1) })),
  rows.map(r => ({ ...r, note: [[[[[[[[[1]]]]]]]]] })), rows.map(r => { const o = { ...r }; for (let i = 0; i < 40; i++) o['x' + i] = i; return o }),
]
"#);
    let lists = vm.get_global("lists").as_ptr().unwrap();
    let ways: Vec<String> = (0..19).map(|i| {
        let xs = ibex_vm::array::array_get(&vm, lists, i);
        let name = if i < 10 { "sum_f64" } else { "count" };
        let _ = call(&mut vm, library().function(name).unwrap(), &[xs]);
        let w = way();
        if w.slow > 0 { "slow" } else if w.in_place { "in place" } else { "quick" }.to_string()
    }).collect();
    assert_eq!(ways[..6], ["quick"; 6]);
    assert_eq!(ways[6..10], ["slow"; 4]);
    assert_eq!(ways[10..15], ["in place"; 5]);
    assert_eq!(ways[15..18], ["slow", "in place", "in place"]);
    println!("objects with 44 fields go: {}", ways[18]);
    // What may change is changed where it is.
    run(&mut vm, "globalThis.edited = [new Float32Array(new ArrayBuffer(40), 4, 9).fill(2), 1.5]");
    let edited = vm.get_global("edited").as_ptr().unwrap();
    let args = [0, 1].map(|i| ibex_vm::array::array_get(&vm, edited, i));
    call(&mut vm, library().function("scale").unwrap(), &args).unwrap();
    assert_eq!(way().slow, 0);
    run(&mut vm, "if (edited[0].join() !== '3,3,3,3,3,3,3,3,3') throw new Error(edited[0].join())");
    // Only the host can make memory that nobody may write to.
    let bytes: std::sync::Arc<[u8]> = std::sync::Arc::from(vec![7u8; 36]);
    let fixed = ibex_vm::typed_array::alloc_shared_array_buffer(&mut vm, bytes.clone()).unwrap();
    let fixed = Value::from_object(ibex_vm::typed_array::alloc_typed_array_view(&mut vm, ibex_heap::TypedArrayKind::Float32, fixed, 0, 9).unwrap());
    let e = call(&mut vm, library().function("scale").unwrap(), &[fixed, Value::from_f64(1.5)]).unwrap_err();
    vm.set_global("e", e).unwrap();
    run(&mut vm, "if (e.message !== 'scale: xs: this memory can only be read') throw e");
    assert!(bytes.iter().all(|b| *b == 7));
    // The memory of a typed array is handed over itself, and that of a resizable one is not.
    let (mut pad, k) = (Pad::default(), library().function("sum_f64").unwrap().takes[0].kind);
    let own = |vm: &Vm, i: usize| {
        let ta = ibex_vm::array::array_get(vm, lists, i).as_ptr().unwrap();
        let ta = unsafe { &*(vm.heap.ptr_to_raw(ta) as *const ibex_heap::TypedArrayCell) };
        vm.heap.ept.resolve_buffer_ro(ta.ept_handle).unwrap().0 as u64 + ta.byte_offset as u64
    };
    for i in 0..2 {
        let xs = ibex_vm::array::array_get(&vm, lists, i);
        let a = laser_js::quick::take(&vm, xs, k, &mut Default::default(), &mut Default::default(), &mut pad).unwrap();
        assert_eq!((a.v, a.n), (own(&vm, i), 9));
    }
    let xs = ibex_vm::array::array_get(&vm, lists, 6);
    let mut room = laser_js::read::Room::default();
    assert_ne!(laser_js::read::Reader::new(&vm, &mut room).take(xs, k, false).unwrap().v, own(&vm, 6));
}
#[test]
fn called_from_rust() {
    let mut vm = vm();
    let f = library().function("divide").unwrap();
    assert_eq!(call(&mut vm, f, &[Value::from_f64(7.0), Value::from_f64(2.0)]), Ok(Value::from_f64(3.0)));
}
