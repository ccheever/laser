use super::{driver, json, refuse, view, Result};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
};
#[derive(Default, Debug, Clone, PartialEq)]
struct Plan {
    env: Option<PathBuf>,
    status: u32,
    probes: u32,
    read: Option<(PathBuf, String, String)>,
}
thread_local! {static PLAN:RefCell<Plan>=RefCell::default();}
fn setting() -> Option<PathBuf> {
    PLAN.with(|f| {
        let mut s = f.borrow_mut();
        s.probes += 1;
        s.env.clone()
    })
}
#[derive(Clone, Copy)]
struct Deadline;
impl Deadline {
    fn run<T>(self, _: &str, read: impl FnOnce() -> Result<T>) -> Result<T> {
        read()
    }
}
fn read_ca_bundle(path: &Path, object: &str, fix: &str, _: Deadline) -> Result<Vec<u8>> {
    let status = PLAN.with(|f| {
        let mut s = f.borrow_mut();
        assert!(s
            .read
            .replace((path.into(), object.into(), fix.into()))
            .is_none());
        s.status
    });
    match status {
        0 => Ok(vec![42]),
        1 => Err(refuse("toolchain.origin-timeout", "expired")),
        _ => Err(ca_refusal("toolchain.origin-tls", "bad bundle".into(), fix)),
    }
}
include!("roots_reference.rs");
fn compare(url: &str, mac: bool, explicit: Option<&str>, env: Option<&str>, status: u32) {
    let plan = Plan {
        env: env.map(Into::into),
        status,
        ..Default::default()
    };
    let reset = || PLAN.with(|f| *f.borrow_mut() = plan.clone());
    let trace = || PLAN.with(|f| f.borrow().clone());
    let path = explicit.map(Path::new);
    reset();
    let expected = view(if url.starts_with("https://") {
        build_tls_config(path, "label", Deadline, mac)
    } else {
        Ok(None)
    });
    let before = trace();
    reset();
    let actual = view(driver::roots(
        url,
        "label",
        path,
        mac,
        setting,
        |p, o, f| read_ca_bundle(&p, &o, &f, Deadline),
    ));
    assert_eq!(actual, expected);
    assert_eq!(before, trace());
    let (tag, reason, remedy) = match &expected {
        Ok(None) => (0, "", None),
        Ok(Some(_)) => (1, "", None),
        Err((code, s, f)) => {
            let tag = if *code == "toolchain.origin-timeout" {
                3
            } else if s == "bad bundle" {
                4
            } else {
                2
            };
            (tag, s.as_str(), f.as_ref())
        }
    };
    println!(
        "{}",
        json!([
            "roots",
            url,
            mac,
            explicit,
            env,
            status,
            before.probes,
            before.read,
            tag,
            reason,
            remedy
        ])
    );
}
pub fn cases() {
    for mac in [false, true] {
        for file in [None, Some(""), Some("A/explícit.pem")] {
            for env in [None, Some(""), Some("store.pem")] {
                compare("http://127.0.0.1/a", mac, file, env, 0);
                for status in 0..3 {
                    compare("https://example.org/a", mac, file, env, status);
                }
            }
        }
    }
}
