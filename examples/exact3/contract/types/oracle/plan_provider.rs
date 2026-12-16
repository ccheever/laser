use ct_ffi::ffi as k;
use exact_plan::Stdlib;

pub(crate) fn find(name: &str) -> Option<Stdlib> {
    let id = k::ct_plan_call(name.as_bytes()).unwrap();
    Stdlib::ALL.get(id as usize).copied()
}
pub(crate) struct Signature {
    pub(crate) minimum: u32,
    pub(crate) params: Vec<String>,
    pub(crate) result: String,
}
pub(crate) fn arity(f: Stdlib) -> (u32, u32) {
    let id = k::ct_plan_call(f.name().as_bytes()).unwrap();
    let word = k::ct_plan_arity(id).unwrap();
    assert_ne!(word, u64::MAX);
    ((word >> 32) as u32, word as u32)
}
pub(crate) fn signature(f: Stdlib) -> Signature {
    let id = k::ct_plan_call(f.name().as_bytes()).unwrap();
    let (minimum, count) = arity(f);
    let spec = |i| {
        let mut data = vec![0; 64];
        loop {
            let n = k::ct_plan_spec(id, i, &mut data).unwrap();
            if n == u32::MAX {
                data.resize(data.len() * 2, 0);
                continue;
            }
            assert!(n as usize <= data.len());
            data.truncate(n as usize);
            return String::from_utf8(data).unwrap();
        }
    };
    Signature {
        minimum,
        params: (0..count).map(spec).collect(),
        result: spec(u32::MAX),
    }
}
