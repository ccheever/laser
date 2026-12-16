// Compare the complete load/commit pair, including the retained floor
// after failed persistence and sync. Signing is a scripted operation.
use crate::{checkpoint, error, io, refusal, OriginCheckpoint, Result};
use exact_toolchain::trust_publish::CHECKPOINT_LIMIT;
use std::{cell::RefCell, fs::Permissions, os::unix::fs::PermissionsExt, path::Path};
struct File;
struct Ed25519KeyPair;
struct Stage(Vec<u8>);
#[derive(Default)]
struct Host {
    fault: u8,
    empty: bool,
    value: u8,
    log: Vec<u8>,
    visible: Option<Vec<u8>>,
}
thread_local! {static HOST: RefCell<Host> = RefCell::new(Host::default());}
fn event(op: u8) -> Result<()> {
    HOST.with(|cell| {
        let mut h = cell.borrow_mut();
        h.log.push(op);
        if op == h.fault { Err(io(format!("fault {op}"))) } else { Ok(()) }
    })
}
fn read_confined_optional(_: &File, name: &Path, bound: u64, code: &str) -> Result<Option<Vec<u8>>> {
    assert_eq!(name, Path::new("key.trust"));
    assert_eq!((bound, code), (CHECKPOINT_LIMIT as u64, "toolchain.ledger-invalid"));
    event(1)?;
    Ok(HOST.with(|cell| {
        let h = cell.borrow();
        (!h.empty).then(|| vec![h.value; 17])
    }))
}
fn verify_signer_floor(data: &[u8], trusted: &[u8; 32]) -> Result<OriginCheckpoint> {
    assert_eq!(data, &[trusted[0]; 17]);
    event(2)?;
    Ok(checkpoint([5; 4], [trusted[0]; 3], true))
}
fn sign_signer_floor(cp: &OriginCheckpoint, _: &Ed25519KeyPair, trusted: &[u8; 32]) -> Result<Vec<u8>> {
    event(4)?;
    Ok(vec![trusted[0], cp.root_version as u8, cp.time_floor as u8])
}
fn staged_file(dir: &Path, data: &[u8], mode: Permissions) -> Result<Stage> {
    assert_eq!(dir, Path::new("keys"));
    assert_eq!(mode.mode(), 0o600);
    event(6)?;
    Ok(Stage(data.to_vec()))
}
impl Stage {
    fn persist(self, path: &Path) -> std::result::Result<(), &'static str> {
        assert_eq!(path, Path::new("keys/key.trust"));
        event(7).map_err(|_| "persist")?;
        HOST.with(|cell| cell.borrow_mut().visible = Some(self.0));
        Ok(())
    }
}
fn sync_after_replace(_: &File, label: &str) -> Result<()> {
    assert_eq!(label, "the signer trust floor");
    event(8)
}
include!("reference_trustledger.rs");
include!("trustledger_driver.rs");
pub fn compare(n: u64, t: u64) -> bool {
    let fault = (n % 12) as u8;
    let value = t as u8;
    let path = if fault == 5 { Path::new("/") } else { Path::new("keys/key.trust") };
    let pin = [value; 32];
    let mut next = checkpoint([6; 4], [value; 3], true);
    if fault == 3 { next.time_floor = 4; }
    let invoke = |port: bool| {
        HOST.with(|cell| *cell.borrow_mut() = Host {
            fault, value, empty: n & 256 != 0, ..Host::default()
        });
        let name = Path::new("key.trust");
        let result = if port {
            TrustLedger::xtc_load(&File, name, &pin)
        } else {
            TrustLedger::load(&File, name, &pin)
        }.map_err(error).map(|mut ledger| {
            let before = (ledger.floor().cloned(), ledger.raw_bytes().map(<[u8]>::to_vec));
            let rc = if port {
                ledger.xtc_commit(path, &File, &Ed25519KeyPair, &pin, &next)
            } else {
                ledger.commit(path, &File, &Ed25519KeyPair, &pin, &next)
            };
            (before, rc.map_err(error), ledger.floor, ledger.raw)
        });
        let h = HOST.with(|cell| cell.take());
        (result, h.log, h.visible)
    };
    let want = invoke(false);
    let got = invoke(true);
    assert_eq!(want, got, "trust ledger {n} {t}");
    got.0.is_ok_and(|r| r.1.is_ok())
}
