//! Milestone A0 (`LLP 0014 §2`): Live Cargo link test calling Laser-generated safe Class-1
//! Rust FFI bindings alongside real `ibex3` (`ibex-seam`) with ZERO handwritten `unsafe`!

#[path = "../generated/a0_kernel.rs"]
pub mod a0_kernel;

#[cfg(test)]
mod tests {
    use super::a0_kernel::{self, LaserError, MessageRow, MESSAGEROW_IBSL_STRIDE};
    use ibex_seam::{SLAB_HEADER_BYTES, SLAB_MAGIC};

    #[test]
    fn live_links_laser_a0_kernel_with_real_ibex_seam_zero_unsafe() {
        // 1. Verify IBSL v1 header magic matches real `ibex-seam::SLAB_MAGIC` & `SLAB_HEADER_BYTES`!
        let mut valid_hdr = vec![0u8; SLAB_HEADER_BYTES];
        valid_hdr[0..4].copy_from_slice(&SLAB_MAGIC);
        assert_eq!(a0_kernel::check_ibsl_magic(&valid_hdr), Ok(true));

        let mut bad_hdr = vec![0u8; SLAB_HEADER_BYTES];
        bad_hdr[0..4].copy_from_slice(b"NOPE");
        assert_eq!(a0_kernel::check_ibsl_magic(&bad_hdr), Ok(false));
        assert_eq!(a0_kernel::check_ibsl_magic(&valid_hdr[..16]), Ok(false));

        // 2. Verify IBSL v1 8-byte aligned row layout + zero-check filter_messages kernel!
        assert_eq!(MESSAGEROW_IBSL_STRIDE % 8, 0);
        let rows = [
            MessageRow {
                id: 1001,
                channel_id: 7,
                score: 0.91,
                author_off: 0,
                author_len: 5,
            },
            MessageRow {
                id: 1002,
                channel_id: 3,
                score: 0.99,
                author_off: 5,
                author_len: 4,
            },
            MessageRow {
                id: 1003,
                channel_id: 7,
                score: 0.40,
                author_off: 9,
                author_len: 6,
            },
            MessageRow {
                id: 1004,
                channel_id: 7,
                score: 0.85,
                author_off: 15,
                author_len: 3,
            },
        ];
        let mut out_ids = [0u64; 4];
        let matched = a0_kernel::filter_messages(&rows, 7, 0.5, &mut out_ids).expect("ok");
        assert_eq!(matched, 2);
        assert_eq!(&out_ids[..2], &[1001, 1004]);

        // 3. Verify `requires: out_ids.len >= slab.len` entry boundary guard maps cleanly to `ContractViolation`!
        let mut too_small = [0u64; 1];
        assert_eq!(
            a0_kernel::filter_messages(&rows, 7, 0.5, &mut too_small),
            Err(LaserError::ContractViolation)
        );

        // 4. Verify embedded 3-arm test function passes via FFI too.
        assert_eq!(a0_kernel::test_a0_ibsl_magic(), Ok(true));
    }

    #[test]
    fn generated_artifacts_match_laserc_freshness_check() {
        // Freshness check (`LLP 0014 §1.3`): if `laserc` release binary exists in parent repo,
        // regenerating into a temp dir must match committed `generated/a0_kernel.{c,h,rs}` byte-for-byte!
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let laserc = manifest_dir.join("../../target/release/laser");
        if !laserc.exists() {
            return;
        }
        let tmp = std::env::temp_dir().join(format!("laser_a0_fresh_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let st = std::process::Command::new(&laserc)
            .args([
                "build",
                manifest_dir.join("a0_kernel.lsr").to_str().unwrap(),
                "--release",
                "--lean",
                "--emit-abi",
                tmp.to_str().unwrap(),
            ])
            .status()
            .expect("run laserc freshness check");
        assert!(st.success(), "laserc build failed");

        fn strip_provenance_banner(s: &str) -> &str {
            if s.starts_with("/* @generated") {
                s.find("*/\n").map(|i| &s[i + 3..]).unwrap_or(s)
            } else if s.starts_with("// @generated") {
                let mut rest = s;
                while rest.starts_with("// ") {
                    rest = match rest.find('\n') {
                        Some(i) => &rest[i + 1..],
                        None => "",
                    };
                }
                rest
            } else {
                s
            }
        }

        for fname in ["a0_kernel.c", "a0_kernel.h", "a0_kernel.rs", "laser_rt.h"] {
            let committed = std::fs::read_to_string(manifest_dir.join("generated").join(fname))
                .expect("read committed");
            let fresh = std::fs::read_to_string(tmp.join(fname)).expect("read fresh");
            assert_eq!(
                strip_provenance_banner(&committed),
                strip_provenance_banner(&fresh),
                "stale generated artifact `generated/{fname}` — re-run `laser build --release --lean --emit-abi`"
            );
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
