#![allow(dead_code)]
use std::cell::Cell;

thread_local! { static TRACE: Cell<u64> = const { Cell::new(0) }; }
fn hit(id: u64) {
    TRACE.with(|trace| trace.set(trace.get() * 16 + id));
}

struct Table(u64, bool);
impl Table {
    fn is_empty(&self) -> bool { hit(self.0); !self.1 }
}
struct Counts(u32);
impl Counts {
    fn contains_key(&self, name: &str) -> bool {
        match name {
            "opcode.Send" => { hit(3); self.0 & 4 != 0 }
            "resource.exactViewport" => { hit(4); self.0 & 8 != 0 }
            _ => panic!("unexpected key {name}"),
        }
    }
}
struct View { package: usize }
struct Plan {
    resources: Table,
    fetches: Table,
    views: Vec<View>,
    names: [&'static str; 4],
}
impl Plan {
    fn str(&self, id: usize) -> &str { hit(5 + id as u64); self.names[id] }
}
mod exact_plan { pub(crate) use super::Plan; }
mod exact_core_plan { pub(crate) use super::Counts; }

// PROBE

fn main() {
    for bits in 0..32 {
        for (row, names) in [
            ["", "local", "LOCAL/", "xlocal/a"],
            ["local/", "local/b", "", "é"],
            ["local", "local/λ", "local/z", "local/X"],
            ["local.", "localx", "local/\0", "local/"],
            ["λ", "local:", "local／abc", "local/app"],
        ].into_iter().enumerate() {
            for len in 0..=4 {
                let plan = Plan {
                    resources: Table(1, bits & 1 != 0),
                    fetches: Table(2, bits & 2 != 0),
                    views: (0..len).map(|package| View { package }).collect(),
                    names,
                };
                let counts = Counts(bits);
                for optional in [None, Some(&plan)] {
                    TRACE.with(|trace| trace.set(0));
                    let result = ce_usage(bits & 16 != 0, optional, &counts);
                    println!("[{bits},{row},{len},{},{},{}]", optional.is_none() as u8,
                        result as u8, TRACE.with(Cell::get));
                }
            }
        }
    }
}
