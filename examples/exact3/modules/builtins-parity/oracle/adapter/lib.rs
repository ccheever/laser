mod k;
#[cfg(test)]
mod tests;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenUrlError {
    InvalidUrl(String),
    SchemeNotGranted(String),
    NoHandler(String),
}

pub fn dispatch_open_url<F: FnOnce(&str) -> Result<(), String>>(
    url: &str,
    schemes: &BTreeSet<String>,
    host: F,
) -> Result<(), OpenUrlError> {
    let mut grants = Vec::new();
    let mut ends = Vec::new();
    for s in schemes {
        grants.extend(s.as_bytes());
        ends.push(grants.len().try_into().unwrap());
    }
    let mut lower = vec![0; url.len()];
    let code = k::bi_open(url.as_bytes(), &grants, &ends, &mut lower).unwrap();
    match code as u32 {
        0 => {
            let completion = host(url);
            match k::bi_complete(completion.is_ok()).unwrap() {
                0 => Ok(()),
                3 => Err(OpenUrlError::NoHandler(completion.unwrap_err())),
                _ => unreachable!(),
            }
        }
        1 => Err(OpenUrlError::InvalidUrl(url.into())),
        2 => {
            lower.truncate((code >> 32) as usize);
            Err(OpenUrlError::SchemeNotGranted(
                String::from_utf8(lower).unwrap(),
            ))
        }
        _ => unreachable!(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WakeLockBackend {
    AppleIdleTimer,
    AndroidKeepScreenOn,
    WebScreenWakeLock,
    WindowsExecutionState,
    LinuxXdgInhibitPortal,
}
const BACKENDS: [WakeLockBackend; 5] = [
    WakeLockBackend::AppleIdleTimer,
    WakeLockBackend::AndroidKeepScreenOn,
    WakeLockBackend::WebScreenWakeLock,
    WakeLockBackend::WindowsExecutionState,
    WakeLockBackend::LinuxXdgInhibitPortal,
];
impl WakeLockBackend {
    fn label(self) -> String {
        let mut bytes = vec![0; 32];
        let n = k::bi_backend(self as u32, &mut bytes).unwrap();
        bytes.truncate(n as usize);
        String::from_utf8(bytes).unwrap()
    }
}
impl Serialize for WakeLockBackend {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.label())
    }
}
impl<'de> Deserialize<'de> for WakeLockBackend {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        BACKENDS
            .get(k::bi_parse_backend(s.as_bytes()).unwrap() as usize)
            .copied()
            .ok_or_else(|| serde::de::Error::custom("invalid wake backend"))
    }
}
pub struct WakeLockSession(Vec<u64>);
impl WakeLockSession {
    pub fn new(backend: WakeLockBackend) -> Self {
        let mut words = vec![0; 4];
        assert_eq!(k::bi_wake(&mut words, 0, backend as u64).unwrap(), 1);
        Self(words)
    }
    fn query(&self, op: u32) -> u64 {
        let mut header: [u64; 4] = self.0[..4].try_into().unwrap();
        k::bi_wake(&mut header, op, 0).unwrap()
    }
    pub fn backend(&self) -> WakeLockBackend {
        BACKENDS[self.query(1) as usize]
    }
    pub fn is_os_lock_active(&self) -> bool {
        self.query(2) != 0
    }
    pub fn acquire(&mut self) -> Option<u64> {
        let mut t = k::bi_wake(&mut self.0, 3, 0).unwrap();
        if t == 0 && k::bi_exhausted(&self.0).unwrap() {
            panic!("attempt to add with overflow");
        }
        if t == 0 && k::bi_grow(&self.0).unwrap() {
            let size = u32::try_from(self.0.len() * 2).expect("wake storage exceeds K capacity");
            self.0.resize(size as usize, 0);
            t = k::bi_wake(&mut self.0, 3, 0).unwrap();
        }
        std::num::NonZeroU64::new(t).map(|x| x.get())
    }
    pub fn release(&mut self, token: u64) -> bool {
        k::bi_wake(&mut self.0, 4, token).unwrap() != 0
    }
    pub fn destroy(&mut self) {
        k::bi_wake(&mut self.0, 5, 0).unwrap();
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharePayload {
    pub title: Option<String>,
    pub text: Option<String>,
    pub url: Option<String>,
    pub png_bytes: Option<Vec<u8>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShareError {
    EmptyPayload,
    InvalidPngSignature,
    UnsafeUrl(String),
}
#[cfg(test)]
const PNG_SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
pub fn validate_share_payload(p: &SharePayload) -> Result<(), ShareError> {
    fn bytes(s: &Option<String>) -> &[u8] {
        s.as_deref().unwrap_or_default().as_bytes()
    }
    let mask = p.url.is_some() as u32 + 2 * p.png_bytes.is_some() as u32;
    match k::bi_share(
        bytes(&p.title),
        bytes(&p.text),
        bytes(&p.url),
        p.png_bytes.as_deref().unwrap_or_default(),
        mask,
    )
    .unwrap()
    {
        0 => Ok(()),
        1 => Err(ShareError::EmptyPayload),
        2 => Err(ShareError::UnsafeUrl(p.url.clone().unwrap())),
        3 => Err(ShareError::InvalidPngSignature),
        _ => unreachable!(),
    }
}
