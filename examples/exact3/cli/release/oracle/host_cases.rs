#![allow(dead_code, unused_imports)]
use exact_apple_stamp::{
    host_manifest::{HostPackManifest, HostPartPin, HOST_MANIFEST_REL_PATH},
    SdkTarget, StepEvent,
};
use exact_op::{Arg, Request};
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    ffi::OsString,
    hint::black_box,
    path::{Path, PathBuf},
    time::Instant,
};

mod k {
    include!(env!("XCLI_BINDINGS"));
}
mod stock {
    use super::*;
    include!("stock_host.rs");
}
mod typed {
    use super::*;
    include!("typed_host.rs");
}
thread_local! {
    static INPUT:Cell<u32>=Cell::new(0);
    static LOG:RefCell<Vec<Value>>=RefCell::new(vec![]);
    static STEPS:RefCell<Vec<Value>>=RefCell::new(vec![]);
    static BENCH:Cell<bool>=Cell::new(false);
}
fn log(f: impl FnOnce() -> Value) {
    if !BENCH.get() {
        LOG.with_borrow_mut(|l| l.push(f()))
    }
}
fn record(a: &[u32], f: u64, w: &[u32; 4], t: &str) {
    if !BENCH.get() {
        STEPS.with_borrow_mut(|l| l.push(json!([a, f.to_string(), w, t])))
    }
}
fn toolchain_root() -> Option<OsString> {
    log(|| json!("root"));
    match INPUT.get() & 3 {
        0 => None,
        1 => Some("/".into()),
        _ => Some("cache/core".into()),
    }
}
fn probe(path: &Path) -> bool {
    log(|| json!(["probe", path]));
    let flag = if path.ends_with(HOST_MANIFEST_REL_PATH) {
        32
    } else {
        16
    };
    INPUT.get() & flag != 0
}
fn load_metadata(path: &Path) -> Result<HostPackManifest, String> {
    log(|| json!(["load", path]));
    if INPUT.get() & 64 != 0 {
        return Err("load failed".to_owned());
    }
    let mut m = HostPackManifest::default_for(SdkTarget::Device);
    m.commit = path.to_string_lossy().into_owned();
    Ok(m)
}
fn emit_step_event(e: &StepEvent) {
    log(|| {
        let mut event = e.clone();
        event.elapsed_ms = event.elapsed_ms.map(|_| 11);
        json!(event)
    })
}
mod exact_toolchain {
    use super::*;
    pub use exact_toolchain_api::{Component, Installed, Manifest, Part, Use};
    pub fn manifest(root: &Path) -> Result<Manifest, String> {
        log(|| json!(["manifest", root]));
        if INPUT.get() & 4 != 0 {
            return Err("core failed".into());
        }
        let mut m = Manifest {
            version: 1,
            commit: "revision".into(),
            target: "host".into(),
            files: BTreeMap::new(),
            component: Component::Core,
            parts: BTreeMap::new(),
        };
        if INPUT.get() & 8 != 0 {
            for (name, hash) in [("ios-dev-host", "dev_hash"), ("ios-sim-host", "sim_hash")] {
                m.parts.insert(
                    name.into(),
                    Part {
                        sha256: hash.into(),
                        archive_bytes: u64::MAX,
                    },
                );
            }
        }
        Ok(m)
    }
    pub fn install_core_parts(
        root: &Path,
        core: &Manifest,
        usage: Use,
        app: &Path,
    ) -> Result<BTreeMap<String, Installed>, String> {
        log(|| json!(["install", root, core.commit, format!("{usage:?}"), app]));
        if INPUT.get() & 128 != 0 {
            return Err("install failed".into());
        }
        let mut entries = BTreeMap::new();
        if INPUT.get() & 256 != 0 {
            for (name, dir) in [("ios-dev-host", "device"), ("ios-sim-host", "sim")] {
                entries.insert(
                    name.into(),
                    Installed {
                        directory: dir.into(),
                        fetched_bytes: match INPUT.get() >> 9 {
                            0 => 0,
                            1 => 1,
                            _ => u64::MAX,
                        },
                    },
                );
            }
        }
        Ok(entries)
    }
}
fn cases() -> Vec<(Request, SdkTarget, bool, u32)> {
    let mut rows = vec![];
    for sdk in [SdkTarget::Device, SdkTarget::Simulator] {
        for stamp in [false, true] {
            for explicit in [None, Some("packs/é"), Some("/absolute"), Some("")] {
                for bits in [
                    0, 1, 2, 6, 10, 18, 26, 34, 42, 58, 41, 74, 90, 106, 122, 130, 258, 266, 778,
                    1290,
                ] {
                    if explicit.is_some() && !matches!(bits, 0 | 2 | 6 | 74) {
                        continue;
                    }
                    rows.push((
                        Request {
                            verb: "build",
                            host: Some("ios".into()),
                            target: None,
                            flags: BTreeMap::new(),
                            args: [("host-pack", explicit.map(|s| Arg::String(s.into())))].into(),
                            argv: vec![],
                            cwd: "project".into(),
                        },
                        sdk,
                        stamp,
                        bits,
                    ));
                }
            }
        }
    }
    rows
}
fn main() {
    let cases = cases();
    if let Some(mode) = std::env::args().nth(1) {
        BENCH.set(true);
        let typed = mode == "adapter";
        let start = Instant::now();
        for _ in 0..32 {
            for (request, sdk, stamp, bits) in &cases {
                INPUT.set(*bits);
                if *stamp {
                    let f = if typed {
                        typed::resolve_host_pack_for_stamp
                    } else {
                        stock::resolve_host_pack_for_stamp
                    };
                    let _ = black_box(f(black_box(request), *sdk));
                } else {
                    let f = if typed {
                        typed::load_host_metadata_for_plan
                    } else {
                        stock::load_host_metadata_for_plan
                    };
                    let _ = black_box(f(black_box(request), *sdk));
                }
            }
        }
        println!("{} {}", start.elapsed().as_nanos(), cases.len() * 32);
        return;
    }
    for (req, sdk, stamp, bits) in cases {
        INPUT.set(bits);
        let trace = || LOG.with_borrow_mut(std::mem::take);
        let (answer, actions) = if stamp {
            let stock = stock::resolve_host_pack_for_stamp(&req, sdk);
            let actions = trace();
            let typed = typed::resolve_host_pack_for_stamp(&req, sdk);
            assert_eq!(stock, typed, "{bits} {sdk:?}");
            (json!(stock), actions)
        } else {
            let stock = stock::load_host_metadata_for_plan(&req, sdk);
            let actions = trace();
            let typed = typed::load_host_metadata_for_plan(&req, sdk);
            assert_eq!(stock, typed, "{bits} {sdk:?}");
            (json!(stock.map(|(m, pin)| (m.commit, m.sdk, pin))), actions)
        };
        assert_eq!(actions, trace(), "{bits} {sdk:?}");
        let steps = STEPS.with_borrow_mut(std::mem::take);
        println!(
            "{}",
            json!([
                stamp,
                sdk == SdkTarget::Simulator,
                req.string("host-pack"),
                bits,
                answer,
                actions,
                steps
            ])
        );
    }
}
