#![allow(dead_code, unused_imports)]
use exact_diag::{ids, Applicability, Diagnostic, Fix};
use exact_op::{Arg, Outcome, Request};
use exact_toolchain_api::{
    plan_host_target, DistributionProfile, HostEnvironment, ReleasePlatform, Target,
};
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
};
mod parse;
use parse::Reader;
mod k {
    include!(env!("XCLI_BINDINGS"));
}
thread_local! {
    static CASE:Cell<usize>=Cell::new(0);
    static EVENTS:RefCell<Vec<Value>>=RefCell::new(vec![]);
    static ROWS:RefCell<Vec<Value>>=RefCell::new(vec![]);
}
fn current_target() -> Target {
    Target::MacArm64
}
fn detect_host_env(_: ReleasePlatform) -> HostEnvironment {
    EVENTS.with_borrow_mut(|e| e.push(json!("probe")));
    HostEnvironment {
        has_xcode: CASE.get() != 2,
        ..Default::default()
    }
}
fn macos_build_refusal(_: &Path, _: u32) -> Outcome {
    Outcome::new(json!("presentation"), "mapped")
}
mod exact_macos {
    use super::*;
    pub struct MacosBuildOptions {
        pub release: bool,
        pub unsigned: bool,
        pub out_dir: Option<PathBuf>,
        pub bundle_id_override: Option<String>,
        pub version_override: Option<String>,
        pub build_number_override: Option<String>,
        pub signing_identity: Option<String>,
    }
    pub mod package {
        use super::*;
        pub struct ReleaseOptions<'a> {
            pub dmg: bool,
            pub notary_profile: Option<&'a str>,
            pub host_pack: Option<&'a Path>,
            pub export_host_pack: bool,
        }
    }
    pub mod build {
        use super::*;
        pub enum BuildError {
            Admission(String),
            Presentation(Box<u32>),
            Tool(String),
        }
        pub struct App {
            pub bundle: PathBuf,
            pub dsym_archive: Option<PathBuf>,
            pub plan_digest: String,
            pub hardened_runtime: bool,
            pub signed: bool,
        }
        pub struct Package {
            pub dmg: PathBuf,
            pub dmg_bytes: u64,
            pub hardened_runtime: bool,
        }
        pub fn build_artifacts(
            cwd: &Path,
            opts: &MacosBuildOptions,
            p: &package::ReleaseOptions,
        ) -> Result<(App, Option<Package>), BuildError> {
            EVENTS.with_borrow_mut(|e| {
                e.push(json!([
                    cwd,
                    opts.release,
                    opts.unsigned,
                    opts.out_dir,
                    opts.bundle_id_override,
                    opts.version_override,
                    opts.build_number_override,
                    opts.signing_identity,
                    p.dmg,
                    p.notary_profile,
                    p.host_pack,
                    p.export_host_pack
                ]))
            });
            match CASE.get() {
                3 => Err(BuildError::Admission("bad app".into())),
                4 => Err(BuildError::Presentation(Box::new(5))),
                5 => Err(BuildError::Tool("failed".into())),
                _ => Ok((
                    App {
                        bundle: "out/λ.app".into(),
                        dsym_archive: opts.release.then(|| "x.dSYM".into()),
                        plan_digest: "digest".into(),
                        hardened_runtime: !p.dmg,
                        signed: !opts.unsigned,
                    },
                    p.dmg.then(|| Package {
                        dmg: "app.dmg".into(),
                        dmg_bytes: u64::MAX,
                        hardened_runtime: true,
                    }),
                )),
            }
        }
    }
}
include!("stock_mac.rs");
include!("typed_mac.rs");
fn main() {
    let mut total = 0;
    for i in 0..65 {
        let case = i % 16;
        CASE.set(case);
        let release = (16..64).contains(&i);
        let plan = (48..64).contains(&i) || i == 18;
        let dmg = matches!(case, 6 | 8 | 9 | 10 | 11);
        let unsigned = case == 7 || i == 16 || i == 64;
        let identity = match case {
            7 | 8 | 9 | 10 | 11 => Some("ID"),
            12 => Some("-"),
            13 => Some(""),
            _ => None,
        };
        let notary = match case {
            9 => Some("  "),
            10 | 11 | 14 => Some("  λ\t"),
            _ => None,
        };
        let hostpack = matches!(case, 1 | 15);
        let export = matches!(case, 6 | 15);
        let profile = if case == 11 {
            DistributionProfile::Play
        } else {
            DistributionProfile::Direct
        };
        let arg = |s: &str| Arg::String(s.to_owned());
        let request = Request {
            verb: "build",
            host: Some("macos"),
            target: None,
            argv: vec![],
            cwd: "app".into(),
            flags: [
                ("plan", plan),
                ("unsigned", unsigned),
                ("allow-unpinned-host-pack", i == 32),
                ("export-host-pack", export),
            ]
            .into(),
            args: [
                ("sign-identity", identity.map(arg)),
                ("notary-profile", notary.map(arg)),
                ("host-pack", hostpack.then(|| arg("pack"))),
                ("out", Some(arg("out"))),
                ("bundle-id", Some(arg("id"))),
                ("version", Some(arg("3"))),
                ("build-number", Some(arg("5"))),
            ]
            .into(),
        };
        let mut trial =
            |f: fn(&Request, DistributionProfile, bool, bool, Option<&str>) -> Outcome| {
                let out = f(
                    &request,
                    profile,
                    release,
                    dmg,
                    identity.filter(|s| !s.is_empty()),
                );
                json!([EVENTS.take(), out.result, out.text, out.findings])
            };
        let stock = trial(stock_mac);
        let actual = trial(build_macos);
        assert_eq!(stock, actual, "case {i}");
        total += 1;
        println!("{}", json!([i, stock, ROWS.take()]));
    }
}
