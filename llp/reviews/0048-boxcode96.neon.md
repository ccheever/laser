# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/boxcode96.txt, SHA-256 c9c9cc3a3340d9a2e93e550f03aa66e24ba80fd73bb0d7a278595ec238d4d0a7

**Reproducibility & Correctness**
- **Missing artifacts:** `run.py` lists four schedules (`scalar`, `packed`, `word`, `sixteen`), but only three `.lsrm` files appear; toolchain versions, CPU/OS, and offline deps are unpinned; `run.py` rebuilds `a1571d3b` instead of verifying the stated SHA-256.
- **Unmet protocol:** Required helper calls, clobber rejections, and memory/rounding mutations are absent. `test-region --replay` is not a static equivalence proof; `time.rs` skips `n=0` and mutates only `scalar/first/0`.
- **Missing SIMD:** K listings use GPR SWAR only, preventing NEON parity.

**Fairness & Rust Challenge**
- **Asymmetric contracts:** `laser_trial` hoists validation and `groups=n/GROUP` outside `Instant::now()`, passing raw pointers; `Safe`/`Neon`/`Expert` chunk inside the loop, while `Portable` times `downsample` validation.
- **Handicapped Rust:** `-Coverflow-checks=on` diverges from shipping Rust (`--release` defaults off) and can block auto-vectorization; `chunks` omits length-equality asserts enabling better LLVM codegen. No shipping Rust app exists here.

**Measurement Bias & Blind Spots**
- Repeating identical ≤9.6 KB buffers with `black_box` outside the loop measures L1-resident throughput only; no core pinning/frequency control; `gap.s` omits `libcontrols` placement; `box_row` ignores 2D row pitch.

**Minimum Fixes**
- Pin toolchains/SHA-256; include all listings and helper/mutation controls; compile Rust with default release flags and length asserts; match timed entry contracts across arms; stream multi-row/strided buffers with per-iteration barriers.

**How K Could Beat Rust (Same Guarantees)**
- Support verified NEON/SVE in `machine` regions so safe K emits exact `vpaddlq`/`vpadalq`/`vrshrn` schedules without `unsafe` intrinsics, leveraging `requires`/disjointness proofs to eliminate bounds, aliasing, and tail overhead that constrain LLVM.
