// Run this program unchanged against the pinned crate and the K-backed API.
use exact_grants::{policy::*, Grant, GrantSet, Policy, Presence};
fn main() {
    origins();
    audit_cases();
    let budgets = [None, Some(0), Some(1), Some(u64::MAX)];
    for v in budgets {
        for w in budgets {
            for i in 0..5 {
                let spec = |limit: Option<u64>| {
                    let mut b = CarrierBudgetSpec::default();
                    match i {
                        0 => b.max_calls = limit,
                        1 => b.max_request_bytes = limit,
                        2 => b.max_response_bytes = limit,
                        3 => b.max_bytes_out = limit,
                        _ => b.max_concurrent = limit.map(|x| u32::try_from(x).unwrap_or(u32::MAX)),
                    }
                    b
                };
                println!("{}", spec(v).is_within_ceiling(&spec(w)));
            }
        }
    }
    for mask in 0..32 {
        let mut d = PolicyDiff::default();
        for (i, section) in [
            &mut d.added,
            &mut d.widened,
            &mut d.content_changed,
            &mut d.narrowed,
            &mut d.removed,
        ]
        .into_iter()
        .enumerate()
        {
            if mask & (1 << i) != 0 {
                section.push(DiffEntry {
                    scope: String::new(),
                    detail: String::new(),
                });
            }
        }
        println!("{} {}", d.is_empty(), d.requires_human_approval());
    }
    for k in ["", "app", "key,one", "a\tb\n\0é"] {
        let mut p = AppGrantPolicy::empty();
        p.version = 7;
        let a = p.resolve(&ModuleGraphInput::default()).unwrap();
        p.app_secret_presence.insert(
            k.to_string(),
            Presence {
                policy: Policy::DeviceCredential,
                optional: true,
                words: vec![k.to_string(), "\n".into()],
            },
        );
        let raw = &p.app_secret_presence[k];
        println!(
            "{:?} {} {}",
            raw.line_words(),
            raw.has(k),
            raw.has("missing")
        );
        p.app = GrantSet::none().with(Grant::NativeModule {
            module: k.to_string(),
            ops: Some([k.to_string(), "x,y".into(), "".into()].into()),
        });
        p.runner_entitlements.insert(RunnerEntitlement {
            cap: "device.camera".into(),
            target: k.to_string(),
        });
        let b = p.resolve(&ModuleGraphInput::default()).unwrap();
        let record = ApprovedDeployRecord::from_artifacts(k.as_bytes(), &b);
        println!(
            "{b:?} {record:?} {:?} {:?} {:?} {:?} {:?}",
            record.verify_module_load(k.as_bytes(), &a),
            diff_resolved(&a, &b),
            diff_resolved(&b, &a),
            validate_ota_ceiling(&StoreCeiling::default(), &b),
            b.grants_for_principal("missing")
        );
    }
}

// Replay all URL-test inputs as plain requests, exactly as origin_of sees
// them. A base URL and the dataset's own expected answers are not used.
fn origins() {
    use std::{fs, io::Write, path::Path};
    let mut output = fs::File::create(std::env::var_os("GR_ORIGINS").unwrap()).unwrap();
    let work = std::env::var_os("GR_WORK").unwrap();
    let source = fs::read(Path::new(&work).join("urltestdata.json")).unwrap();
    let data: serde_json::Value = serde_json::from_slice(&source).unwrap();
    for case in data.as_array().unwrap() {
        if let Some(s) = case.get("input").and_then(|v| v.as_str()) {
            writeln!(output, "{:?}", exact_grants::origin_of(s)).unwrap();
        }
    }
}

fn audit_cases() {
    use exact_grants::{origin_of, FetchTarget, HttpMethod, Operation};
    for (spec, url) in [
        ("net.fetch https:", "https://\u{ad}xn--a/"),
        (
            "net.fetch https://xn--bcher-kvafi.com",
            "https://xn--bcher-kva\u{fb01}.com",
        ),
    ] {
        let grants = GrantSet::parse(spec).unwrap();
        println!(
            "{:?}",
            origin_of(url).map(|origin| [
                grants.permits(&Operation::Fetch {
                    origin: origin.clone()
                }),
                grants.permits(&Operation::FetchMethod {
                    origin,
                    method: HttpMethod::Get
                }),
            ])
        );
    }
    let mut graph = ModuleGraphInput::default();
    graph.packages.insert("b".into(), "h1".into());
    graph.edges.insert("b".into(), ["app".into()].into());
    let mut p = AppGrantPolicy::empty();
    p.app = GrantSet::none().with(Grant::EnvRead("X".into()));
    p.packages.insert(
        "app".into(),
        PackageGrantConfig {
            grants: p.app.clone(),
            ..Default::default()
        },
    );
    println!("{:?}", p.resolve(&graph));
    graph.edges.clear();
    let empty = AppGrantPolicy::empty().resolve(&graph).unwrap();
    for g in [
        Grant::NativeModule {
            module: "m".into(),
            ops: Some(Default::default()),
        },
        Grant::FetchMethods {
            target: FetchTarget::Scheme("https".into()),
            methods: Default::default(),
        },
    ] {
        let mut p = AppGrantPolicy::empty();
        p.packages.insert(
            "b".into(),
            PackageGrantConfig {
                grants: GrantSet::none().with(g),
                ..Default::default()
            },
        );
        let full = p.resolve(&graph).unwrap();
        for d in [diff_resolved(&empty, &full), diff_resolved(&full, &empty)] {
            println!("{d:?} {} {}", d.is_empty(), d.requires_human_approval());
        }
    }
}
