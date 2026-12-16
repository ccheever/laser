// Each fixture supplies the facts consumed by the original source, and
// observes the returned values or provider calls. See reference.py.
#![allow(dead_code, unused_imports, private_interfaces)]
type Counts = std::collections::BTreeMap<&'static str, usize>;
macro_rules! check {
 ($counts:ident,$entry:ident($($arg:expr),*),$want:expr $(,)?)=>{{
   let expected=$want;
   let actual=crate::ffi::$entry($($arg),*).unwrap();
   let n=$counts.entry(stringify!($entry)).or_insert(0);
   assert_eq!(actual,expected,"{} case {}",stringify!($entry),n);
   *n+=1;
 }}
}
fn bits(mask: u32) -> [bool; 10] {
    std::array::from_fn(|i| mask & (1 << i) != 0)
}
#[path = "decision/graph.rs"]
mod graph;
#[path = "decision/head.rs"]
mod head;
#[path = "decision/probe.rs"]
mod probe;
#[path = "decision/settle.rs"]
mod settle;
#[path = "decision/static_page.rs"]
mod static_page;
pub fn batch(i: usize) {
    settle::batch(i);
}
pub fn run() -> Counts {
    let mut c = Counts::new();
    for f in [
        head::exercise,
        static_page::exercise,
        graph::exercise,
        probe::exercise,
        settle::exercise,
    ] {
        f(&mut c);
    }
    c
}
