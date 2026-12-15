#![allow(unused_imports, dead_code)]
use exact_delivery::{
    ActiveRelease, FaultKind, FaultRecord, ReleaseId, ReleaseIdentity, RollbackEvent,
    RollbackReason, SymbolArchive, SymbolLocation,
};
use exact_diag::{ids, Diagnostic};
use exact_op::{Arg, Outcome, Request};
use serde_json::{json, Value};
use std::{fs, hint::black_box, path::Path};
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod parse;
use crate::{bridge::library as k, parse::Reader};
include!("symbols.rs");

fn stock(f: &FaultRecord, a: &SymbolArchive) -> Outcome {
    match exact_delivery::symbolicate(f, a) {
        Ok(resolved) => Outcome::new(
            serde_json::to_value(&resolved).unwrap_or_default(),
            format!("{}: {}", resolved.release_id, resolved.summary),
        ),
        Err(err) => Outcome::refused(vec![Diagnostic::new(
            ids::CLI_INTERNAL,
            format!("symbolication refused: {err:?}"),
        )]),
    }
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
        .find(|o| o.verb == "symbolicate")
        .unwrap();
    let dir = Path::new("symbol-input");
    fs::create_dir_all(dir).unwrap();
    let max = u32::MAX;
    let code = "a\nb\"🐾\u{0}";
    let at = |line, symbol| SymbolLocation {
        file: "λ/test\\a\".rs".into(),
        line,
        column: max,
        symbol,
    };
    let archive = SymbolArchive {
        bundle_digest: "bundle".into(),
        binary_digest: "binary".into(),
        plan_sites: [(0, at(0, None)), (max, at(max, Some(code.into())))].into(),
        ibex_offsets: [
            ("4294967295:1".to_string(), at(1, None)),
            ("4294967295:2".to_string(), at(0, Some("".into()))),
            ("4294967295:4294967295".into(), at(max, Some(code.into()))),
        ]
        .into(),
        rust_files: [(0, "src/λ/main.rs".into())].into(),
        game_sites: [(9, at(42, Some("tick".into())))].into(),
    };
    let mut archives = vec![archive.clone(); 4];
    archives[1].bundle_digest = "\u{3dc77}\0\"\nline".into();
    archives[1].binary_digest = "also".into();
    archives[2].binary_digest = "".into();
    archives[3].bundle_digest = "z".repeat(300);
    let mut faults = vec![];
    for site_id in [max, 0, 1] {
        faults.push(FaultKind::ContractPlanSite {
            site_id,
            refusal_code: code.into(),
        });
    }
    for bytecode_offsets in [
        vec![],
        vec![1],
        vec![2, max, 1, 2],
        vec![1, 0, 3],
        vec![max; 8],
    ] {
        faults.push(FaultKind::IbexBytecode {
            module_id: max,
            bytecode_offsets,
            error_code: "fault!".into(),
        });
    }
    for file_id in [0, max] {
        faults.push(FaultKind::RustPanic {
            file_id,
            line: max,
            column: 12,
        });
    }
    for site_id in [9, 0] {
        faults.push(FaultKind::GameFatal {
            frame: u64::MAX,
            site_id,
            code: code.into(),
        });
    }
    for reason in [
        RollbackReason::RepeatedAbnormalExitWithinStabilityWindow,
        RollbackReason::ExplicitReportUnhealthy,
        RollbackReason::SchemaIncompatibility,
    ] {
        faults.push(FaultKind::OtaRollback(RollbackEvent {
            demoted_release: ReleaseId {
                sequence: u64::MAX,
                manifest_sha256: [3; 32],
            },
            recovered_to: ActiveRelease::Embedded,
            reason,
            abnormal_exit_count: max,
        }));
    }
    let mut records: Vec<_> = faults
        .into_iter()
        .map(|fault| FaultRecord {
            identity: ReleaseIdentity {
                release_id: code.into(),
                bundle_digest: "bundle".into(),
                binary_digest: "binary".into(),
                platform: "mac".into(),
                target_arch: "arm64".into(),
            },
            timestamp_ms: 7,
            fault,
        })
        .collect();
    let mut cases = vec![];
    let mut case = |f: Option<&str>, a: Option<&str>| {
        cases.push(Request {
            verb: "symbolicate",
            host: None,
            target: f.map(str::to_owned),
            flags: Default::default(),
            args: [("symbols", a.map(|p| Arg::Path(p.into())))].into(),
            argv: vec![],
            cwd: dir.into(),
        })
    };
    fs::write(dir.join("invalid"), "{").unwrap();
    fs::write(dir.join("wrong"), "{}").unwrap();
    for name in [None, Some("absent"), Some("invalid"), Some("wrong")] {
        case(name, None);
        case(name, Some("absent"));
        case(Some("f0"), name);
    }
    for (j, a) in archives.iter().enumerate() {
        fs::write(dir.join(format!("a{j}")), serde_json::to_vec(a).unwrap()).unwrap();
    }
    for (i, f) in records.iter().enumerate() {
        fs::write(dir.join(format!("f{i}")), serde_json::to_vec(f).unwrap()).unwrap();
        for j in 0..archives.len() {
            case(Some(&format!("f{i}")), Some(&format!("a{j}")));
        }
    }
    if let Some(task) = std::env::args().nth(1) {
        if task == "generated" {
            let mut seed = 0x2858_02b8_479c_918cu64;
            let mut next = || {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed
            };
            let mut passed = 0;
            let mut refused = 0;
            for i in 0..1_000_000 {
                let f = &mut records[next() as usize % 15];
                let mut text = String::new();
                for _ in 0..next() % 16 {
                    let c = next();
                    text.push(
                        char::from_u32((c % if c & 32 == 0 { 0x110000 } else { 128 }) as u32)
                            .unwrap_or('\u{fffd}'),
                    );
                }
                f.identity.release_id = text.clone();
                f.identity.bundle_digest = if i % 5 == 0 { text } else { "bundle".into() };
                if let FaultKind::IbexBytecode {
                    bytecode_offsets, ..
                } = &mut f.fault
                {
                    bytecode_offsets.clear();
                    for _ in 0..next() % 9 {
                        bytecode_offsets.push([0, 1, 2, max][next() as usize % 4])
                    }
                }
                if let FaultKind::GameFatal { frame, .. } = &mut f.fault {
                    *frame = next()
                }
                let a = &archives[if i % 7 == 0 { 2 } else { 0 }];
                let rust = stock(f, a);
                let k = symbol_resolve(f, a, |_, _, _, _| {});
                same(&rust, &k, i);
                if rust.findings.is_empty() {
                    passed += 1
                } else {
                    refused += 1
                }
            }
            println!("1000000 {passed} {refused}");
            return;
        }
        let typed = std::env::args().nth(2).unwrap() == "adapter";
        let start = std::time::Instant::now();
        let mut count = 0;
        if task == "resolve" {
            for _ in 0..64 {
                for record in &records {
                    for a in &archives[..3] {
                        let (f, a) = black_box((record, a));
                        black_box(if typed {
                            symbol_resolve(f, a, |_, _, _, _| {})
                        } else {
                            stock(f, a)
                        });
                        count += 1
                    }
                }
            }
        } else {
            assert_eq!(task, "symbolicate");
            for _ in 0..8 {
                for r in &cases {
                    black_box(if typed {
                        symbolicate(black_box(r))
                    } else {
                        (op.handler)(black_box(r))
                    });
                    count += 1;
                }
            }
        }
        println!("{} {count}", start.elapsed().as_nanos());
        return;
    }
    for (i, r) in cases.iter().enumerate() {
        let reference = (op.handler)(r);
        let mut reads = vec![];
        let mut traces = vec![];
        let actual = symbol_driver(
            r,
            |phase, error, op| reads.push(json!([phase, error, op])),
            |f, a, info, s, places, op| {
                let id = &f.identity;
                traces.push(json!([
                    info,
                    s.ids,
                    s.number.to_string(),
                    id.release_id,
                    s.code,
                    id.bundle_digest,
                    id.binary_digest,
                    a.bundle_digest,
                    a.binary_digest,
                    s.keys,
                    places,
                    op
                ]))
            },
        );
        same(&reference, &actual, i);
        println!(
            "{}",
            json!([
                r.target,
                r.path("symbols"),
                reads,
                traces,
                reference.result,
                reference.text,
                reference.findings
            ])
        );
    }
}
