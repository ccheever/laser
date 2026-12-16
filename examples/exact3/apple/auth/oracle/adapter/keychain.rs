use crate::ffi as k;
use exact_secrets::{CredentialLease, Flight, LeasedBackend, SecretError, TypedBackend};
use std::fmt;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const ITEM_NOT_FOUND: i32 = -25300;
pub const DUPLICATE_ITEM: i32 = -25299;
pub const INTERACTION_NOT_ALLOWED: i32 = -25308;
pub const MISSING_ENTITLEMENT: i32 = -34018;
pub const LEASE_FILE: &str = "lease";
pub const FLIGHT_FILE: [&str; 2] = [".flight-", "~"];
pub const LEASE_MARK: &str = "lease.mark";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item<'a> {
    pub service: &'a str,
    pub account: &'a str,
}
pub trait SecOps: Send + Sync {
    fn copy(&self, item: Item) -> Result<Vec<u8>, i32>;
    fn add(&self, item: Item, data: &[u8]) -> Result<(), i32>;
    fn update(&self, item: Item, data: &[u8]) -> Result<(), i32>;
    fn delete(&self, item: Item) -> Result<(), i32>;
}

fn room(a: usize, b: usize, c: usize) -> Option<usize> {
    let n = k::aa_text_room(a.try_into().ok()?, b.try_into().ok()?, c.try_into().ok()?).unwrap();
    usize::try_from(n).ok().filter(|&size| size != 0)
}
// All longer names fail the same K length check. Even a prefix ending
// inside a scalar is longer than 64 and is rejected before byte checks.
fn name_loan(name: &str) -> &[u8] {
    &name.as_bytes()[..name.len().min(65)]
}
fn render(kind: u32, a: &str, b: &str, c: &str, status: i32) -> String {
    let capacity = room(a.len(), b.len(), c.len()).expect("text size overflow");
    let mut v = Vec::with_capacity(capacity);
    // Ask K for the literal bytes and ordered copy requests. Only the
    // three field markers are substituted. User bytes never enter the plan.
    let mut plan = [0u8; 128];
    let n = k::aa_text(kind, b"\x01", b"\x02", b"\x03", status, &mut plan).unwrap();
    assert!(n > 0);
    for &request in &plan[..usize::try_from(n).unwrap()] {
        match request {
            1 => v.extend_from_slice(a.as_bytes()),
            2 => v.extend_from_slice(b.as_bytes()),
            3 => v.extend_from_slice(c.as_bytes()),
            byte => v.push(byte),
        }
    }
    String::from_utf8(v).unwrap()
}
fn text(kind: u32, a: &str, b: &str) -> String {
    render(kind, a, b, "", 0)
}
fn error(code: u32, message: String) -> SecretError {
    match code {
        23 | 104 => SecretError::UnavailableBeforeFirstUnlock(message),
        24 => SecretError::Unavailable(message),
        25 | 27 | 102 | 103 => SecretError::Io(message),
        26 | 30 => SecretError::InvalidName(message),
        28 => SecretError::InvalidData(message),
        _ => unreachable!("{code}"),
    }
}
pub fn lease_directory(app_id: &str, service: &str) -> String {
    text(1, app_id, service)
}
pub fn flight_file(app_id: &str, service: &str, name: &str) -> String {
    render(2, app_id, service, name, 0)
}
pub fn refusal(status: i32, op: &str, name: &str) -> SecretError {
    error(
        k::aa_refusal(status).unwrap(),
        render(7, op, name, "", status),
    )
}
pub fn read_answer(
    copied: Result<Vec<u8>, i32>,
    name: &str,
) -> Result<Option<String>, SecretError> {
    let status = copied.as_ref().err().copied().unwrap_or_default();
    let mut rest = copied.as_deref().unwrap_or_default();
    let code = loop {
        let part = crate::window(rest);
        let reply = k::aa_read(copied.is_ok(), status, part).unwrap();
        rest = &rest[part.len()..];
        if reply != 20 || rest.is_empty() {
            break reply;
        }
    };
    match code {
        20 => Ok(Some(String::from_utf8(copied.unwrap()).unwrap())),
        22 => Ok(None),
        28 => Err(error(28, text(8, name, ""))),
        code => Err(error(code, render(7, "read", name, "", status))),
    }
}
pub fn keep_readable_with(file: &File, fcntl: impl FnOnce(i32, i32, i32) -> i32) -> io::Result<()> {
    let protection = |field, rc, err| {
        k::aa_protection(field, rc, err, libc::ENOTSUP, libc::EINVAL, libc::ENOTTY).unwrap()
    };
    let rc = fcntl(file.as_raw_fd(), protection(1, 0, 0), protection(2, 0, 0));
    let err = io::Error::last_os_error();
    match protection(0, rc, err.raw_os_error().unwrap_or_default()) {
        0 => Ok(()),
        _ => Err(err),
    }
}
#[cfg(target_vendor = "apple")]
fn protect(f: &File) -> io::Result<()> {
    keep_readable_with(f, |fd, cmd, class| unsafe { libc::fcntl(fd, cmd, class) })
}
#[cfg(not(target_vendor = "apple"))]
fn protect(_: &File) -> io::Result<()> {
    Ok(())
}

