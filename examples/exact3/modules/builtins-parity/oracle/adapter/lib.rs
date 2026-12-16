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
                    .get(k::bi_parse_backend(s.as_bytes()).unwrap() as usize)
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
        let mut token = [0];
        match k::bi_acquire(&mut self.0, &mut token).unwrap() {
            0 => None,
            1 => Some(token[0]),
            2 => panic!("attempt to add with overflow"),
            3 => panic!("wake storage exceeds K capacity"),
            size => {
                let mut next = vec![0; size as usize];
                let value = k::bi_retry(&self.0, &mut next).unwrap();
                self.0 = next;
                Some(value)
            }
        }
    }
    pub fn release(&mut self, token: u64) -> bool {
        k::bi_wake(&mut self.0, 4, token).unwrap() != 0
    }
    pub fn destroy(&mut self) {
        k::bi_wake(&mut self.0, 5, 0).unwrap();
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
                Ok(Field(k::bi_field_index(s).unwrap() as u64))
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
