pub mod facts;
pub mod k {
    include!(concat!(env!("OUT_DIR"), "/query.rs"));
}
use exact_plan::{NodesRow, Plan};
use facts::Facts;
pub use facts::{key, NONE};

pub fn word(s: &str) -> u32 {
    k::cp_sites_word(s.as_bytes()).unwrap()
}

pub fn plan(p: &Plan, op: u32) -> u32 {
    Facts::new(p, None, &[], &[], None, false).scalar(op, 0, 0, 0)
}

pub fn row(p: &Plan, n: &NodesRow, op: u32, a: u32, b: u32) -> u32 {
    Facts::new(p, Some(*n), &[], &[], None, op == 26).scalar(op, p.nodes.len() as u32, a, b)
}
impl Facts<'_> {
    pub fn scalar(&self, op: u32, id: u32, a: u32, b: u32) -> u32 {
        let mut dst = [0];
        let rc = k::cp_sites_query(&self.data, self.code, op, id, a, b, &mut dst).unwrap();
        assert_eq!(rc, 0, "sites op {op} node {id}");
        dst[0]
    }
    pub fn run(&self, op: u32, id: u32, a: u32, b: u32, cap: usize) -> Vec<u32> {
        let mut dst = vec![0; cap.max(1)];
        loop {
            let rc = k::cp_sites_query(&self.data, self.code, op, id, a, b, &mut dst).unwrap();
            match rc {
                0 => return dst,
                2 => dst.resize(dst.len() * 2, 0),
                other => panic!("op {op} id {id} status {other}"),
            }
        }
    }
}
