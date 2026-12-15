use exact_module_receipts as port;
use rust_ref as stock;
use serde_json::json;

fn main() {
    let mut seed = 0x5432abcd_u64;
    let mut n = 0;
    let mut invalid = 0;
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !info.to_string().contains("is not a char boundary") {
            original(info);
        }
    }));
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let hex = format!("{seed:016x}");
        let mut pin = hex.repeat(4);
        let actual = if seed & 8 == 0 {
            pin.clone()
        } else {
            format!("…{seed}")
        };
        match i % 10 {
            0 => pin.truncate(63),
            1 => pin.push('0'),
            2 => pin.replace_range(0..1, "A"),
            3 => pin.replace_range(63..64, "g"),
            4 => pin.replace_range(8..11, "雪"),
            5 => pin.replace_range(24..25, "\0"),
            6 => pin.replace_range(63..64, &char::from(96).to_string()),
            _ => {}
        }
        let package = format!("pkg-{i}\nλ");
        macro_rules! compare_pin {
            ($m:ident) => {{
                $m::verify_decentralized_digest_pin(
                    &$m::ExternalPackagePin {
                        package_id: package.clone(),
                        pinned_sha256: pin.clone(),
                        source_registry: String::new(),
                        publisher_signature: None,
                    },
                    &actual,
                )
            }};
        }
        macro_rules! bar {
            ($m:ident) => {{
                $m::SliceReceipt {
                    package_id: package.clone(),
                    key: $m::QualificationKey {
                        target_schema_digest: pin.clone(),
                        target_impl_digest: actual.clone(),
                        provider: String::new(),
                        capability_slice: String::new(),
                        target: exact_module_schema::Target::Ios,
                        os_version: String::new(),
                        suite_version: String::new(),
                        receipt_class: exact_module_schema::ReceiptClass::Unattended,
                    },
                    passed: seed & 16 != 0,
                    baked_release_driven_externally: seed & 32 != 0,
                    destroy_verified: seed & 64 != 0,
                    two_session_isolated: seed & 128 != 0,
                    trace_parity_passed: seed & 256 != 0,
                }
                .satisfies_bar()
            }};
        }
        assert_eq!(
            bar!(stock),
            bar!(port),
            "seed={seed} pin={pin:?} actual={actual:?}"
        );
        let answer = compare_pin!(stock);
        assert_eq!(
            answer,
            compare_pin!(port),
            "i={i} {package:?} {pin:?} {actual:?}"
        );
        invalid += usize::from(answer.is_err());
        let tag = [
            "",
            "agent-fixtures/",
            "AgentStore",
            "L1SessionHost",
            "FixtureEdgeAdapter",
            "AgentAgeRange",
            "exact_module_doubles",
            ".fixture.",
        ][(seed as usize >> 12) & 7];
        let symbol = format!("{tag}{i}{tag}");
        let asset = format!("{hex}/{tag}{symbol}");
        let symbols = [symbol.as_str(), tag, symbol.as_str()];
        let assets = [asset.as_str(), tag];
        let a = stock::scan_release_artifacts(&symbols, &assets)
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|v| (v.kind, v.item, v.fix))
            .collect::<Vec<_>>();
        let b = port::scan_release_artifacts(&symbols, &assets)
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|v| (v.kind, v.item, v.fix))
            .collect::<Vec<_>>();
        assert_eq!(a, b, "i={i} {symbols:?} {assets:?}");
        structures(i, seed);
        n += 1;
    }
    assert!(invalid > 0 && invalid < n);
    println!(
        "{}",
        json!({"satisfies_bar":n,"verify_decentralized_digest_pin":n,"verify_b1_promotion":n,"verify_beta_roster":n,"scan_release_artifacts":n})
    );
}

