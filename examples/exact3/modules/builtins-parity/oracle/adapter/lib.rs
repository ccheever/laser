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
    const WINDOW: usize = 4096;
    let mut lower = Vec::new();
    let mut rest = url.as_bytes();
    let mut buf = [0; WINDOW];
    loop {
        let (piece, tail) = rest.split_at(rest.len().min(WINDOW));
        let result = k::bi_scheme(piece, lower.is_empty(), tail.is_empty(), &mut buf).unwrap();
        lower.extend_from_slice(&buf[..(result >> 32) as usize]);
        match result as u32 {
            0 => break,
            1 => return Err(OpenUrlError::InvalidUrl(url.into())),
            2 => {
                return Err(OpenUrlError::SchemeNotGranted(
                    String::from_utf8(lower).unwrap(),
                ))
            }
            3 => rest = tail,
            _ => unreachable!(),
        }
    }
    for candidate in schemes {
        let (mut need, mut have) = (&lower[..], candidate.as_bytes());
        loop {
            let (a, more_a) = need.split_at(need.len().min(WINDOW));
            let (b, more_b) = have.split_at(have.len().min(WINDOW));
            match k::bi_grant(a, b, need.len() as u64, have.len() as u64).unwrap() {
                0 => {
                    let completion = host(url);
                    return match k::bi_complete(completion.is_ok()).unwrap() {
                        0 => Ok(()),
                        3 => Err(OpenUrlError::NoHandler(completion.unwrap_err())),
                        _ => unreachable!(),
                    };
                }
                2 => break,
                3 => {
                    need = more_a;
                    have = more_b;
                }
                _ => unreachable!(),
            }
        }
    }
    Err(OpenUrlError::SchemeNotGranted(
        String::from_utf8(lower).unwrap(),
    ))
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
#[cfg(test)]
impl WakeLockBackend {
    fn label(self) -> String {
        let mut bytes = vec![0; 32];
        let n = k::bi_backend(self as u32, &mut bytes).unwrap();
        bytes.truncate(n as usize);
        String::from_utf8(bytes).unwrap()
    }
}
// Serde requires static tokens in its public trait. The identifiers are
// projected here in declaration order and checked against K by runtime.rs.
const LABELS: &[&str] = &[
    "apple-idle-timer",
    "android-keep-screen-on",
    "web-screen-wake-lock",
    "windows-execution-state",
    "linux-xdg-inhibit-portal",
];
fn expected(what: u32) -> String {
    let mut bytes = [0; 48];
    let n = k::bi_expected(what, &mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}
impl Serialize for WakeLockBackend {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let tag = k::bi_variant(*self as u64).unwrap();
        s.serialize_unit_variant("WakeLockBackend", tag, LABELS[tag as usize])
    }
}
struct BackendName(WakeLockBackend);
impl<'de> Deserialize<'de> for BackendName {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Name;
        impl serde::de::Visitor<'_> for Name {
            type Value = BackendName;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str(expected(0).as_str())
            }
            fn visit_u64<E: serde::de::Error>(self, i: u64) -> Result<BackendName, E> {
                BACKENDS
                    .get(k::bi_variant(i).unwrap() as usize)
                    .copied()
                    .map(BackendName)
                    .ok_or_else(|| {
                        E::invalid_value(serde::de::Unexpected::Unsigned(i), &expected(1).as_str())
                    })
            }
            fn visit_bytes<E: serde::de::Error>(self, s: &[u8]) -> Result<BackendName, E> {
                self.visit_str(&String::from_utf8_lossy(s))
            }
            fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<BackendName, E> {
                BACKENDS
                    .get(k::bi_parse_backend(head(s.as_bytes())).unwrap() as usize)
                    .copied()
                    .map(BackendName)
                    .ok_or_else(|| E::unknown_variant(s, LABELS))
            }
        }
        d.deserialize_identifier(Name)
    }
}
impl<'de> Deserialize<'de> for WakeLockBackend {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Backend;
        impl<'de> serde::de::Visitor<'de> for Backend {
            type Value = WakeLockBackend;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str(expected(2).as_str())
            }
            fn visit_enum<A: serde::de::EnumAccess<'de>>(
                self,
                data: A,
            ) -> Result<Self::Value, A::Error> {
                let (BackendName(tag), payload) = data.variant::<BackendName>()?;
                serde::de::VariantAccess::unit_variant(payload)?;
                Ok(tag)
            }
        }
        d.deserialize_enum("WakeLockBackend", LABELS, Backend)
    }
}
// All allocations are opaque numeric loans. K owns the directory,
// selects the slot to lend and orders publication and release.
pub struct WakeLockSession {
    current: Vec<u64>,
    directory: Vec<u64>,
    loans: Vec<Vec<u64>>,
    page_words: u32,
}
impl WakeLockSession {
    pub fn new(backend: WakeLockBackend) -> Self {
        let mut words = vec![0; 4];
        assert_eq!(k::bi_wake(&mut words, 0, backend as u64).unwrap(), 1);
        Self {
            current: words,
            directory: vec![0],
            loans: Vec::new(),
            page_words: k::bi_page_words().unwrap(),
        }
    }
    fn query(&self, op: u32) -> u64 {
        let mut header: [u64; 4] = self.current[..4].try_into().unwrap();
        k::bi_wake(&mut header, op, 0).unwrap()
    }
    pub fn backend(&self) -> WakeLockBackend {
        BACKENDS[self.query(1) as usize]
    }
    pub fn is_os_lock_active(&self) -> bool {
        k::bi_active(self.query(2) != 0, &self.directory).unwrap()
    }
    pub fn acquire(&mut self) -> Option<u64> {
        let mut token = [0];
        match k::bi_acquire(&mut self.current, &mut token).unwrap() {
            0 => None,
            1 => Some(token[0]),
            2 => panic!("attempt to add with overflow"),
            3 => unreachable!("valid pages are at most 2^30 words"),
            requested => loop {
                let mut header = [0; 4];
                let plan = k::bi_plan(
                    &self.current,
                    requested,
                    self.page_words,
                    &mut self.directory,
                    &mut header,
                )
                .unwrap();
                let size = plan as u32 as usize;
                match plan >> 32 {
                    0 => {
                        let mut next = vec![0; size];
                        let token = k::bi_retry(&self.current, &mut next).unwrap();
                        self.current = next;
                        break Some(token);
                    }
                    1 => self.directory.resize(size, 0),
                    2 => {
                        let mut next = vec![0; size];
                        let token = k::bi_retry(&header, &mut next).unwrap();
                        self.loans.push(std::mem::replace(&mut self.current, next));
                        break Some(token);
                    }
                    _ => unreachable!(),
                }
            },
        }
    }
    pub fn release(&mut self, token: u64) -> bool {
        let slot = k::bi_route(&self.directory, token).unwrap();
        if slot == u32::MAX {
            return k::bi_wake(&mut self.current, 4, token).unwrap() != 0;
        }
        let loan = &mut self.loans[slot as usize];
        let ok = k::bi_wake(loan, 4, token).unwrap() != 0;
        if k::bi_retire(loan, slot, &mut self.directory).unwrap() {
            self.loans.swap_remove(slot as usize);
        }
        ok
    }
    pub fn destroy(&mut self) {
        k::bi_wake(&mut self.current, 5, 0).unwrap();
        k::bi_drop_pages(&mut self.directory).unwrap();
        self.loans.clear();
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharePayload {
    pub title: Option<String>,
    pub text: Option<String>,
    pub url: Option<String>,
    pub png_bytes: Option<Vec<u8>>,
}
const FIELDS: &[&str] = &["title", "text", "url", "png_bytes"];
impl Serialize for SharePayload {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut dst = s.serialize_struct("SharePayload", FIELDS.len())?;
        let mut seen = [0];
        loop {
            match k::bi_transfer(&mut seen).unwrap() {
                0 => dst.serialize_field(FIELDS[0], &self.title)?,
                1 => dst.serialize_field(FIELDS[1], &self.text)?,
                2 => dst.serialize_field(FIELDS[2], &self.url)?,
                3 => dst.serialize_field(FIELDS[3], &self.png_bytes)?,
                4 => return dst.end(),
                _ => unreachable!(),
            }
        }
    }
}
struct Field(u64);
impl<'de> Deserialize<'de> for Field {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Id;
        impl serde::de::Visitor<'_> for Id {
            type Value = Field;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str(expected(3).as_str())
            }
            fn visit_u64<E: serde::de::Error>(self, i: u64) -> Result<Field, E> {
                Ok(Field(i))
            }
            fn visit_bytes<E: serde::de::Error>(self, s: &[u8]) -> Result<Field, E> {
                Ok(Field(k::bi_field_index(head(s)).unwrap() as u64))
            }
            fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Field, E> {
                self.visit_bytes(s.as_bytes())
            }
        }
        d.deserialize_identifier(Id)
    }
}
impl<'de> Deserialize<'de> for SharePayload {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        struct Payload;
        impl<'de> serde::de::Visitor<'de> for Payload {
            type Value = SharePayload;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str(expected(4).as_str())
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut a: A,
            ) -> Result<SharePayload, A::Error> {
                let mut v = SharePayload {
                    title: None,
                    text: None,
                    url: None,
                    png_bytes: None,
                };
                let mut seen = [0];
                loop {
                    let request = k::bi_transfer(&mut seen).unwrap();
                    let short =
                        || A::Error::invalid_length(request as usize, &expected(5).as_str());
                    match request {
                        0 => v.title = a.next_element()?.ok_or_else(short)?,
                        1 => v.text = a.next_element()?.ok_or_else(short)?,
                        2 => v.url = a.next_element()?.ok_or_else(short)?,
                        3 => v.png_bytes = a.next_element()?.ok_or_else(short)?,
                        4 => return Ok(v),
                        _ => unreachable!(),
                    }
                }
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut a: A,
            ) -> Result<SharePayload, A::Error> {
                let mut v = SharePayload {
                    title: None,
                    text: None,
                    url: None,
                    png_bytes: None,
                };
                let mut seen = 0;
                while let Some(Field(i)) = a.next_key()? {
                    let step = k::bi_field_step(seen, i).unwrap();
                    seen = (step >> 32) as u32;
                    match step as u32 {
                        0 => v.title = a.next_value()?,
                        1 => v.text = a.next_value()?,
                        2 => v.url = a.next_value()?,
                        3 => v.png_bytes = a.next_value()?,
                        4 => {
                            a.next_value::<serde::de::IgnoredAny>()?;
                        }
                        5 => return Err(A::Error::duplicate_field(FIELDS[i as usize])),
                        _ => unreachable!(),
                    }
                }
                Ok(v)
            }
        }
        d.deserialize_struct("SharePayload", FIELDS, Payload)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShareError {
    EmptyPayload,
    InvalidPngSignature,
    UnsafeUrl(String),
}
#[cfg(test)]
const PNG_SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
// Every identifier is shorter than 32 bytes. For share fields the
// first 32 bytes cover the full prefix even if a scalar straddles it.
fn head(s: &[u8]) -> &[u8] {
    &s[..s.len().min(32)]
}
pub fn validate_share_payload(p: &SharePayload) -> Result<(), ShareError> {
    fn bytes(s: &Option<String>) -> &[u8] {
        let prefix = head(s.as_deref().unwrap_or_default().as_bytes());
        &prefix[..k::bi_text_window(prefix).unwrap() as usize]
    }
    let mask = p.url.is_some() as u32 + 2 * p.png_bytes.is_some() as u32;
    let text = bytes(&p.text);
    match k::bi_share(
        bytes(&p.title),
        text,
        bytes(&p.url),
        head(p.png_bytes.as_deref().unwrap_or_default()),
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
