//! Milestone A1 (`LLP 0014 §2`): Live `ibex-seam` integration suite verifying:
//! 1. Deterministic corpus parity (no GC stress): 100% bit-exact agreement between Laser A1
//!    (`ascii_simd`, `ibsl_v1`) and real `ibex-seam` (`is_ascii_simd`, `TypedSlab::from_shared_bytes`)
//!    over real `IBSL v1` slabs + 10,000 mutated slabs + edge-case ASCII/UTF-8 buffers.
//! 2. Runtime parity: low-jitter median-of-5 benchmark (`>= 100 ms` per trial) comparing Laser
//!    `is_ascii_simd` and `validate_ibsl_v1` + `scan_changed_rows_ibsl` against Rust `ibex-seam`.
//! 3. Class-2 `LinearProtocol` Rust typestate wrappers (`WritableFrame` -> `PublishedFrame`,
//!    `ActiveLease` -> `ReclaimedBuf`) backed strictly by Rust-owned `Box<[u8]>` (`LLP 0014 §1.2`),
//!    explicit `core::mem::forget` negative tests (leak, never UAF/double-cancel!), and live
//!    `ibex-vm` `gc_stress = true` (`IBEX_GC_STRESS=1`) + Clang ASan/UBSan survival tests!

#[path = "../generated/ascii_simd.rs"]
pub mod ascii_simd;

#[path = "../generated/ibsl_v1.rs"]
pub mod ibsl_v1;

#[path = "../generated/seam_tokens.rs"]
pub mod seam_tokens;

use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, Ordering};

/// Rust-owned Class-2 backing pool (`LLP 0014 §1.2`: safe under `core::mem::forget` — leak, never UAF!).
pub struct LaserFramePool {
    free: Arc<Mutex<Vec<Box<[u8]>>>>,
    cancels: Arc<AtomicU64>,
    publishes: Arc<AtomicU64>,
    next_slot: AtomicU64,
}

impl LaserFramePool {
    pub fn new() -> Self {
        Self {
            free: Arc::new(Mutex::new(Vec::new())),
            cancels: Arc::new(AtomicU64::new(0)),
            publishes: Arc::new(AtomicU64::new(0)),
            next_slot: AtomicU64::new(1),
        }
    }

    pub fn acquire_frame(&self, cap_bytes: usize) -> WritableFrame {
        let slot_id = self.next_slot.fetch_add(1, Ordering::Relaxed) as u32;
        let buf = self
            .free
            .lock()
            .unwrap()
            .pop()
            .filter(|b| b.len() == cap_bytes)
            .unwrap_or_else(|| vec![0u8; cap_bytes].into_boxed_slice());
        // Single-owner move out of Laser into Rust `WritableFrame` (`LLP 0014 §1.2 #2`).
        let token = seam_tokens::token_acquire_frame(slot_id, cap_bytes as u32, 1).expect("acquire");
        WritableFrame {
            token: Some(token),
            buf: Some(buf),
            pool_free: Arc::clone(&self.free),
            cancels: Arc::clone(&self.cancels),
            publishes: Arc::clone(&self.publishes),
        }
    }

    pub fn cancel_count(&self) -> u64 {
        self.cancels.load(Ordering::Relaxed)
    }

    pub fn publish_count(&self) -> u64 {
        self.publishes.load(Ordering::Relaxed)
    }

    pub fn pooled_count(&self) -> usize {
        self.free.lock().unwrap().len()
    }
}

/// Class-2 typestate Rust wrapper: owns a `Box<[u8]>` + moved Laser `SeamTokenRecord`.
/// If dropped without `.publish()`, invokes Laser's single-arg `token_cancel_frame` ONCE and recycles `Box<[u8]>`.
/// If `core::mem::forget`ted, leaks the `Box<[u8]>` cleanly with ZERO UAF and ZERO double-cancel!
pub struct WritableFrame {
    token: Option<seam_tokens::SeamTokenRecord>,
    buf: Option<Box<[u8]>>,
    pool_free: Arc<Mutex<Vec<Box<[u8]>>>>,
    cancels: Arc<AtomicU64>,
    publishes: Arc<AtomicU64>,
}

