//! 10,000 stops in a row leave nothing behind, and the next call works. This is a process of its own, because it counts every block of memory.
mod common;
use common::*;
use ibex_value::Value;
use laser_js::{Way, call, way};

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
/// What `malloc` has given out and nobody has given back. Only a Mac can tell, and only without its nano zone, which counts every place of a page
/// as given out as soon as it uses the page.
fn blocks() -> Blocks {
    let mut b = Blocks::default();
    unsafe { malloc_zone_statistics(std::ptr::null(), &mut b) };
    b
}

fn line(of: &str) -> usize {
    1 + include_str!("../rows.lsrr").lines().position(|l| l.contains(of)).unwrap()
}

#[test]
fn ten_thousand_stops() {
    if std::env::var_os("MallocNanoZone").is_none_or(|x| x != "0") {        // this is read when a process starts, so there has to be another one
        let me = std::env::current_exe().unwrap();
        let done = std::process::Command::new(me).args(["--exact", "ten_thousand_stops", "--nocapture"]).env("MallocNanoZone", "0").output().unwrap();
        print!("{}", String::from_utf8_lossy(&done.stdout).lines().filter(|l| l.contains("10,000")).map(|l| l.to_string() + "\n").collect::<String>());
        return assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    }
    let mut vm = vm();
    let f = |name: &str| library().function(name).unwrap();
    let n = Value::from_f64;
    let rows = page(&mut vm, "list_of_rows", &[50.0]);
    // Where it stops, and what lies about then: a list of 100,000 elements, nothing, 10,000 calls inside of each other, objects read in place, and
    // records written out.
    let turn = |vm: &mut ibex_vm::Vm, k: usize| {
        let list = vm.root_at(rows);
        let (got, want) = match k % 5 {
            0 => (call(vm, f("squares"), &[n(100_000.0), n(100_000.0)]), format!("there is no such element, rows.lsrr:{}", line("xs[last]"))),
            1 => (call(vm, f("divide"), &[n(1.0), n(0.0)]), format!("the result does not fit, rows.lsrr:{}", line("pub fn divide"))),
            2 => (call(vm, f("endless"), &[n(1.0)]), format!("does not end, rows.lsrr:{}", line("return down(n) + 1"))),
            3 => (call(vm, f("pick"), &[list, n(50.0)]), format!("there is no such element, rows.lsrr:{}", line("let r = rows[i]"))),
            _ => (call(vm, f("hash_rows"), &[list, n(3.0), n(51.0)]), format!("there is no such piece, rows.lsrr:{}", line("read some = rows"))),
        };
        assert_eq!(way(), Way { in_place: k % 5 > 2, slow: 0 });
        assert_eq!(said(vm, got), format!("throws Error stopped: {want}"));
        let list = vm.root_at(rows);
        let got = [call(vm, f("squares"), &[n(100.0), n(7.0)]), call(vm, f("count"), &[list]), call(vm, f("deep"), &[list])].map(|x| x.unwrap().as_f64().unwrap());
        assert_eq!(got, [328357.0, 1225.0, 1225.0]);
    };
    (0..500).for_each(|k| turn(&mut vm, k));                // whatever is only made once is there by now
    vm.collect_major().unwrap();
    let before = blocks();
    (0..10_000).for_each(|k| turn(&mut vm, k));
    vm.collect_major().unwrap();
    let after = blocks();
    println!("before 10,000 stops {} blocks with {} bytes, after them {} with {}", before.blocks, before.bytes, after.blocks, after.bytes);
    assert_eq!((after.blocks, after.bytes), (before.blocks, before.bytes));
}

/// A thread of Rust has less stack than the first one of a process, and each has an Ibex of its own.
#[test]
fn stops_on_many_threads() {
    std::thread::scope(|s| {
        for k in 0..6 {
            std::thread::Builder::new().stack_size([1 << 20, 2 << 20, 16 << 20][k % 3]).spawn_scoped(s, move || {
                let mut vm = vm();
                run(&mut vm, r#"
let stops = 0
for (let i = 0; i < 2000; i++) {
  try { i % 2 ? lib.endless(1) : lib.squares(100, 100) } catch (e) { if (e.message.startsWith('stopped: ')) stops++ }
  if (lib.divide(i, 1) !== i) throw new Error('the next call')
}
globalThis.stops = stops
"#);
                assert_eq!(vm.get_global("stops").as_f64(), Some(2000.0));
            }).unwrap();
        }
    });
}
