include!("projection.rs");
#[allow(dead_code, unused_imports)]
pub(crate) mod ffi {
    #[link(name = "display", kind = "static")]
    unsafe extern "C" {}
    include!(concat!(env!("DISPLAY_ABI"), "/display.rs"));
}

impl From<Vec<u32>> for Query {
    fn from(a: Vec<u32>) -> Self {
        Self { a, text: vec![] }
    }
}

impl Query {
    pub fn run(&self, op: u32, work: &mut [u32], dst: &mut [u8]) -> u32 {
        ffi::cp_display_query(op, &self.a, &self.text, work, dst).unwrap()
    }
    pub fn scalar(&self, op: u32) -> u32 {
        self.run(op, &mut [], &mut [])
    }
    pub fn flag(&self, op: u32) -> bool {
        match self.scalar(op) {
            0 => false,
            1 => true,
            _ => panic!("bad predicate {op}"),
        }
    }
    pub fn words(&self, op: u32, n: usize) -> Vec<u32> {
        let mut work = vec![0; n];
        let len = self.run(op, &mut work, &mut []) as usize;
        assert!(len <= n);
        work.truncate(len);
        work
    }
    pub fn string(&self, op: u32, n: usize) -> String {
        let mut dst = vec![0; n];
        let len = self.run(op, &mut [], &mut dst) as usize;
        assert!(len <= n);
        dst.truncate(len);
        String::from_utf8(dst).unwrap()
    }
}