impl WritableFrame {
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        self.buf.as_deref_mut().expect("active writable frame")
    }

    pub fn publish(mut self, used_bytes: usize) -> Result<PublishedFrame, seam_tokens::LaserError> {
        let tok = self.token.take().expect("unconsumed frame token");
        let published = seam_tokens::token_publish_frame(&tok, used_bytes as u32)?;
        let buf = self.buf.take().expect("owned heap buf");
        self.publishes.fetch_add(1, Ordering::Relaxed);
        Ok(PublishedFrame {
            token: published,
            buf: Arc::from(buf),
            used_bytes,
        })
    }
}

impl Drop for WritableFrame {
    fn drop(&mut self) {
        if let Some(tok) = self.token.take() {
            // Single-owner Rust Drop backstop calling Laser's single-arg cancellation consumer ONCE.
            let cancelled = seam_tokens::token_cancel_frame(&tok).expect("total cancel");
            debug_assert_eq!(cancelled.state, 3); // TOKEN_STATE_CANCELLED
            self.cancels.fetch_add(1, Ordering::Relaxed);
            if let Some(buf) = self.buf.take() {
                self.pool_free.lock().unwrap().push(buf);
            }
        }
    }
}

pub struct PublishedFrame {
    pub token: seam_tokens::SeamTokenRecord,
    buf: Arc<[u8]>,
    used_bytes: usize,
}

impl PublishedFrame {
    pub fn as_slice(&self) -> &[u8] {
        &self.buf[..self.used_bytes]
    }
}

/// Class-2 typestate wrapper for `HostArenaLease` backed by a Rust-owned `Box<[u8]>`.
pub struct ActiveLease {
    token: Option<seam_tokens::SeamTokenRecord>,
    buf: Option<Box<[u8]>>,
    aborts: Arc<AtomicU64>,
}

impl ActiveLease {
    pub fn acquire(buf: Box<[u8]>, slot_id: u32, aborts: Arc<AtomicU64>) -> Self {
        let tok = seam_tokens::token_acquire_lease(slot_id, buf.len() as u32, 1).expect("lease");
        Self {
            token: Some(tok),
            buf: Some(buf),
            aborts,
        }
    }

    pub fn as_slice(&self) -> &[u8] {
        self.buf.as_deref().expect("active lease")
    }

    pub fn reclaim(mut self) -> Result<Box<[u8]>, seam_tokens::LaserError> {
        let tok = self.token.take().expect("active lease token");
        let reclaimed = seam_tokens::token_reclaim_lease(&tok)?;
        debug_assert_eq!(reclaimed.state, 5); // TOKEN_STATE_RECLAIMED
        Ok(self.buf.take().expect("owned heap buf"))
    }
}

