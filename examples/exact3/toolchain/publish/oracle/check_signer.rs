// The public comparison and error ordering are real. All host operations
// use scripted replies. No key file or external signing service is used.
use crate::{refusal, Result};
use std::{
    cell::RefCell,
    ffi::OsString,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};
fn io(s: impl ToString) -> exact_toolchain::Refusal {
    refusal("toolchain.io", s)
}
#[derive(Debug, PartialEq)]
struct File(PathBuf);
#[derive(Debug, PartialEq)]
struct Ledger(PathBuf);
#[derive(Debug, PartialEq)]
struct TrustLedger(PathBuf);
#[derive(Debug, PartialEq)]
struct Ed25519KeyPair([u8; 32]);
thread_local! {
    static HOST: RefCell<(u8, Vec<u8>, [u8; 32])> = const { RefCell::new((0, Vec::new(), [0;32])) };
}
fn effect(tag: u8) -> std::result::Result<(), &'static str> {
    HOST.with(|cell| {
        let mut h = cell.borrow_mut();
        h.1.push(tag);
        if h.0 == tag { Err("host failure") } else { Ok(()) }
    })
}
impl File {
    fn open(p: &Path) -> std::result::Result<Self, &'static str> {
        effect(1)?;
        Ok(Self(p.into()))
    }
    fn lock(&self) -> std::result::Result<(), &'static str> { effect(2) }
}
fn trusted_key() -> Result<[u8; 32]> {
    effect(4).map_err(io)?;
    Ok(HOST.with(|h| h.borrow().2))
}
fn read(p: &Path, limit: u64, label: &str, code: &'static str) -> Result<Vec<u8>> {
    assert_eq!((limit, label, code), (4096, "signing key", "toolchain.key-unavailable"));
    effect(5).map_err(|e| refusal(code, e))?;
    Ok(p.as_os_str().as_bytes().to_vec())
}
impl Ed25519KeyPair {
    fn from_pkcs8_maybe_unchecked(data: &[u8]) -> std::result::Result<Self, ()> {
        effect(6).map_err(|_| ())?;
        assert!(!data.is_empty());
        let (fault, mut value) = HOST.with(|cell| {
            let h = cell.borrow();
            (h.0, h.2)
        });
        if fault == 9 { value[data.len() % 32] ^= 1; }
        Ok(Self(value))
    }
    fn public_key(&self) -> &[u8; 32] { &self.0 }
}
impl Ledger {
    fn load(p: &Path, key: &[u8; 32]) -> Result<Self> {
        effect(7).map_err(io)?;
        assert_eq!(*key, HOST.with(|h| h.borrow().2));
        Ok(Self(p.into()))
    }
}
impl TrustLedger {
    fn load(parent: &File, p: &Path, key: &[u8; 32]) -> Result<Self> {
        effect(8).map_err(io)?;
        assert_eq!(*key, HOST.with(|h| h.borrow().2));
        Ok(Self(parent.0.join(p)))
    }
}
include!("reference_signer.rs");
include!("signer_driver.rs");

pub fn compare(n: u64, t: u64) -> bool {
    let fault = (n % 13) as u8;
    let mut raw = t.to_le_bytes();
    raw[7] = 0xfe;
    let dir = Path::new("/test/store");
    let key = match fault {
        3 => Path::new("/").to_owned(),
        10 => dir.join(".hidden.ext"),
        _ => dir.join(std::ffi::OsStr::from_bytes(&raw)),
    };
    let run = |load: fn(&Path,&Path) -> Result<Signer>| {
        HOST.with(|cell| {
            let mut h = cell.borrow_mut();
            h.0 = fault;
            for word in h.2.chunks_exact_mut(8) { word.copy_from_slice(&n.to_le_bytes()); }
        });
        let value = load(dir, &key).map_err(|e| (e.code, e.reason, e.remedy));
        let calls = HOST.with(|cell| std::mem::take(&mut cell.borrow_mut().1));
        (value, calls)
    };
    let expected = run(load_signer);
    let observed = run(xtc_load_signer);
    assert_eq!(observed, expected, "signer {n} {t}");
    observed.0.is_ok()
}