fn structures(i: usize, seed: u64) {
    use exact_module_schema::{support::*, ReceiptClass, Target};
    let names = [
        "@exact/oauth",
        "@exact/local-auth",
        "@exact/background",
        "",
        "@exact/Oauth",
        "@exact/oauth ",
        "é@exact",
        "p:q",
    ];
    let key = names[(seed as usize >> 9) % names.len()];
    let targets = [
        Target::Ios,
        Target::Android,
        Target::Web,
        Target::Linux,
        Target::Macos,
    ];
    let target = targets[i % targets.len()];
    let class = [
        ReceiptClass::Unattended,
        ReceiptClass::Attended,
        ReceiptClass::PeripheralRig,
    ][i % 3];
    let digest = match (seed >> 22) % 13 {
        0 => "f".repeat(63),
        1 => "A".repeat(64),
        2 => "g".repeat(64),
        3 => String::new(),
        4 => "é".repeat(32),
        5 => "0123456789aé0123".into(),
        6 => format!("{}{}", "f".repeat(63), char::from(96)),
        _ => "a".repeat(64),
    };
    let mut table = HostSupportTable::default();
    for j in 0..(seed % 4) {
        table.rows.push(SupportRow {
            package_id: key.into(),
            provider: "p".into(),
            slice: "s".into(),
            target,
            min_os: None,
            status: if (seed >> j) & 8 != 0 {
                DeclaredSupportStatus::Supported {
                    binding: "b".into(),
                }
            } else {
                DeclaredSupportStatus::DeclaredRefusal {
                    reason: format!("reason {j}"),
                }
            },
            predicates: vec![],
            receipt_class: class,
            target_schema_digest: digest.clone(),
        });
    }
    let mut shipped = vec![key, key, names[(seed as usize >> 14) % names.len()]];
    if i % 3 == 0 {
        shipped.extend(stock::BETA_ROSTER.iter().map(|p| p.package_id));
    }
    macro_rules! check {
        ($m:ident) => {{
            let cell = $m::RequiredSliceCell {
                package_id: key.into(),
                provider: "p".into(),
                slice: "s".into(),
                target,
                expected_impl_digest: if seed & 1024 == 0 {
                    digest.clone()
                } else {
                    "b".repeat(64)
                },
            };
            let mut cells = vec![cell.clone()];
            if seed & 512 != 0 {
                cells.push(cell.clone());
            }
            if seed & 256 != 0 {
                cells.push($m::RequiredSliceCell {
                    package_id: "other".into(),
                    ..cell.clone()
                });
            }
            let mut e = $m::HourlyModuleEvidence {
                commit: "c".into(),
                record_sha256: if seed & 128 == 0 {
                    "a".repeat(64)
                } else {
                    digest.clone()
                },
                single_signer_verified: seed & 64 == 0,
                unattended_receipts: vec![],
                verified_attestations: vec![],
            };
            for j in 0..((seed >> 17) % 4) {
                let receipt = $m::SliceReceipt {
                    package_id: key.into(),
                    key: $m::QualificationKey {
                        target_schema_digest: digest.clone(),
                        target_impl_digest: cell.expected_impl_digest.clone(),
                        provider: "p".into(),
                        capability_slice: "s".into(),
                        target,
                        os_version: String::new(),
                        suite_version: String::new(),
                        receipt_class: class,
                    },
                    passed: (seed >> j) & 4096 == 0,
                    baked_release_driven_externally: true,
                    destroy_verified: true,
                    two_session_isolated: true,
                    trace_parity_passed: true,
                };
                if (seed >> j) & 16384 == 0 {
                    e.unattended_receipts.push(receipt)
                } else {
                    e.verified_attestations.push(receipt)
                }
            }
            let r = $m::verify_beta_roster(&shipped, &table, &e);
            let promotion =
                std::panic::catch_unwind(|| $m::verify_b1_promotion(&table, &cells, &e))
                    .map(|v| format!("{v:?}"))
                    .map_err(|err| *err.downcast::<String>().unwrap());
            (
                r.qualified,
                r.missing_packages,
                r.unwaived_extra_packages,
                r.failures,
                promotion,
            )
        }};
    }
    let stock = check!(stock);
    let port = check!(port);
    assert_eq!(
        stock, port,
        "i={i} seed={seed} key={key:?} target={target:?} digest={digest:?}"
    );
}
