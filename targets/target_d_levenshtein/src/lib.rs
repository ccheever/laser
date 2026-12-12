//! Target D (`LLP 0033`): Ben Dicken (`bddicken/languages`) Levenshtein Distance Benchmark
//! & Verification Suite — 100% Lean-certified (`282/282` sites, `0` checks emitted):
//!
//! 1. `levenshtein_wf`: Strict classic `O(m*n)` / `O(min(m, n))`-space Wagner-Fischer (4-row
//!    vertically tiled, shortened 3-cycle critical path, `Arena[u32]` fallback > 1,024 B).
//! 2. `levenshtein_distance` (Myers): Bit-parallel 64-bit Myers Wagner-Fischer with portable
//!    `v256_movemask_msb` register-resident Peq, 2-block staggered wavefront ILP, and
//!    long-as-rows / short-as-columns `O(min(m, n))` space — with Two-TU AVX2 runtime dispatch!

#[path = "../generated/levenshtein_wf.rs"]
pub mod levenshtein_wf;

#[path = "../generated/levenshtein_myers.rs"]
pub mod levenshtein_myers;

#[cfg(target_arch = "x86_64")]
#[path = "../generated/avx2/levenshtein_myers.rs"]
pub mod levenshtein_myers_avx2;

/// Compute Levenshtein distance using the Lean-certified Two-TU AVX2/SSE2 bit-parallel Myers kernel.
pub fn levenshtein_distance_fast(a: &[u8], b: &[u8]) -> u32 {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            return levenshtein_myers_avx2::levenshtein_distance(a, b)
                .expect("Lean-certified no_trap");
        }
    }
    levenshtein_myers::levenshtein_distance(a, b).expect("Lean-certified no_trap")
}