pub struct KeychainBackend<S> {
    ops: S,
    app: String,
    short: String,
    service: String,
    credentials: String,
    lease: PathBuf,
    marked: AtomicBool,
}
impl<S> fmt::Debug for KeychainBackend<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeychainBackend")
            .field("service", &self.service)
            .finish_non_exhaustive()
    }
}
struct Lease<'a, S> {
    store: &'a KeychainBackend<S>,
    _anchor: File,
    identity: (u64, u64),
}
fn id(meta: io::Result<fs::Metadata>) -> (bool, u64, u64) {
    match meta {
        Ok(m) => (true, m.dev(), m.ino()),
        Err(_) => (false, 0, 0),
    }
}
impl<S: SecOps> KeychainBackend<S> {
    pub fn for_app(ops: S, app_id: &str, service: &str) -> Result<Self, SecretError> {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        Self::open(
            ops,
            app_id,
            service,
            &home.join(text(5, app_id, "")),
            home.is_absolute(),
        )
    }
    pub fn in_directory(
        ops: S,
        app_id: &str,
        service: &str,
        directory: &Path,
    ) -> Result<Self, SecretError> {
        Self::open(ops, app_id, service, directory, true)
    }
    fn open(
        ops: S,
        app: &str,
        service: &str,
        root: &Path,
        home: bool,
    ) -> Result<Self, SecretError> {
        let mut rest = app.as_bytes();
        let code = loop {
            let part = crate::window(rest);
            let first = rest.len() == app.len();
            let reply = k::aa_namespace(part, name_loan(service), home, first).unwrap();
            rest = &rest[part.len()..];
            if reply != 20 || rest.is_empty() {
                break reply;
            }
        };
        match code {
            20 => Ok(Self {
                ops,
                app: app.into(),
                short: service.into(),
                service: text(3, app, service),
                credentials: text(4, app, service),
                lease: root.join(lease_directory(app, service)),
                marked: AtomicBool::new(false),
            }),
            24 => Err(error(24, text(9, "", ""))),
            26 => Err(error(26, text(6, service, ""))),
            30 => Err(error(30, text(10, "", ""))),
            _ => unreachable!(),
        }
    }
    pub fn lease_path(&self) -> &Path {
        &self.lease
    }
    fn parent(&self) -> &Path {
        self.lease.parent().unwrap_or(Path::new("."))
    }
    pub fn flight_path(&self, name: &str) -> PathBuf {
        self.parent()
            .join(flight_file(&self.app, &self.short, name))
    }
    fn record(
        &self,
        mode: u32,
        name: &str,
        value: Option<&str>,
        identity: Option<(u64, u64)>,
        mut permit: Option<&mut dyn FnMut() -> bool>,
    ) -> Result<(Option<String>, bool), SecretError> {
        let item = Item {
            service: if identity.is_some() {
                &self.credentials
            } else {
                &self.service
            },
            account: name,
        };
        let mut phase = 0;
        let mut ok = true;
        let mut status = 0;
        let mut op = "write";
        loop {
            phase = k::aa_record_step(mode, phase, ok, status, name_loan(name)).unwrap();
            let result = match phase {
                1 | 8..=11 => {
                    let (valid, dev, ino) = id(fs::symlink_metadata(&self.lease));
                    let (d, i) = identity.unwrap();
                    ok = k::aa_same(valid, dev, ino, d, i).unwrap();
                    continue;
                }
                2 => {
                    ok = permit.as_mut().unwrap()();
                    continue;
                }
                3 => return read_answer(self.ops.copy(item), name).map(|v| (v, true)),
                4 => {
                    op = "forget";
                    self.ops.delete(item)
                }
                5 | 7 => self.ops.update(item, value.unwrap().as_bytes()),
                6 => self.ops.add(item, value.unwrap().as_bytes()),
                20 => return Ok((None, true)),
                21 => return Ok((None, false)),
                26 => return Err(error(26, text(6, name, ""))),
                27 => return Err(error(27, text(11, "", ""))),
                23..=25 => return Err(error(phase, render(7, op, name, "", status))),
                _ => unreachable!(),
            };
            ok = result.is_ok();
            status = result.err().unwrap_or_default();
        }
    }
}
include!("hold.rs");
impl<S: SecOps> TypedBackend for KeychainBackend<S> {
    fn read_typed(&self, name: &str) -> Result<Option<String>, SecretError> {
        self.record(0, name, None, None, None).map(|x| x.0)
    }
    fn write_typed(&self, name: &str, value: Option<&str>) -> Result<(), SecretError> {
        self.record(if value.is_some() { 1 } else { 2 }, name, value, None, None)
            .map(drop)
    }
}
impl<S: SecOps> CredentialLease for Lease<'_, S> {
    fn read_credential(&self, name: &str) -> Result<Option<String>, SecretError> {
        self.store
            .record(3, name, None, Some(self.identity), None)
            .map(|x| x.0)
    }
    fn write_credential(&self, name: &str, value: Option<&str>) -> Result<(), SecretError> {
        self.store
            .record(
                if value.is_some() { 4 } else { 5 },
                name,
                value,
                Some(self.identity),
                None,
            )
            .map(drop)
    }
    fn write_credential_if(
        &self,
        name: &str,
        value: Option<&str>,
        permit: &mut dyn FnMut() -> bool,
    ) -> Result<bool, SecretError> {
        self.store
            .record(
                if value.is_some() { 6 } else { 7 },
                name,
                value,
                Some(self.identity),
                Some(permit),
            )
            .map(|x| x.1)
    }
    fn confirm_durability(&self) -> Result<(), SecretError> {
        self.store
            .record(8, "", None, Some(self.identity), None)
            .map(drop)
    }
}
