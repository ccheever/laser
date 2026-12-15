// Run this program unchanged against the pinned crate and the K-backed API.
use exact_grants::{policy::*, Grant, GrantSet, Policy, Presence};
fn main() {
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
                        _ => b.max_concurrent = limit.map(|x| x as u32),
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
