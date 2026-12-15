use exact_module_receipts as port;
use rust_ref as stock;
use serde_json::json;

fn main() {
    let mut seed = 0x5432abcd_u64;
    let mut n = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let hex = format!("{seed:016x}");
        let mut pin = hex.repeat(4);
        let actual = if seed & 8 == 0 {
            pin.clone()
        } else {
            format!("…{seed}")
        };
        match i % 9 {
            0 => pin.truncate(63),
            1 => pin.push('0'),
            2 => pin.replace_range(0..1, "A"),
            3 => pin.replace_range(63..64, "g"),
            4 => pin.replace_range(8..11, "雪"),
            5 => pin.replace_range(24..25, "\0"),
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
        n += 1;
    }
    assert!(invalid > 0 && invalid < n);
    println!(
        "{}",
        json!({"satisfies_bar":n,"verify_decentralized_digest_pin":n,"scan_release_artifacts":n})
    );
}
