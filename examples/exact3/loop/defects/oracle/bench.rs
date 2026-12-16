use exact_loop::defects::{Defect, Table, TABLE};
use std::{hint::black_box, path::Path, time::Instant};
include!(env!("BINDINGS"));

fn rust(d: &Defect) -> u32 {
    match d.misshapen() {
        None => 0,
        Some(_) if d.active() => 1,
        Some(_) => 2,
    }
}
fn k(d: &Defect) -> u32 {
    ffi::lo_defects_misshapen(
        d.unit.as_bytes(),
        d.seed.as_bytes(),
        d.expect.as_bytes(),
        d.awaited.as_ref().map_or(u32::MAX, |_| 0),
        d.awaited.as_deref().unwrap_or("").as_bytes(),
    )
    .unwrap()
}
fn bench(rows: &[Defect], f: fn(&Defect) -> u32) -> u128 {
    let now = Instant::now();
    for _ in 0..2000 {
        for d in rows {
            black_box(f(black_box(d)));
        }
    }
    now.elapsed().as_nanos()
}
fn iterations() -> usize {
    if std::env::args().nth(1).as_deref() == Some("smoke") {
        2048
    } else {
        1_000_000
    }
}
fn main() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join(TABLE);
    let table: Table = toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let rows = &table.defect;
    if std::env::args().nth(1).as_deref() == Some("vectors") {
        executions();
        return;
    }
    if std::env::args().nth(1).is_some() {
        compare(rows);
        tables();
        executions();
        return;
    }
    for d in rows {
        assert_eq!(rust(d), k(d));
    }
    println!("pair,calls,rust_ns,k_ns,control_ns,process_maxrss");
    for i in 0..9 {
        let (r, l) = if i % 2 == 0 {
            (bench(rows, rust), bench(rows, k))
        } else {
            let t = bench(rows, k);
            (bench(rows, rust), t)
        };
        let c = bench(rows, rust);
        let mut usage = unsafe { std::mem::zeroed() };
        assert_eq!(unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) }, 0);
        println!("{i},{},{r},{l},{c},{}", rows.len() * 2000, usage.ru_maxrss);
    }
}
