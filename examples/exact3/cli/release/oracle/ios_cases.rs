#![allow(dead_code, unused_imports)]
use exact_apple_stamp::{
    classify::{ClassifyRequest, DevelopmentHost, PlanClassification},
    host_manifest::{HostPackManifest, HostPartPin},
    plist::BundleOverrides,
    stamp::{SignBundle, StampRequest},
    SdkTarget, StampError, StepEvent,
};
use exact_diag::{ids, Applicability, Diagnostic, Fix};
use exact_op::{Arg, Outcome, Request};
use exact_toolchain_api::{DistributionProfile, HostEnvironment, ReleasePlatform, Target};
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
    static CASE:Cell<u32>=Cell::new(0);
    static APPLE:Cell<bool>=Cell::new(false);
    static EVENTS:RefCell<Vec<Value>>=RefCell::new(vec![]);
    static ROWS:RefCell<Vec<Value>>=RefCell::new(vec![]);
}
fn record(v: Value) {
    EVENTS.with_borrow_mut(|e| e.push(v));
}
fn current_target() -> Target {
    Target::MacArm64
}
fn detect_host_env(_: ReleasePlatform) -> HostEnvironment {
    record(json!("detect"));
    HostEnvironment::default()
}
fn load_host_metadata_for_plan(
    _: &Request,
    sdk: SdkTarget,
) -> Result<(HostPackManifest, Option<HostPartPin>), String> {
    record(json!(["metadata", sdk]));
    if CASE.get() == 1 {
        return Err("bad metadata".into());
    }
    Ok((HostPackManifest::default_for(sdk), None))
}
fn resolve_host_pack_for_stamp(
    _: &Request,
    sdk: SdkTarget,
) -> Result<(PathBuf, Option<String>, Option<HostPartPin>), String> {
    record(json!(["resolve", sdk]));
    if CASE.get() == 6 {
        return Err("missing pack".into());
    }
    Ok(("pack".into(), Some("commit".into()), None))
}
fn classification(sdk: SdkTarget, release: bool) -> PlanClassification {
    let blocked = release || matches!(CASE.get(), 4 | 5);
    let host = if release || CASE.get() == 11 {
        Value::Null
    } else {
        json!({
            "part":"ios-dev-host","host_id":"dev-λ\"","engine":"core","style_column":"s",
            "host_digest":"d","commit":"c","target":"ios"
        })
    };
    let reasons = if blocked && CASE.get() != 5 {
        json!([{"kind":"first","detail":"a\nλ"},{"kind":"second","detail":"b\""}])
    } else {
        json!([])
    };
    serde_json::from_value(json!({
        "flavor":if release{"release"}else{"development"},"sdk":sdk,"stampable":!blocked,
        "build_mode":if blocked {None}else{Some("local-stamp")},"plan_digest":"hash",
        "host":host,"native_reasons":reasons,"grants":["clipboard.write"],
        "entitlements":"<text>\n","privacy_manifest":"π","symbol_archive":null
    }))
    .unwrap()
}
fn classify(r: &ClassifyRequest) -> Result<PlanClassification, StampError> {
    let release = r.development_host.is_none();
    record(json!([
        "classify",
        release,
        r.sdk,
        r.overrides.version,
        r.overrides.bundle_id,
        r.overrides.build_number
    ]));
    match CASE.get() {
        2 => Err(StampError::new("stamp.compile-failed", "source λ")),
        3 => Err(StampError::new("stamp.bad-version", "bad version")),
        _ => Ok(classification(r.sdk, release)),
    }
}
struct Product {
    signed: bool,
    unpinned_host_pack: bool,
}
struct Record {
    steps: Vec<String>,
}
struct Stamped {
    classification: PlanClassification,
    product: Product,
    bundle_path: PathBuf,
    entitlements_path: PathBuf,
    cohort_path: PathBuf,
    product_path: PathBuf,
    build_record_path: PathBuf,
    build_record: Record,
}
fn stamp_with_signer(
    r: &StampRequest,
    _: impl FnMut(StepEvent),
    signer: Option<&SignBundle>,
) -> Result<Stamped, StampError> {
    record(json!([
        "stamp",
        r.out_dir,
        r.host_pack_dir,
        r.expected_commit,
        r.allow_unpinned_host_pack,
        r.sdk,
        signer.is_some(),
        r.bundle_id_override,
        r.version_override,
        r.build_number_override
    ]));
    match CASE.get() {
        7 => return Err(StampError::new("stamp.signing", "bad signer")),
        8 => return Err(StampError::new("stamp.publication", "bad stamp")),
        _ => {}
    }
    Ok(Stamped {
        classification: classification(r.sdk, false),
        product: Product {
            signed: signer.is_some(),
            unpinned_host_pack: r.allow_unpinned_host_pack,
        },
        bundle_path: r.out_dir.join("λ.app"),
        entitlements_path: "ent".into(),
        cohort_path: "cohort".into(),
        product_path: "product".into(),
        build_record_path: "record".into(),
        build_record: Record {
            steps: vec!["assemble".into()],
        },
    })
}
fn sign_bundle(
    _: &Path,
    _: &Path,
    _: impl FnOnce(&mut std::process::Command) -> std::io::Result<std::process::ExitStatus>,
) -> Result<(), StampError> {
    unreachable!()
}
fn emit_step_event(_: &StepEvent) {
    unreachable!()
}
include!("stock_ios.rs");
include!("typed_ios.rs");
fn trial(
    f: fn(&Request, DistributionProfile, bool) -> Outcome,
    r: &Request,
    p: DistributionProfile,
    release: bool,
) -> Value {
    let result = f(r, p, release);
    json!([EVENTS.take(), result.result, result.text, result.findings])
}
fn main() {
    for i in 0..48 {
        let case = i % 12;
        CASE.set(case);
        APPLE.set(i < 24);
        let release = (12..24).contains(&i);
        let plan = i >= 36 || i == 12 || i == 16;
        let unsigned = (24..36).contains(&i) && case != 9;
        let arg = |s: &str| Some(Arg::String(s.to_owned()));
        let r = Request {
            verb: "build",
            host: Some("ios"),
            target: None,
            argv: vec![],
            cwd: "app".into(),
            flags: [
                ("plan", plan),
                ("unsigned", unsigned),
                ("allow-unpinned-host-pack", i % 2 == 0),
            ]
            .into(),
            args: [
                (
                    "sdk",
                    match case {
                        10 => arg("bad"),
                        0 => None,
                        _ => arg("SIM"),
                    },
                ),
                ("out", if i % 2 == 0 { None } else { arg("other") }),
                ("bundle-id", arg("id")),
                ("version", arg("3.0.1")),
                ("build-number", arg("99")),
            ]
            .into(),
        };
        let profile = DistributionProfile::ALL[(i % 5) as usize];
        let stock = trial(stock_ios, &r, profile, release);
        let actual = trial(build_ios, &r, profile, release);
        assert_eq!(stock, actual, "case {i}");
        println!("{}", json!([i, stock, ROWS.take()]));
    }
}
