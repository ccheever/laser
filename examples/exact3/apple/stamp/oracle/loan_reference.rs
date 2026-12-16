// Link the independent K consumer to the unmodified Exact3 crate.
use exact_apple_stamp::{
    host_manifest::{HostPackManifest, HostPartPin},
    SdkTarget, StampError,
};
use serde_json::json;

fn main() {
    use SdkTarget::{Device, Simulator};
    let (mut selections, mut pins, mut errors) = (0, 0, 0);
    let ids = ["", "dev-device", "dev-sim", "other", "dev-deviceX", "é"];
    for (tag, sdk) in [(1, Device), (2, Simulator)] {
        let mut pack = HostPackManifest::default_for(sdk);
        let host = pack.hosts.pop().unwrap();
        for target in [Device.artifact_target(), Simulator.artifact_target(), ""] {
            pack.target = target.into();
            for len in 0..=3 {
                for mut pattern in 0..ids.len().pow(len) {
                    pack.hosts.clear();
                    let mut pool = target.as_bytes().to_vec();
                    let mut ends = vec![pool.len() as u32];
                    for _ in 0..len {
                        let mut item = host.clone();
                        item.id = ids[pattern % ids.len()].into();
                        pattern /= ids.len();
                        pool.extend_from_slice(item.id.as_bytes());
                        ends.push(pool.len() as u32);
                        pack.hosts.push(item);
                    }
                    let expected = match pack.select_template(sdk) {
                        Ok(row) => pack
                            .hosts
                            .iter()
                            .position(|h| std::ptr::eq(row, h))
                            .unwrap() as i64,
                        Err(e) if e.code == "stamp.target-mismatch" => -2,
                        Err(e) if e.code == "stamp.manifest-invalid" => -1,
                        Err(e) => panic!("{e}"),
                    };
                    assert_eq!(
                        loans::ast_loan_select_case(tag, &pool, &ends).unwrap(),
                        expected
                    );
                    selections += 1;
                }
            }
        }
        for part in [
            Device.part_name(),
            Simulator.part_name(),
            "",
            "ios-dev",
            "ios-sim-hostX",
            "é",
        ] {
            for size in [0, u32::MAX as u64, 1 << 32, u64::MAX] {
                let pin = HostPartPin {
                    part: part.into(),
                    sha256: "sha".into(),
                    archive_bytes: size,
                };
                let pool = format!("{}{}", pin.part, pin.sha256);
                let mut result = [42];
                let accepted = loans::ast_loan_pin_case(
                    tag,
                    pin.part.len() as u32,
                    pool.as_bytes(),
                    pin.archive_bytes,
                    &mut result,
                )
                .unwrap();
                assert_eq!(accepted, pin.part == sdk.part_name());
                assert_eq!(result[0], if accepted { pin.archive_bytes } else { 42 });
                pins += 1;
            }
        }
    }
    for code in [
        "stamp.compile-failed",
        "stamp.signing",
        "stamp.signingX",
        "",
        "stamp.io",
    ] {
        for message in ["", "a\0b", "é", "file: app\n"] {
            let error = StampError::new(code, message);
            let pool = format!("{}{}", error.code, error.message);
            let display = error.to_string();
            for phase in [1, 3, 4, 5, 6] {
                // release.rs only specializes compile failure during preparation
                // and signing failure during publication.
                let reason = match (phase, error.code) {
                    (4, "stamp.compile-failed") => 8,
                    (6, "stamp.signing") => 9,
                    _ => phase,
                };
                let mut dst = vec![0; display.len()];
                let actual =
                    loans::ast_loan_error_case(pool.as_bytes(), code.len() as u32, phase, &mut dst)
                        .unwrap();
                assert_eq!(actual, reason);
                assert_eq!(dst, display.as_bytes());
                errors += 1;
            }
        }
    }
    println!(
        "{}",
        json!({"select_template":selections, "part_pin":pins, "error_display_and_phase":errors})
    );
}
