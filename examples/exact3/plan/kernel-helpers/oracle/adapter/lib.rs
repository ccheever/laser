#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("OUT_DIR"), "/kh.rs"));
}
#[link(name = "kh", kind = "static")]
unsafe extern "C" {}
pub mod activation;
pub mod bridge;
pub mod decorations;
pub mod design;
mod edit;
mod frames;
pub mod head;
mod pack;
pub mod uses;
mod views;

use exact_plan::{NodesId, Plan};

pub fn bound_prop(p: &Plan, id: exact_kernel_style::PropId) -> bool {
    k::kh_bound_prop(&pack::plan(p, &[]), id as u32).unwrap()
}
pub fn wakelock_bound(p: &Plan) -> bool {
    k::kh_wakelock_bound(&pack::plan(p, &[])).unwrap()
}
pub fn panel_sites(p: &Plan) -> Vec<NodesId> {
    let mut ids = vec![0; p.nodes.len()];
    let n = k::kh_panel_sites(&pack::plan(p, &[]), &mut ids).unwrap();
    ids[..n as usize].iter().copied().map(NodesId).collect()
}
// A K slice length is a u32: a buffer K asks to grow doubles up to
// u32::MAX entries, and a walk that needs more stops here.
fn grow<T: Copy + Default>(v: &mut Vec<T>) {
    let n = v.len().saturating_mul(2).max(1).min(u32::MAX as usize);
    assert!(n > v.len(), "K scratch would pass u32::MAX entries");
    v.resize(n, T::default());
}
fn room(n: usize) -> usize {
    n.min(u32::MAX as usize)
}
// Rust's tuple arithmetic follows overflow-checks, not debug-assertions:
// it panics where they are on and wraps where they are off. K reports the
// overflow with the wrapped value; overflow here in the same way.
fn overflowed() {
    let _ = std::hint::black_box(u32::MAX) * std::hint::black_box(2);
}
fn scratch(s: &[u8]) -> (Vec<u32>, Vec<u8>) {
    (vec![0; 12 * (s.len() + 2)], vec![0; s.len()])
}
fn text(mut bytes: Vec<u8>, n: u32) -> String {
    assert!(n as usize <= bytes.len());
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}
struct Read<'a>(&'a [u8]);
impl Read<'_> {
    fn word(&mut self) -> u32 {
        u32::from_le_bytes(self.0.split_off(..4).unwrap().try_into().unwrap())
    }
    fn string(&mut self) -> String {
        let n = self.word();
        String::from_utf8(self.0.split_off(..n as usize).unwrap().to_vec()).unwrap()
    }
}

#[allow(dead_code)]
mod analysis;
fn put(b: &mut Vec<u8>, s: &str) {
    b.extend(pack::word(s.len()).to_le_bytes());
    b.extend(s.as_bytes());
}
