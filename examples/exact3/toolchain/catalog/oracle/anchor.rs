use super::{refuse, Result};
use exact_trust::TrustState;
use std::cell::RefCell;
thread_local! {static TRACE: RefCell<Vec<[u32;2]>>=const{RefCell::new(Vec::new())};}
fn event(op: u32, status: u32) {
    TRACE.with(|t| t.borrow_mut().push([op, status]));
}
#[derive(Clone)]
pub(crate) struct Path {
    kind: u32,
    fail: u32,
    issued: u64,
}
impl Path {
    fn display(&self) -> &str {
        "anchor"
    }
    fn canonicalize(&self) -> std::result::Result<Self, ()> {
        event(4, u32::from(self.fail == 4));
        if self.fail == 4 {
            Err(())
        } else {
            Ok(self.clone())
        }
    }
    fn file_type(&self) -> &Self {
        self
    }
    fn is_symlink(&self) -> bool {
        self.kind == 2
    }
    fn is_dir(&self) -> bool {
        self.kind == 3
    }
}
fn lookup(p: &Path) -> std::result::Result<Path, ()> {
    event(1, p.kind);
    if p.kind == 1 {
        Err(())
    } else {
        Ok(p.clone())
    }
}
pub(crate) mod local {
    use super::*;
    pub(crate) fn open_app_dir(p: &Path) -> Result<Path> {
        event(2, u32::from(p.fail == 2));
        if p.fail == 2 {
            Err(refuse("test.open", "open"))
        } else {
            Ok(p.clone())
        }
    }
}
pub(crate) mod trust_state {
    use super::*;
    pub(crate) fn load_state(p: &Path) -> Result<Option<TrustState>> {
        event(
            3,
            match p.fail {
                3 => 1,
                7 => 2,
                _ => 0,
            },
        );
        match p.fail {
            3 => Err(refuse("test.read", "load")),
            7 => Ok(None),
            _ => Ok(Some(TrustState {
                domain: "saved".into(),
                channel: "old".into(),
                root_version: 7,
                root_bytes: vec![8],
                timestamp_seq_floor: 11,
                timestamp_sha256: Some([42; 32]),
                timestamp_floor_keys: Some(vec!["0".repeat(64)]),
                targets_seq_floor: 22,
                targets_sha256: [33; 32],
                time_floor: p.issued,
            })),
        }
    }
}
fn read_initial_root(p: &Path) -> Result<Vec<u8>> {
    event(5, u32::from(p.fail == 5));
    if p.fail == 5 {
        return Err(refuse("test.root", "read"));
    }
    let mut b = p.issued.to_le_bytes().to_vec();
    b.push(u8::from(p.fail == 6));
    Ok(b)
}
struct RootMetadata {
    domain: String,
    channel: String,
    version: u64,
    issued_at: u64,
}
struct RingEd25519Verifier;
#[derive(Default)]
struct VerifierPolicy;
fn verify_root_self_signature(
    b: &[u8],
    now: Option<u64>,
    _: &RingEd25519Verifier,
    _: VerifierPolicy,
) -> std::result::Result<RootMetadata, &'static str> {
    assert!(now.is_some());
    event(6, b[8] as u32);
    if b[8] != 0 {
        return Err("bad root");
    }
    Ok(RootMetadata {
        domain: "fresh".into(),
        channel: "new".into(),
        version: 1,
        issued_at: u64::from_le_bytes(b[..8].try_into().unwrap()),
    })
}
include!("reference_anchor.rs");
include!("simulated_anchor.rs");
pub fn trial(kind: u32, fail: u32, issued: u64, now: u64, emit: bool) -> bool {
    let path = Path { kind, fail, issued };
    let expected = load_readonly_trust_anchor(&path, now).map_err(super::error);
    let trace = TRACE.with(|t| t.take());
    let actual = xtc_anchor(&path, now).map_err(super::error);
    assert_eq!(TRACE.with(|t| t.take()), trace);
    assert_eq!(actual, expected);
    if emit {
        let tag = match &expected {
            Ok(s) if s.domain == "saved" => 7,
            Ok(_) => 8,
            Err(("toolchain.trust-refused", why, _)) if why.contains("is missing") => 1,
            Err(("toolchain.trust-refused", why, _)) if why.contains("symlink") => 2,
            Err(("toolchain.trust-refused", why, _)) if why.contains("no enrolled") => 4,
            Err(("toolchain.trust-refused", why, _)) if why.contains("cannot resolve") => 5,
            Err(("toolchain.trust-refused", why, _)) if why.contains("failed verification") => 6,
            Err((code, _, _)) if code.starts_with("test.") => 3,
            _ => unreachable!(),
        };
        let floor = if tag == 8 {
            expected.as_ref().unwrap().time_floor
        } else {
            0
        };
        println!(
            "{}",
            serde_json::json!(["anchor", now, issued, trace, tag, floor])
        );
    }
    expected.is_ok()
}
pub fn fixed() {
    for (kind, fail) in [
        (0, 0),
        (1, 0),
        (2, 0),
        (3, 0),
        (3, 2),
        (3, 3),
        (3, 7),
        (0, 4),
        (0, 5),
        (0, 6),
    ] {
        for (issued, now) in [
            (0, 0),
            (0, 1),
            (1, 0),
            (5, 5),
            (u64::MAX, 6),
            (7, u64::MAX),
            (u64::MAX, u64::MAX),
        ] {
            trial(kind, fail, issued, now, true);
        }
    }
}