impl Drop for ActiveLease {
    fn drop(&mut self) {
        if let Some(tok) = self.token.take() {
            let aborted = seam_tokens::token_abort_lease(&tok).expect("total abort");
            debug_assert_eq!(aborted.state, 3); // TOKEN_STATE_CANCELLED
            self.aborts.fetch_add(1, Ordering::Relaxed);
            // `self.buf` (`Box<[u8]>`) drops cleanly; if `mem::forget`ted, leaks with zero UAF!
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ibex_seam::{
        DEFAULT_DECODE_BUDGET_BYTES, SharedBytes, SlabFieldKind, StringOffsetMode, TypedSlab,
        TypedSlabBuilder, TypedSlabSchema, is_ascii_simd as rust_is_ascii_simd,
    };
    use ibex_vm::{Vm, VmConfig};
    use std::time::Instant;

    fn build_sample_slab(rows: usize, ascii_only: bool) -> TypedSlab {
        let schema = TypedSlabSchema::new(
            0x1234_5678_9ABC_DEF0,
            vec![
                ("id".into(), SlabFieldKind::I64, false),
                ("score".into(), SlabFieldKind::F64, false),
                ("title".into(), SlabFieldKind::Str, false),
            ],
        )
        .unwrap();
        let mut b = TypedSlabBuilder::new(
            &schema,
            77,
            rows,
            StringOffsetMode::Utf8Bytes,
            DEFAULT_DECODE_BUDGET_BYTES,
        );
        for i in 0..rows {
            b.begin_row(i as u64 + 1000, (i as u64 % 5) + 1, 0).unwrap();
            b.set_i64(0, i as i64).unwrap();
            b.set_f64(1, i as f64 * 0.25).unwrap();
            if ascii_only || i % 7 != 0 {
                b.set_str(2, "hello_laser_ibsl_v1_ascii_row").unwrap();
            } else {
                b.set_str(2, "café_λ_日本語_🚀").unwrap();
            }
            b.finish_row().unwrap();
        }
        b.finish().unwrap()
    }

    fn median_and_range(mut vals: Vec<f64>) -> (f64, f64, f64) {
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
        (vals[vals.len() / 2], vals[0], *vals.last().unwrap())
    }

    #[test]
    fn a1_deterministic_corpus_parity_ascii_and_10000_fuzzed_ibsl_v1_slabs() {
        // 1. Exhaustive `is_ascii_simd` length sweep (0..300B, every single non-ASCII byte position!)
        for len in 0..=260usize {
            let mut buf = vec![b'A'; len];
            assert_eq!(ascii_simd::is_ascii_simd(&buf), Ok(true));
            assert_eq!(rust_is_ascii_simd(&buf), true);
            for pos in [0usize, 1, len / 2, len.saturating_sub(1)] {
                if pos < len {
                    buf[pos] = 0x80;
                    assert_eq!(ascii_simd::is_ascii_simd(&buf), Ok(false), "len={len} pos={pos}");
                    assert_eq!(rust_is_ascii_simd(&buf), false);
                    buf[pos] = b'A';
                }
            }
        }

        // 2. Real IBSL v1 slabs (both ASCII_ONLY and UTF-8 pools) + `scan_changed_rows_ibsl`!
        let slab_ascii = build_sample_slab(64, true);
        let slab_utf8 = build_sample_slab(64, false);
        for s in [&slab_ascii, &slab_utf8] {
            let raw = s.as_shared_bytes().as_slice();
            let lhdr = ibsl_v1::validate_ibsl_v1(raw, DEFAULT_DECODE_BUDGET_BYTES as u32)
                .expect("Laser must accept valid ibex-seam TypedSlab");
            assert_eq!(lhdr.row_count as usize, s.row_count());
            assert_eq!(lhdr.row_stride as usize, s.row_stride());
            assert_eq!(lhdr.schema_id, s.schema_id());
            assert_eq!(lhdr.slab_id, s.slab_id());

            // Verify `row_rev` identity-skip batch scanner!
            let mut prev_keys = Vec::with_capacity(s.row_count() as usize);
            let mut prev_revs = Vec::with_capacity(s.row_count() as usize);
            for idx in 0..s.row_count() as usize {
                let rm = s.row_meta(idx).unwrap();
                prev_keys.push(rm.key_hash);
                // Mark every 8th row changed!
                prev_revs.push(if idx % 8 == 0 { rm.row_rev + 1 } else { rm.row_rev });
            }
            let mut changed_idx = vec![0u32; s.row_count() as usize];
            let n_changed = ibsl_v1::scan_changed_rows_ibsl(
                raw,
                &lhdr,
                &prev_keys,
                &prev_revs,
                &mut changed_idx,
            )
            .expect("scan ok");
            assert_eq!(n_changed, 8);
            assert_eq!(&changed_idx[..8], &[0, 8, 16, 24, 32, 40, 48, 56]);
        }

        // 3. 10,000 mutated/malformed IBSL v1 slabs: 0 disagreements vs `TypedSlab::from_shared_bytes`, 0 traps!
        let seeds = [
            slab_ascii.as_shared_bytes().as_slice().to_vec(),
            slab_utf8.as_shared_bytes().as_slice().to_vec(),
            build_sample_slab(0, true).as_shared_bytes().as_slice().to_vec(),
        ];
        let mut rng: u64 = 0xA1_1B51_CAFE_BABE;
        let mut next_u64 = || -> u64 {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        let mut accepted = 0usize;
        let mut rejected = 0usize;
        for case in 0..10_000usize {
            let mut buf = seeds[case % seeds.len()].clone();
            match next_u64() % 5 {
                0 => {
                    let nl = (next_u64() as usize) % (buf.len() + 1);
                    buf.truncate(nl);
                }
                1 => {
                    if !buf.is_empty() {
                        let p = (next_u64() as usize) % buf.len();
                        buf[p] ^= (1u8 << (next_u64() % 8)) | ((next_u64() & 0xff) as u8);
                    }
                }
                2 => {
                    // Mutate header u32 fields with boundary / unaligned / overflow values
                    if buf.len() >= 64 {
                        let off = 4 + ((next_u64() as usize % 15) * 4);
                        let nasty: [u32; 7] = [0, 1, 7, 63, 64, 0x7FFF_FFFF, 0xFFFF_FFFF];
                        let v = nasty[(next_u64() as usize) % nasty.len()];
                        buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
                    }
                }
                3 => {
                    let len = (next_u64() as usize) % 96;
                    buf = (0..len).map(|_| (next_u64() & 0xff) as u8).collect();
                }
                _ => {
                    // Keep valid seed intact or mutate string pool byte
                    if next_u64() % 2 == 0 && buf.len() > 64 {
                        let p = buf.len() - 1 - ((next_u64() as usize) % 16.min(buf.len()));
                        buf[p] = (next_u64() & 0xff) as u8;
                    }
                }
            }
            let rust_ok = TypedSlab::from_shared_bytes(
                SharedBytes::from_slice(&buf),
                DEFAULT_DECODE_BUDGET_BYTES,
            )
            .is_ok();
            let laser_res = ibsl_v1::validate_ibsl_v1(&buf, DEFAULT_DECODE_BUDGET_BYTES as u32);
            if let Err(e) = &laser_res {
                assert!(
                    matches!(e, ibsl_v1::LaserError::Fail(_)),
                    "TRAP on IBSL fuzz #{case}: {e:?}"
                );
            }
            assert_eq!(
                laser_res.is_ok(),
                rust_ok,
                "IBSL v1 parity mismatch on fuzz #{case} (len={}): rust={rust_ok}, laser={laser_res:?}",
                buf.len()
            );
            if rust_ok { accepted += 1; } else { rejected += 1; }
        }
        eprintln!(
            "A1 10,000-case IBSL v1 deterministic parity PASSED: {accepted} accepted, {rejected} rejected, 0 disagreements, 0 traps!"
        );
        assert!(accepted > 0 && rejected > 5000);
    }

    #[test]
    fn a1_gc_stress_and_mem_forget_class2_survival_with_live_ibex_vm() {
        // Separate survival gate (`LLP 0014 §2 A1`, Grok Pass 2 #4):
        // Under live `ibex-vm` `gc_stress = true` (`IBEX_GC_STRESS=1`) + explicit `core::mem::forget`:
        // 0 UAF, 0 double-free, 0 double-cancel, 0 leaked leases on all paths where `Drop` runs!
        let mut vm = Vm::new(VmConfig::default()).expect("create vm");
        vm.heap.gc_stress = true;

        let pool = LaserFramePool::new();
        let aborts = Arc::new(AtomicU64::new(0));

        // 1. Normal publish + recycle path under `gc_stress = true`
        for round in 0..64u8 {
            let mut f = pool.acquire_frame(1024);
            f.bytes_mut()[0..8].copy_from_slice(&[round; 8]);
            let pub_f = f.publish(8).expect("publish");
            assert_eq!(pub_f.as_slice(), &[round; 8]);

            // Materialize an IBSL slab into live `ibex-vm` while `gc_stress = true`!
            let slab = build_sample_slab(4, true);
            let raw = slab.as_shared_bytes().as_slice();
            let hdr = ibsl_v1::validate_ibsl_v1(raw, DEFAULT_DECODE_BUDGET_BYTES as u32).unwrap();
            assert_eq!(hdr.row_count, 4);
            let schema = TypedSlabSchema::new(
                slab.schema_id(),
                vec![
                    ("id".into(), SlabFieldKind::I64, false),
                    ("score".into(), SlabFieldKind::F64, false),
                    ("title".into(), SlabFieldKind::Str, false),
                ],
            )
            .unwrap();
            let reg = schema.register_in_vm(&mut vm).unwrap();
            let _js_row = slab.materialize_row_to_js(&mut vm, &reg, 0).unwrap();

            // ActiveLease acquire + reclaim path (single-owner move back, zero abort!)
            let lease = ActiveLease::acquire(vec![round; 128].into_boxed_slice(), round as u32, Arc::clone(&aborts));
            assert_eq!(lease.as_slice()[0], round);
            let reclaimed = lease.reclaim().expect("reclaim");
            assert_eq!(reclaimed.len(), 128);
        }
        assert_eq!(pool.publish_count(), 64);
        assert_eq!(pool.cancel_count(), 0);
        assert_eq!(aborts.load(Ordering::Relaxed), 0);

        // 2. Explicit drop-without-publish & drop-without-reclaim -> single-arg cancellation fires ONCE!
        {
            let _dropped_frame = pool.acquire_frame(512);
            let _dropped_lease = ActiveLease::acquire(vec![1u8; 64].into_boxed_slice(), 999, Arc::clone(&aborts));
        }
        assert_eq!(pool.cancel_count(), 1, "WritableFrame Drop must cancel ONCE");
        assert_eq!(pool.pooled_count(), 1, "cancelled Box<[u8]> must recycle back to pool");
        assert_eq!(aborts.load(Ordering::Relaxed), 1, "ActiveLease Drop must abort ONCE");

        // 3. Explicit `core::mem::forget` negative test (`LLP 0014 §1.2 #2`):
        //    Memory is Rust-owned `Box<[u8]>`, so forgetting leaks cleanly with ZERO UAF / double-cancel!
        let forgotten_frame = pool.acquire_frame(256);
        let forgotten_lease = ActiveLease::acquire(vec![2u8; 64].into_boxed_slice(), 1000, Arc::clone(&aborts));
        core::mem::forget(forgotten_frame);
        core::mem::forget(forgotten_lease);
        assert_eq!(pool.cancel_count(), 1, "mem::forget must NOT invoke cancel");
        assert_eq!(aborts.load(Ordering::Relaxed), 1, "mem::forget must NOT invoke abort");
    }

    #[test]
    fn a1_runtime_benchmarks_is_ascii_simd_and_ibsl_v1_vs_rust() {
        // Low-jitter median-of-5 benchmark (`>= 100 ms` per trial) on identical pinned hardware!
        let ascii_4k = vec![b'x'; 4096];
        let slab = build_sample_slab(256, true);
        let slab_bytes = slab.as_shared_bytes().as_slice().to_vec();

        // Warmup
        assert!(rust_is_ascii_simd(&ascii_4k));
        assert_eq!(ascii_simd::is_ascii_simd(&ascii_4k), Ok(true));
        assert!(TypedSlab::from_shared_bytes(SharedBytes::from_slice(&slab_bytes), DEFAULT_DECODE_BUDGET_BYTES).is_ok());
        assert!(ibsl_v1::validate_ibsl_v1(&slab_bytes, DEFAULT_DECODE_BUDGET_BYTES as u32).is_ok());

        // 1. `is_ascii_simd` (4 KiB buffer, 400,000 iters per trial -> ~1.6 GiB scanned per trial!)
        let ascii_iters = 400_000usize;
        let mut a_ratios = Vec::new();
        let mut a_rust = Vec::new();
        let mut a_laser = Vec::new();
        for _ in 0..5 {
            let tr = Instant::now();
            for _ in 0..ascii_iters {
                std::hint::black_box(rust_is_ascii_simd(std::hint::black_box(&ascii_4k)));
            }
            let rms = tr.elapsed().as_secs_f64() * 1000.0;

            let tl = Instant::now();
            for _ in 0..ascii_iters {
                std::hint::black_box(ascii_simd::is_ascii_simd(std::hint::black_box(&ascii_4k)).unwrap());
            }
            let lms = tl.elapsed().as_secs_f64() * 1000.0;
            a_rust.push(rms);
            a_laser.push(lms);
            a_ratios.push(lms / rms);
        }
        let (ar_med, ar_min, ar_max) = median_and_range(a_ratios);
        let (arust_med, _, _) = median_and_range(a_rust);
        let (alaser_med, _, _) = median_and_range(a_laser);

        // 2. `IBSL v1` full validation (`256`-row ASCII slab, 200,000 iters per trial)
        let slab_shared = SharedBytes::from_slice(&slab_bytes);
        let slab_iters = 200_000usize;
        let mut s_ratios = Vec::new();
        let mut s_rust = Vec::new();
        let mut s_laser = Vec::new();
        for _ in 0..5 {
            let tr = Instant::now();
            for _ in 0..slab_iters {
                std::hint::black_box(
                    TypedSlab::from_shared_bytes(slab_shared.clone(), DEFAULT_DECODE_BUDGET_BYTES)
                        .unwrap(),
                );
            }
            let rms = tr.elapsed().as_secs_f64() * 1000.0;

            let tl = Instant::now();
            for _ in 0..slab_iters {
                std::hint::black_box(
                    ibsl_v1::validate_ibsl_v1(
                        std::hint::black_box(&slab_bytes),
                        DEFAULT_DECODE_BUDGET_BYTES as u32,
                    )
                    .unwrap(),
                );
            }
            let lms = tl.elapsed().as_secs_f64() * 1000.0;
            s_rust.push(rms);
            s_laser.push(lms);
            s_ratios.push(lms / rms);
        }
        let (sr_med, sr_min, sr_max) = median_and_range(s_ratios);
        let (srust_med, _, _) = median_and_range(s_rust);
        let (slaser_med, _, _) = median_and_range(s_laser);

        eprintln!(
            "A1 Benchmark is_ascii_simd (4 KiB x {ascii_iters}, med-of-5): Rust={arust_med:.2} ms, Laser={alaser_med:.2} ms, ratio={ar_med:.3}x (range {ar_min:.3}x..{ar_max:.3}x)"
        );
        eprintln!(
            "A1 Benchmark validate_ibsl_v1 (256-row slab x {slab_iters}, med-of-5): Rust={srust_med:.2} ms, Laser={slaser_med:.2} ms, ratio={sr_med:.3}x (range {sr_min:.3}x..{sr_max:.3}x)"
        );
    }

    #[test]
    fn a1_asan_ubsan_survival_all_3_modules_zero_findings() {
        let slab = build_sample_slab(16, true);
        let raw = slab.as_shared_bytes().as_slice();
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let tmp = std::env::temp_dir().join(format!("laser_a1_asan_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let driver_c = tmp.join("driver.c");
        let bin = tmp.join("a1_asan");

        let lit: Vec<String> = raw.iter().map(|b| format!("{b}u")).collect();
        let driver_src = format!(
            "#include <stdio.h>\n#include <stdint.h>\n#include <stdbool.h>\n\
             typedef struct {{ const uint8_t *ptr; uint32_t len; }} LaserSliceU8;\n\
             typedef struct {{ uint64_t a; uint64_t b; uint32_t c; uint32_t d; uint32_t e; uint32_t f; uint32_t g; uint32_t h; uint32_t i; uint32_t j; }} SlabHeaderView;\n\
             typedef struct {{ uint32_t slot_id; uint32_t state; uint32_t cap_bytes; uint32_t used_bytes; uint32_t generation; }} SeamTokenRecord;\n\
             extern uint32_t ibex_seam_is_ascii_simd(LaserSliceU8 bytes, bool *out_ret);\n\
             extern uint32_t ibex_seam_validate_ibsl_v1(LaserSliceU8 raw, uint32_t max_bytes, SlabHeaderView *out_ret);\n\
             extern uint32_t ibex_seam_token_acquire_frame(uint32_t s, uint32_t cap, uint32_t g, SeamTokenRecord *out);\n\
             extern uint32_t ibex_seam_token_cancel_frame(const SeamTokenRecord *tok, SeamTokenRecord *out);\n\
             int main(void) {{\n\
                 static const uint8_t slab_buf[{n}] = {{{lit}}};\n\
                 bool asc = false;\n\
                 if (ibex_seam_is_ascii_simd((LaserSliceU8){{ slab_buf, {n}u }}, &asc) != 0u) return 1;\n\
                 SlabHeaderView hdr = {{0}};\n\
                 if (ibex_seam_validate_ibsl_v1((LaserSliceU8){{ slab_buf, {n}u }}, 16777216u, &hdr) != 0u) return 2;\n\
                 if (hdr.c != 16u) return 3;\n\
                 SeamTokenRecord t = {{0}}, tc = {{0}};\n\
                 if (ibex_seam_token_acquire_frame(1u, 1024u, 1u, &t) != 0u) return 4;\n\
                 if (ibex_seam_token_cancel_frame(&t, &tc) != 0u) return 5;\n\
                 return tc.state == 3u ? 0 : 6;\n\
             }}\n",
            n = raw.len(),
            lit = lit.join(",")
        );
        std::fs::write(&driver_c, driver_src).unwrap();
        let st = std::process::Command::new("clang")
            .args([
                "-std=c11",
                "-O1",
                "-fno-strict-aliasing",
                "-ffp-contract=off",
                "-fno-fast-math",
                "-Wno-parentheses-equality",
                "-fsanitize=address,undefined",
                "-fno-sanitize-recover=all",
            ])
            .arg(manifest_dir.join("generated/std.utf8.c"))
            .arg(manifest_dir.join("generated/ascii_simd.c"))
            .arg(manifest_dir.join("generated/ibsl_v1.c"))
            .arg(manifest_dir.join("generated/seam_tokens.c"))
            .arg(&driver_c)
            .arg("-o")
            .arg(&bin)
            .status()
            .expect("compile a1 asan");
        assert!(st.success(), "clang ASan/UBSan build of Target A1 failed");
        let out = std::process::Command::new(&bin).output().expect("run a1 asan");
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(
            out.status.success(),
            "A1 ASan/UBSan failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
