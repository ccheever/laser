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
        let mut template = [0; 160];
        let n = k::ost_plan(kind, family, code, &mut template).unwrap();
        assert_ne!(n, 0);
        let plan = &template[..usize::try_from(n).unwrap()];
        let name = if k::ost_needs(plan, 1).unwrap() {
            self.name.as_str()
        } else {
            ""
        };
        let (detail, app) = if k::ost_needs(plan, 2).unwrap() {
            tags::text(&self.why)
        } else {
            ("".into(), "")
        };
        let len = |s: &str| u64::try_from(s.len()).unwrap();
        let cap = k::ost_capacity(plan, len(name), len(&detail), len(app)).unwrap();
        assert_ne!(cap, 0, "refusal size overflow");
        let mut dst = vec![0; usize::try_from(cap).unwrap()];
        if k::ost_segmented(cap).unwrap() {
            let fields = [name.as_bytes(), detail.as_bytes(), app.as_bytes()];
            let (mut pos, mut written) = (0, 0);
            while pos < n {
                let rest = &mut dst[written..];
                let window = rest.len().min(template.len());
                let request = k::ost_piece(plan, pos, &mut rest[..window]).unwrap();
                match request {
                    1..=3 => {
                        let field = fields[usize::try_from(request - 1).unwrap()];
                        super::copy_chunks(field, &mut rest[..field.len()]);
                        written += field.len();
                        pos += 1;
                    }
                    5.. => {
                        written += usize::try_from(request - 4).unwrap();
                        pos += request - 4;
                    }
                    _ => unreachable!("invalid message request"),
                }
            }
            assert_eq!(written, dst.len());
        } else {
            let count = k::ost_message(
                kind,
                family,
                code,
                name.as_bytes(),
                detail.as_bytes(),
                app.as_bytes(),
                &mut dst,
            )
            .unwrap();
            assert_eq!(u64::from(count), cap);
        }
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
