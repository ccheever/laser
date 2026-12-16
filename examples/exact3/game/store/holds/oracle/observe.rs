#![allow(dead_code, unused_imports, unused_macros)]
include!(env!("STORE_TOOLS"));
#[path = "harvest.rs"]
mod harvest;

pub fn observe() {
    for mask in 0..32_u32 {
        let mut s = store(512, 3);
        let e = s.at(1).unwrap();
        let snapshot = s.capture();
        s.work().reset();
        let mut row = s.require_mut::<Place>(e);
        let mut reads = 0;
        let mut writes = 0;
        for i in 0..5 {
            let val = if (mask >> i) & 1 != 0 { i + 2 } else { row.0 };
            writes += u32::from(row.set_if_neq(Place(val)));
            reads = reads * 8 + row.0;
        }
        drop(row);
        let c = s.work().counters();
        let again = s.require_mut::<Place>(e).0;
        println!(
            "guardops,{mask},{reads},{writes},{},{},{again}",
            c.pages_copied(),
            c.rows_written()
        );
        drop(snapshot);
    }
    harvest::presence();
}
