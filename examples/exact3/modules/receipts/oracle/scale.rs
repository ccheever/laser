// Both release implementations see the same borrowed strings. Include
// packing and reconstruction in adapter times and compare every answer.
use exact_module_receipts as port;
use exact_module_schema::support::HostSupportTable;
use rust_ref as stock;
use serde_json::{json, Value};
use std::{hint::black_box, time::Instant};

fn measured<T: PartialEq>(name: &str, n: usize, rust: impl Fn() -> T, k: impl Fn() -> T) -> Value {
    assert!(rust() == k(), "{name} {n}");
    let timed = |f: &dyn Fn() -> T| {
        let start = Instant::now();
        let result = black_box(f());
        (start.elapsed().as_nanos(), result)
    };
    let mut pairs = vec![];
    for i in 0..7 {
        let (a, b) = if i % 2 == 0 {
            (timed(&rust), timed(&k))
        } else {
            let b = timed(&k);
            (timed(&rust), b)
        };
        assert!(a.1 == b.1, "{name} {n} pair {i}");
        pairs.push([a.0, b.0]);
    }
    let median = |j: usize| {
        let mut values = pairs.iter().map(|p| p[j]).collect::<Vec<_>>();
        values.sort_unstable();
        values[values.len() / 2]
    };
    json!({"workload":name,"items":n,"rust_ns":median(0),"adapter_ns":median(1),"pairs_ns":pairs})
}
fn main() {
    let mut data = vec![];
    for (n, leaks) in [(2000, false), (20000, false), (60000, false), (2000, true)] {
        let symbols = (0..n)
            .map(|i| {
                if leaks {
                    format!("AgentStore{i}")
                } else {
                    format!("sym{i}")
                }
            })
            .collect::<Vec<_>>();
        let assets = (0..if leaks { n } else { 0 })
            .map(|i| format!("{i}.fixture."))
            .collect::<Vec<_>>();
        let s = symbols.iter().map(String::as_str).collect::<Vec<_>>();
        let a = assets.iter().map(String::as_str).collect::<Vec<_>>();
        macro_rules! scan {
            ($m:ident) => {
                $m::scan_release_artifacts(&s, &a)
            };
        }
        // Use a common lossless representation to compare the public types.
        macro_rules! trial {
            ($m:ident) => {
                scan!($m).map_err(|v| {
                    v.into_iter()
                        .map(|x| (x.kind, x.item, x.fix))
                        .collect::<Vec<_>>()
                })
            };
        }
        data.push(measured(
            if leaks { "leaks" } else { "clean" },
            s.len() + a.len(),
            || trial!(stock),
            || trial!(port),
        ));
    }
    let table = HostSupportTable::default();
    macro_rules! evidence {
        ($m:ident) => {
            $m::HourlyModuleEvidence {
                commit: String::new(),
                record_sha256: "f".repeat(64),
                single_signer_verified: true,
                unattended_receipts: vec![],
                verified_attestations: vec![],
            }
        };
    }
    let a = evidence!(stock);
    let b = evidence!(port);
    for n in [2000, 10000] {
        let names = (0..n).map(|i| format!("extra{i}")).collect::<Vec<_>>();
        let shipped = names.iter().map(String::as_str).collect::<Vec<_>>();
        macro_rules! roster {
            ($m:ident,$e:ident) => {{
                let r = $m::verify_beta_roster(&shipped, &table, &$e);
                (
                    r.qualified,
                    r.missing_packages,
                    r.unwaived_extra_packages,
                    r.failures,
                )
            }};
        }
        data.push(measured(
            "extras",
            n,
            || roster!(stock, a),
            || roster!(port, b),
        ));
    }
    println!("{}", json!(data));
}
