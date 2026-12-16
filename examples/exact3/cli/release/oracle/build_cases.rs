#![allow(dead_code, unused_imports)]
use exact_diag::{ids, Applicability, Diagnostic, Fix};
use exact_op::{Arg, Artifact, Outcome, Request, Verdict};
use exact_toolchain_api::{
    plan_host_target, DistributionProfile, HostEnvironment, ReleasePlatform, Target, TARGET,
};
use serde_json::{json, Value};
use std::{
    cell::Cell,
    hint::black_box,
    path::{Path, PathBuf},
};
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod parse;
use crate::{bridge::library as k, parse::Reader};

// The handler bodies are unmodified apart from the stock function
// name. Mock only platform calls. Check each outgoing argument.
thread_local! {
    static TAG:Cell<&'static str>=const{Cell::new(TARGET)};
    static FACT:Cell<u32>=const{Cell::new(0)};
}
fn current_target() -> Target {
    Target::parse(TAG.get()).unwrap_or(Target::MacArm64)
}
fn detect_host_env(p: ReleasePlatform) -> HostEnvironment {
    assert!(matches!(p, ReleasePlatform::Android | ReleasePlatform::Windows));
    HostEnvironment {
        has_android_sdk: p == ReleasePlatform::Android && FACT.get() != 0,
        ..Default::default()
    }
}
fn build_ios(_r: &Request, profile: DistributionProfile, release: bool) -> Outcome {
    Outcome::new(json!(["ios", profile, release]), "ios")
}
fn build_macos(
    _r: &Request,
    profile: DistributionProfile,
    release: bool,
    dmg: bool,
    identity: Option<&str>,
) -> Outcome {
    Outcome::new(json!(["macos", profile, release, dmg, identity]), "macos")
}
fn build_android(
    _r: &Request,
    release: bool,
    profile: DistributionProfile,
    mode: Value,
) -> Result<Outcome, String> {
    if FACT.get() == 2 {
        return Err("builder failed λ".into());
    }
    Ok(Outcome::new(
        json!(["android", profile, release, mode]),
        "android",
    ))
}
mod build_why {
    pub fn revision() -> Result<String, String> {
        if super::FACT.get() == 1 {
            Err("revision refused".into())
        } else {
            Ok("rev-λ".into())
        }
    }
}
struct Reply {
    verdict: Verdict,
    text: String,
    findings: Vec<Diagnostic>,
    artifacts: Vec<Artifact>,
}
fn publish_web(options: &exact_static_web::Build, toolchain: &str) -> Reply {
    assert_eq!(toolchain, "rev-λ");
    assert!(options.fragment.is_none());
    assert_eq!(options.app, Path::new("app"));
    let text = format!("{} {}", options.development, options.out.display());
    Reply {
        verdict: if FACT.get() == 2 {
            Verdict::Findings
        } else {
            Verdict::Pass
        },
        text,
        findings: vec![Diagnostic::new(ids::CHECK_FINDING, "test finding")],
        artifacts: vec![Artifact {
            path: options.out.display().to_string(),
            revision: "rev".into(),
            bytes: 8192,
        }],
    }
}
include!("original_build.rs");
include!("build.rs");
fn req(
    host: Option<&'static str>,
    profile: Option<&str>,
    plan: bool,
    release: bool,
    mac: u32,
    identity: Option<&str>,
    out: Option<&str>,
) -> Request {
    let value = |s: &str| Some(Arg::String(s.to_owned()));
    Request {
        verb: "build",
        host,
        target: None,
        flags: [
            ("plan", plan),
            ("release", release),
            ("dmg", mac & 1 != 0),
            ("export-host-pack", mac & 2 != 0),
        ]
        .into(),
        args: [
            ("profile", profile.and_then(value)),
            (
                "notary-profile",
                if mac & 4 != 0 { value("x") } else { None },
            ),
            ("sign-identity", identity.and_then(value)),
            ("out", out.and_then(value)),
        ]
        .into(),
        cwd: "app".into(),
        argv: vec![],
    }
}
fn cases() -> Vec<(&'static str, u32, Request)> {
    let mut rows = vec![];
    for host in [
        None,
        Some("web"),
        Some("ios"),
        Some("macos"),
        Some("android"),
        Some("windows"),
        Some("Web"),
        Some(""),
    ] {
        for raw in [
            None,
            Some("AppStore"),
            Some("PLAY"),
            Some("enterprise"),
            Some("appdrop"),
            Some("direct"),
            Some("\u{3dc77}\n\""),
        ] {
            for release in [false, true] {
                rows.push((TARGET, 1, req(host, raw, true, release, 0, None, None)));
            }
        }
        for (flags, identity) in [
            (1, None),
            (2, None),
            (4, None),
            (0, Some("")),
            (1, Some("\n\u{2004}π x\u{3000}")),
            (0, Some("\u{2028} \t")),
        ] {
            rows.push((
                TARGET,
                0,
                req(host, None, false, false, flags, identity, None),
            ));
        }
        rows.push((
            TARGET,
            1,
            req(host, Some("preview"), false, true, 7, Some("a"), None),
        ));
    }
    for tag in [
        Target::LinuxX64.tag(),
        Target::LinuxArm64.tag(),
        Target::MacArm64.tag(),
        Target::WindowsX64.tag(),
        "other",
    ] {
        for release in [false, true] {
            for plan in [false, true] {
                rows.push((
                    tag,
                    0,
                    req(
                        Some("windows"),
                        Some("App Store"),
                        plan,
                        release,
                        0,
                        None,
                        None,
                    ),
                ));
                for fact in 0..3 {
                    rows.push((
                        tag,
                        fact,
                        req(
                            Some("android"),
                            Some("Enterprise"),
                            plan,
                            release,
                            0,
                            None,
                            None,
                        ),
                    ))
                }
            }
        }
    }
    for out in [None, Some("here/λ\""), Some("/web/out")] {
        for release in [false, true] {
            for fact in 0..3 {
                rows.push((
                    TARGET,
                    fact,
                    req(None, Some("Play"), false, release, 0, None, out),
                ))
            }
        }
    }
    rows
}
fn same(a: &Outcome, b: &Outcome, i: usize) {
    assert_eq!(
        (&a.result, &a.text, &a.findings, &a.next, &a.artifacts),
        (&b.result, &b.text, &b.findings, &b.next, &b.artifacts),
        "{i}"
    )
}
fn main() {
    let op = exact_cli::grammar()
        .ops
        .iter()
        .find(|o| o.verb == "build")
        .unwrap();
    let cases = cases();
    if let Some(task) = std::env::args().nth(1) {
        if task == "generated" {
            let mut seed = 0x8753_4f83_12a1_67a9u64;
            let mut next = || {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed
            };
            let mut passed = 0;
            for i in 0..1_000_000 {
                let mut r = cases[next() as usize % cases.len()].2.clone();
                r.host = if next() & 1 == 0 {
                    Some("web")
                } else {
                    Some("windows")
                };
                r.flags.insert("plan", true);
                if i % 3 == 0 {
                    let mut profile = String::new();
                    for _ in 0..next() % 13 {
                        profile.push(char::from_u32((next() % 0x110000) as u32).unwrap_or('?'));
                    }
                    r.args.insert("profile", Some(Arg::String(profile)));
                }
                let reference = (op.handler)(&r);
                let actual = build(&r);
                same(&reference, &actual, i);
                passed += reference.findings.is_empty() as usize
            }
            println!("1000000 {passed}");
            return;
        }
        let typed = std::env::args().nth(2).unwrap() == "adapter";
        let mut count = 0;
        let start = std::time::Instant::now();
        for _ in 0..16 {
            for (tag, fact, r) in &cases {
                if (task == "webplan") != (r.flag("plan") && matches!(r.host, None | Some("web"))) {
                    continue;
                }
                TAG.set(tag);
                FACT.set(*fact);
                black_box(if typed {
                    build_driver(black_box(r), tag, |_, _, _, _| {})
                } else {
                    stock(black_box(r))
                });
                count += 1
            }
        }
        println!("{} {count}", start.elapsed().as_nanos());
        return;
    }
    let mut direct = 0;
    for (i, (tag, fact, r)) in cases.into_iter().enumerate() {
        TAG.set(tag);
        FACT.set(fact);
        let reference = stock(&r);
        if tag == TARGET
            && (r.host == Some("windows")
                || matches!(r.host, None | Some("web")) && r.flag("plan")
                || r.host == Some("")
                || r.host == Some("Web"))
        {
            same(&reference, &(op.handler)(&r), i);
            direct += 1
        }
        let mut steps = vec![];
        let actual = build_driver(&r, tag, |info, dir, detail, op| {
            steps.push(json!([info, dir, detail, op]))
        });
        same(&reference, &actual, i);
        println!(
            "{}",
            json!([
                tag,
                fact,
                r.host,
                r.string("profile"),
                r.string("sign-identity"),
                steps,
                reference.result,
                reference.text,
                reference.findings
            ])
        )
    }
    assert!(direct >= 90);
}
