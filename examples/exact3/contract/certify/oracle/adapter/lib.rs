use contract_certify_validator::{
    ArithOp, CertNode, Certificate, LinearIneq, SafeArithCheck, VarDomain,
};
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
        match n {
            // The session cache is full; K rebuilds its index for the new length.
            0xFFFF_FFFD => {
                let grown = cache.len().checked_mul(2).unwrap();
                cache.resize(grown, 0);
            }
            u32::MAX => cap = cap.checked_mul(2).unwrap(),
            _ => {
                output.truncate(n as usize);
                return output;
            }
        }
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
// K publishes each certificate as words in field order; this only assembles
// the public Rust value. CaseSplit (tag 4) is never published.
fn wide(s: &mut &[u8]) -> u128 {
    let (a, b) = s.split_at(16);
    *s = b;
    u128::from_le_bytes(a.try_into().unwrap())
}
fn long(s: &mut &[u8]) -> u64 {
    word(s) as u64 | (word(s) as u64) << 32
}
fn string(s: &mut &[u8]) -> String {
    String::from_utf8(blob(s).to_vec()).unwrap()
}
fn many<T>(s: &mut &[u8], f: impl Fn(&mut &[u8]) -> T) -> Vec<T> {
    (0..word(s)).map(|_| f(s)).collect()
}
fn pair(s: &mut &[u8]) -> (i128, i128) {
    (wide(s) as i128, wide(s) as i128)
}
fn node(s: &mut &[u8]) -> CertNode {
    match word(s) {
        0 => CertNode::Farkas(many(s, |s| (long(s) as usize, wide(s)))),
        1 => CertNode::Equality(string(s), string(s)),
        2 => CertNode::BoolContradiction(string(s)),
        3 => {
            let checks = many(s, |s| SafeArithCheck {
                op: match word(s) {
                    0 => ArithOp::Add,
                    1 => ArithOp::Sub,
                    _ => ArithOp::MulConst(wide(s) as i128),
                },
                lhs_var: string(s),
                rhs_var: (word(s) != 0).then(|| string(s)),
                lhs: pair(s),
                rhs: pair(s),
                out: pair(s),
            });
            CertNode::SafeArith(checks, Box::new(node(s)))
        }
        5 => CertNode::FrameOnlyWrites {
            allowed: many(s, string),
            writes: many(s, string),
        },
        t => unreachable!("certificate node tag {t}"),
    }
}
fn certificate(s: &mut &[u8]) -> Certificate {
    Certificate {
        obligation: string(s),
        ir_digest: string(s),
        claim_digest: string(s),
        step_limit: long(s) as usize,
        checker_version: word(s),
        domains: many(s, |s| VarDomain {
            name: string(s),
            proven_finite: word(s) != 0,
            proven_integral: word(s) != 0,
            bounds: (word(s) != 0).then(|| pair(s)),
        }),
        base_ineqs: many(s, |s| LinearIneq {
            terms: many(s, |s| (string(s), wide(s) as i128)),
            rhs: wide(s) as i128,
        }),
        base_bools: many(s, |s| (string(s), word(s) != 0)),
        base_eqs: many(s, |s| (string(s), string(s))),
        base_neqs: many(s, |s| (string(s), string(s))),
        root: node(s),
    }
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
        if k == 0xFFFF_FFFE {
            panic!("{}", string(&mut s));
        }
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
            let mut c = blob(&mut s);
            certificates.push(certificate(&mut c));
            assert!(c.is_empty());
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
    let bytes = run(&requirement(c, a), &mut vec![]);
    let mut s = &bytes[..];
    match word(&mut s) {
        0xFFFF_FFFE => panic!("{}", string(&mut s)),
        v => v != 0,
    }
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
