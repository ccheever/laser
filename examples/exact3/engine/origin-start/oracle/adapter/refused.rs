use super::{k, tags};
use exact_collection_door::OriginRefusal;
use exact_partition_writer::Refused;
use std::fmt;
use std::path::{Path, PathBuf};
#[derive(Clone, Debug, PartialEq)]
pub struct StartRefused {
    pub name: String,
    pub path: PathBuf,
    pub why: Why,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    Envelope(String),
    NoAppId,
    Catalog(String),
    Engine(String),
    AccountDirectory,
    AccountSource(String),
    Store(Refused),
    Descriptor,
    OtherApp { app: Box<str>, name: Box<str> },
    Relative,
    AccountKey,
    Silent,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retry {
    Later,
    Never,
}
impl Why {
    pub(crate) fn from_code(code: u32, name: &str) -> Self {
        match code {
            305 => Self::Store(Refused::Partition(OriginRefusal::ProductLinks {
                name: name.into(),
            })),
            2 => Self::NoAppId,
            5 => Self::AccountDirectory,
            10 => Self::Relative,
            11 => Self::AccountKey,
            12 => Self::Silent,
            _ => unreachable!("unexpected refusal {code}"),
        }
    }
    pub fn product_links(name: &str) -> Self {
        Self::from_code(k::ost_decode(true).unwrap(), name)
    }
}
impl StartRefused {
    pub fn envelope(path: &Path, error: exact_plan::collection::Error) -> Self {
        let named = match &error {
            exact_plan::collection::Error::ProductLinks { name } => Some(name.as_str()),
            _ => None,
        };
        let (name, why) = match k::ost_decode(named.is_some()).unwrap() {
            1 => (String::new(), Why::Envelope(error.to_string())),
            code => {
                let n = named.unwrap();
                (n.into(), Why::from_code(code, n))
            }
        };
        Self {
            name,
            path: path.to_owned(),
            why,
        }
    }
    pub fn message(&self) -> String {
        let (kind, family, code, _) = tags::tags(&self.why);
        let (detail, app) = tags::text(&self.why);
        let cap = k::ost_capacity(
            super::width(self.name.len()),
            super::width(detail.len()),
            super::width(app.len()),
        )
        .unwrap();
        assert_ne!(cap, 2, "message exceeds the K slice ABI");
        let mut dst = vec![0; usize::try_from(cap).unwrap()];
        let n = k::ost_message(
            kind,
            family,
            code,
            self.name.as_bytes(),
            detail.as_bytes(),
            app.as_bytes(),
            &mut dst,
        )
        .unwrap();
        assert_ne!(n, 0);
        dst.truncate(usize::try_from(n).unwrap());
        String::from_utf8(dst).unwrap()
    }
    pub fn retry(&self) -> Retry {
        let (kind, family, code, cause) = tags::tags(&self.why);
        match k::ost_retry(kind, family, code, cause).unwrap() {
            true => Retry::Later,
            false => Retry::Never,
        }
    }
}
impl fmt::Display for StartRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}