/// Compute Levenshtein distance using the Lean-certified strict classic 4-row tiled Wagner-Fischer kernel.
pub fn levenshtein_distance_classic_wf(a: &[u8], b: &[u8]) -> u32 {
    levenshtein_wf::levenshtein_wf(a, b).expect("Lean-certified no_trap")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::process::Command;

    /// Canonical `bddicken/languages` Rust reference `levenshtein_distance<u32>`.
    fn ref_levenshtein(s1: &[u8], s2: &[u8]) -> u32 {
        let (s1, s2) = if s1.len() > s2.len() { (s2, s1) } else { (s1, s2) };
        let m = s1.len();
        let mut prev: Vec<u32> = (0..=m).map(|i| i as u32).collect();
        let mut curr: Vec<u32> = vec![0u32; m + 1];
        for (j, &ch2) in s2.iter().enumerate() {
            curr[0] = (j + 1) as u32;
            for (i, &ch1) in s1.iter().enumerate() {
                let cost = u32::from(ch1 != ch2);
                curr[i + 1] = (prev[i + 1] + 1).min(curr[i] + 1).min(prev[i] + cost);
            }
            std::mem::swap(&mut prev, &mut curr);
        }
        prev[m]
    }

    #[test]
    fn target_d_exact_per_pair_parity_on_both_bddicken_datasets_and_binary_boundaries() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

        // 1. Modern kernel dataset (`levenshtein-words.txt`, 72 words -> 2,556 unique pairs, sum = 554,324)
        let words_text = std::fs::read_to_string(dir.join("data/levenshtein-words.txt")).unwrap();
        let words: Vec<&[u8]> = words_text.lines().map(|l| l.as_bytes()).collect();
        assert_eq!(words.len(), 72);
        let mut sum_wf: u64 = 0;
        let mut sum_sse2: u64 = 0;
        let mut sum_fast: u64 = 0;
        for i in 0..words.len() {
            for j in (i + 1)..words.len() {
                let d_ref = ref_levenshtein(words[i], words[j]);
                let d_wf = levenshtein_distance_classic_wf(words[i], words[j]);
                let d_sse2 = levenshtein_myers::levenshtein_distance(words[i], words[j]).unwrap();
                let d_fast = levenshtein_distance_fast(words[i], words[j]);
                assert_eq!(d_wf, d_ref, "WF mismatch at ({i}, {j})");
                assert_eq!(d_sse2, d_ref, "Myers SSE2 mismatch at ({i}, {j})");
                assert_eq!(d_fast, d_ref, "Myers AVX2/fast mismatch at ({i}, {j})");
                sum_wf += d_wf as u64;
                sum_sse2 += d_sse2 as u64;
                sum_fast += d_fast as u64;
            }
        }
        assert_eq!(sum_wf, 554_324);
        assert_eq!(sum_sse2, 554_324);
        assert_eq!(sum_fast, 554_324);

        // 2. Legacy process dataset (`input.txt`, 88 words -> 7,656 ordered pairs, min = 7)
        let legacy_text = std::fs::read_to_string(dir.join("data/input.txt")).unwrap();
        let lwords: Vec<&[u8]> = legacy_text.split_whitespace().map(|s| s.as_bytes()).collect();
        assert_eq!(lwords.len(), 88);
        let mut min_wf = u32::MAX;
        let mut min_fast = u32::MAX;
        let mut times = 0usize;
        for i in 0..lwords.len() {
            for j in 0..lwords.len() {
                if i == j {
                    continue;
                }
                let d_wf = levenshtein_distance_classic_wf(lwords[i], lwords[j]);
                let d_fast = levenshtein_distance_fast(lwords[i], lwords[j]);
                assert_eq!(d_wf, d_fast, "legacy WF vs Myers mismatch at ({i}, {j})");
                min_wf = min_wf.min(d_wf);
                min_fast = min_fast.min(d_fast);
                times += 1;
            }
        }
        assert_eq!(times, 7_656);
        assert_eq!(min_wf, 7);
        assert_eq!(min_fast, 7);

        // 3. Exhaustive boundary-length & full binary-byte (0x00..0xFF) sweep across every dispatch cutoff
        //    including Arena fallback (> 1,024 bytes)!
        let lens: &[usize] = &[
            0, 1, 2, 3, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 191, 192, 193, 255,
            256, 257, 1024, 1025,
        ];
        let mut rng: u64 = 0xD00D_F00D_CAFE_BABE;
        let mut next_u8 = || -> u8 {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (rng >> 56) as u8
        };
        for &la in lens {
            for &lb in lens {
                let a: Vec<u8> = (0..la).map(|_| next_u8()).collect();
                let mut b: Vec<u8> = (0..lb).map(|_| next_u8()).collect();
                for k in (0..la.min(lb)).step_by(3) {
                    b[k] = a[k];
                }
                let d_ref = ref_levenshtein(&a, &b);
                let d_wf = levenshtein_distance_classic_wf(&a, &b);
                let d_sse2 = levenshtein_myers::levenshtein_distance(&a, &b).unwrap();
                let d_fast = levenshtein_distance_fast(&a, &b);
                assert_eq!(d_wf, d_ref, "boundary WF mismatch ({la}, {lb})");
                assert_eq!(d_sse2, d_ref, "boundary SSE2 mismatch ({la}, {lb})");
                assert_eq!(d_fast, d_ref, "boundary AVX2/fast mismatch ({la}, {lb})");
            }
        }
    }

    #[test]
    fn target_d_asan_ubsan_lsan_and_laserc_freshness() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let tmp = std::env::temp_dir().join(format!("laser_target_d_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        // 1. ASan + UBSan + LSan survival on BOTH `levenshtein_wf` and `levenshtein_myers`
        let bin = tmp.join("run_asan");
        let st = Command::new("clang")
            .args([
                "-std=c11",
                "-O1",
                "-fno-strict-aliasing",
                "-ffp-contract=off",
                "-fno-fast-math",
                "-Wno-unused-function",
                "-fsanitize=address,undefined",
                "-fno-sanitize-recover=all",
                "-I",
            ])
            .arg(dir.join("generated"))
            .arg(dir.join("generated/levenshtein_wf.c"))
            .arg(dir.join("generated/levenshtein_myers.c"))
            .arg(dir.join("c/driver.c"))
            .args(["-lm", "-o"])
            .arg(&bin)
            .status()
            .expect("compile asan");
        assert!(st.success(), "ASan/UBSan compile failed");
        let out = Command::new(&bin)
            .args(["1", "0", dir.join("data/levenshtein-words.txt").to_str().unwrap()])
            .env("ASAN_OPTIONS", "detect_leaks=1")
            .output()
            .expect("run asan");
        assert!(
            out.status.success() && String::from_utf8_lossy(&out.stdout).trim().ends_with(",554324"),
            "ASan/UBSan/LSan run failed: out={} err={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );

        // 2. Freshness check against `target/release/laser`
        let laserc = dir.join("../../target/release/laser");
        if laserc.exists() {
            let fresh_dir = tmp.join("fresh");
            let st_b = Command::new(&laserc)
                .args([
                    "build",
                    dir.join("laser").to_str().unwrap(),
                    "--release",
                    "--lean",
                    "--emit-abi",
                    fresh_dir.to_str().unwrap(),
                ])
                .status()
                .expect("run laserc");
            assert!(st_b.success(), "laserc --lean build failed");

            fn strip_banner(s: &str) -> &str {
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
            for fname in [
                "levenshtein_wf.c",
                "levenshtein_wf.h",
                "levenshtein_wf.rs",
                "levenshtein_myers.c",
                "levenshtein_myers.h",
                "levenshtein_myers.rs",
                "laser_rt.h",
            ] {
                let committed = std::fs::read_to_string(dir.join("generated").join(fname)).unwrap();
                let fresh = std::fs::read_to_string(fresh_dir.join(fname)).unwrap();
                assert_eq!(strip_banner(&committed), strip_banner(&fresh), "stale generated/{fname}");
            }
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
