use super::{driver, hex, json, refuse, view, Refusal, Result};
use ::std::{
    cell::RefCell,
    ffi::OsString,
    path::{Path, PathBuf},
};
use exact_toolchain::release::{HEAD_FILE, HEAD_LIMIT, RECORD_LIMIT};
const LIMIT: u64 = 512 * 1024 * 1024;
#[derive(Default)]
struct Script {
    outcomes: u64,
    name: String,
    op: u32,
    limit: Option<u64>,
    missing: Option<&'static str>,
    bounds: Option<&'static str>,
    exact: Option<bool>,
    keys: Vec<String>,
    env: [Option<OsString>; 2],
}
thread_local! {static STATE:RefCell<Script>=RefCell::default();}
mod std {
    pub mod env {
        pub fn var_os(k: &str) -> Option<super::super::OsString> {
            super::super::env(k)
        }
    }
}
fn env(key: &str) -> Option<OsString> {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.keys.push(key.to_string());
        s.env[match key {
            "EXACT_TOOLCHAIN_CA_BUNDLE" => 0,
            "CURL_CA_BUNDLE" => 1,
            _ => unreachable!(),
        }]
        .clone()
    })
}
fn answer() -> Result<Option<Vec<u8>>> {
    STATE.with(|s| match s.borrow().outcomes {
        0 => Ok(Some(vec![1; 3])),
        1 => Err(Refusal::with_remedy("failed", "read", "retry")),
        2 => Ok(None),
        _ => unreachable!(),
    })
}
struct Directory;
impl Directory {
    fn read<T>(&self, object: &str, read: impl FnOnce(&()) -> Result<T>) -> Result<T> {
        STATE.with(|s| s.borrow_mut().name = object.to_owned());
        read(&())
    }
}
mod release {
    use super::*;
    pub fn read_at(_: &(), p: &Path, n: u64, k: &str, missing: &'static str) -> Result<Vec<u8>> {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            assert_eq!(p, Path::new(&s.name));
            assert_eq!(k, "head");
            s.op = 1;
            s.limit = Some(n);
            s.missing = Some(missing)
        });
        answer().map(Option::unwrap)
    }
    pub fn read_record(_: &(), p: &Path) -> Result<Vec<u8>> {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.op = 3;
            assert_eq!(s.name, format!("commits/{}", p.display()))
        });
        answer().map(Option::unwrap)
    }
    pub fn read_blob(_: &(), hash: &str, n: Option<u64>) -> Result<Vec<u8>> {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.op = 4;
            s.exact = Some(n.is_some());
            s.limit = n;
            assert_eq!(s.name, super::blob_name(hash))
        });
        answer().map(Option::unwrap)
    }
}
mod local {
    use super::*;
    pub fn read_confined_optional(
        _: &(),
        p: &Path,
        n: u64,
        bounds: &'static str,
    ) -> Result<Option<Vec<u8>>> {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            assert_eq!(p, Path::new(&s.name));
            s.op = 2;
            s.limit = Some(n);
            s.bounds = Some(bounds)
        });
        answer()
    }
}
fn blob_name(hash: &str) -> String {
    exact_toolchain::release::blob_path(hash)
        .to_str()
        .unwrap()
        .to_owned()
}
struct Download<'a>(&'a str);
impl Download<'_> {
    fn record(
        &self,
        op: u32,
        name: &str,
        n: u64,
        label: &str,
        missing: &'static str,
        bounds: &'static str,
    ) {
        assert_eq!(label, self.0);
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.op = op;
            s.name = name.to_owned();
            s.limit = Some(n);
            s.missing = Some(missing);
            s.bounds = Some(bounds)
        });
    }
    fn get(
        &self,
        name: &str,
        n: u64,
        label: &str,
        missing: &'static str,
        bounds: &'static str,
    ) -> Result<Vec<u8>> {
        self.record(5, name, n, label, missing, bounds);
        answer().map(Option::unwrap)
    }
    fn get_optional(
        &self,
        name: &str,
        n: u64,
        label: &str,
        missing: &'static str,
        bounds: &'static str,
    ) -> Result<Option<Vec<u8>>> {
        self.record(6, name, n, label, missing, bounds);
        answer()
    }
}
enum Origin<'a> {
    Directory(Directory),
    Url(Download<'a>),
}
include!("route_reference.rs");
fn route(kind: u32, remote: bool, amount: Option<u64>, status: u64) {
    let label = ["head", "", "", "trust", "catalog", "record", "archive"][kind as usize];
    let value = match kind {
        0 => String::new(),
        3 => "root.bin".into(),
        4 | 6 => "f".repeat(64),
        5 => "c.json".into(),
        _ => unreachable!(),
    };
    let origin = if remote {
        Origin::Url(Download(label))
    } else {
        Origin::Directory(Directory)
    };
    STATE.with(|s| {
        *s.borrow_mut() = Script {
            outcomes: status,
            ..Default::default()
        }
    });
    let a = view(match kind {
        0 => origin.head().map(Some),
        3 => origin.optional_trust(&value, amount.unwrap()),
        4 => origin.optional_catalog_page(&value, amount.unwrap()),
        5 => origin.record(&value).map(Some),
        6 => origin.archive(&value, amount).map(Some),
        _ => unreachable!(),
    });
    let mut called = 0;
    let b = view(driver::route(
        kind,
        &value,
        remote,
        amount,
        |op, name, actual_label, n, missing, bounds, exact| {
            assert_eq!(actual_label, label);
            called += 1;
            STATE.with(|s| {
                let s = s.borrow();
                assert_eq!(op, s.op);
                assert_eq!(name, s.name);
                if let Some(x) = s.limit {
                    assert_eq!(n, x);
                }
                if let Some(x) = s.missing {
                    assert_eq!(missing, x);
                }
                if let Some(x) = s.bounds {
                    assert_eq!(bounds, x);
                }
                if let Some(x) = s.exact {
                    assert_eq!(exact, x);
                }
            });
            answer()
        },
    ));
    assert_eq!(called, 1);
    assert_eq!(a, b, "route {kind} {remote} {amount:?} {status}");
    let tag = match a {
        Ok(_) => 0,
        Err(("failed", _, _)) => 1,
        Err(("toolchain.archive-size", _, _)) => 2,
        _ => unreachable!(),
    };
    STATE.with(|s| {
        let s = s.borrow();
        let missing = s.missing.map(|t| match t {
            "toolchain.offline" => 1,
            "toolchain.trust-unavailable" => 2,
            "toolchain.record-invalid" => 3,
            "toolchain.archive-unavailable" => 4,
            _ => unreachable!(),
        });
        let bounds = s.bounds.map(|t| match t {
            "toolchain.head-invalid" => 1,
            "toolchain.trust-invalid" => 2,
            "toolchain.record-invalid" => 3,
            "toolchain.archive-size" => 4,
            "toolchain.archive-truncated" => 5,
            _ => unreachable!(),
        });
        println!(
            "{}",
            json!([
                "route", kind, remote, amount, status, s.op, s.limit, missing, bounds, s.exact, tag
            ])
        );
    });
}
pub fn cases() {
    for remote in [false, true] {
        for (kind, n) in [
            (0, None),
            (3, Some(0)),
            (4, Some(u64::MAX)),
            (5, None),
            (6, None),
            (6, Some(0)),
            (6, Some(3)),
            (6, Some(4)),
        ] {
            for status in 0..=if kind == 3 || kind == 4 { 2 } else { 1 } {
                route(kind, remote, n, status)
            }
        }
    }
    for allow in [true, false] {
        for dev in [true, false] {
            let held = driver::Binding::new(true, allow, dev);
            assert_eq!(held.check(true), (allow, dev));
        }
    }
    let owner = driver::Binding::new(false, false, false);
    let worker = driver::Binding::new(false, false, false);
    drop(owner);
    assert_eq!(worker.check(false), (false, false));
    use ::std::os::unix::ffi::OsStrExt;
    let spelling = Path::new(::std::ffi::OsStr::from_bytes(b"/abc//\xff/"));
    assert_eq!(driver::source_path(spelling).as_os_str(), spelling.as_os_str());
    let policy = TransportPolicy::current();
    let flags = driver::policy(cfg!(debug_assertions), false);
    assert_eq!(flags & 1 != 0, policy.allow_loopback_http);
    assert_eq!(flags & 2 != 0, policy.allow_dev_ca_bundle);
    for enable in [false, true] {
        for a in [None, Some(""), Some("one")] {
            for b in [None, Some("two")] {
                let vars = [a.map(Into::into), b.map(Into::into)];
                STATE.with(|s| {
                    *s.borrow_mut() = Script {
                        env: vars,
                        ..Default::default()
                    }
                });
                let orig = TransportPolicy {
                    allow_dev_ca_bundle: enable,
                    allow_loopback_http: false,
                }
                .dev_ca_bundle();
                let keys = STATE.with(|s| ::std::mem::take(&mut s.borrow_mut().keys));
                assert_eq!(orig, driver::dev_bundle(enable, env));
                STATE.with(|s| assert_eq!(keys, s.borrow().keys));
                println!("{}", json!(["ca", enable, a, b, keys.len(), orig]));
            }
        }
    }
}
