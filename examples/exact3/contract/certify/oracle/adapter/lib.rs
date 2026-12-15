use contract_certify_validator::Certificate;
use contract_syntax::File;
#[allow(dead_code)]
mod bindings;
include!("project.rs");
pub const MAX_CERT_STEPS: usize = 50000;
pub const CHECKER_VERSION: u32 = 1;
#[derive(Default)]
pub struct CertifySession {
    cache: Vec<u8>,
    pub step_limit: usize,
}
fn run(data: &[u8], cache: &mut Vec<u8>) -> Vec<u8> {
    let mut cap = data.len().max(4096);
    loop {
        let mut output = vec![0; cap];
        if cache.len() < cap {
            cache.resize(cap, 0);
        }
        let n = bindings::cc_run(
            data,
            &mut vec![0; cap],
            &mut vec![0; cap],
            &mut vec![0; cap],
            &mut vec![0; cap],
            cache,
            &mut output,
        )
        .unwrap();
        if n != u32::MAX {
            output.truncate(n as usize);
            return output;
        }
        cap = cap.checked_mul(2).unwrap();
    }
}
fn word(data: &mut &[u8]) -> u32 {
    let (a, b) = data.split_at(4);
    *data = b;
    u32::from_le_bytes(a.try_into().unwrap())
}
fn blob<'a>(data: &mut &'a [u8]) -> &'a [u8] {
    let n = word(data) as usize;
    let (a, b) = data.split_at(n);
    *data = b;
    a
}
impl CertifySession {
    pub fn new() -> Self {
        Self::with_step_limit(MAX_CERT_STEPS)
    }
    pub fn with_step_limit(step_limit: usize) -> Self {
        Self {
            cache: vec![],
            step_limit,
        }
    }
    pub fn certify_component_property(
        &mut self,
        _: &File,
        e: &Expanded,
        c: &Component,
        p: &PropertyDecl,
        caps: &BTreeSet<String>,
    ) -> CertVerdict {
        let bytes = run(&request(e, c, p, caps, self.step_limit, 0), &mut self.cache);
        let mut s = &bytes[..];
        let k = word(&mut s);
        let vc_nodes_visited = word(&mut s) as usize;
        let steps_used = (word(&mut s) as u64 | ((word(&mut s) as u64) << 32)) as usize;
        if k == 1 {
            return CertVerdict::Unknown {
                reason: String::from_utf8(blob(&mut s).to_vec()).unwrap(),
                vc_nodes_visited,
                steps_used,
            };
        }
        let mut certificates = vec![];
        while !s.is_empty() {
            certificates.push(serde_json::from_slice(blob(&mut s)).unwrap());
        }
        CertVerdict::Checked {
            certificates,
            vc_nodes_visited,
            steps_used,
            cached: k == 2,
        }
    }
}
pub fn requires_discharged(c: &Component, a: &Action) -> bool {
    word(&mut &run(&requirement(c, a), &mut vec![])[..]) != 0
}
pub fn certify_property(
    f: &File,
    e: &Expanded,
    c: &Component,
    p: &PropertyDecl,
    caps: &BTreeSet<String>,
) -> CertVerdict {
    CertifySession::new().certify_component_property(f, e, c, p, caps)
}
