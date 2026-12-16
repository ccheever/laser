# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode441.txt, SHA-256 685c756f0219ab4f21fe72a35a6cdd4d092acd0fcec23d62fd2836b91198342b

**Concrete blocker:**
- `object_work::tests::simultaneous_certificate_variants_and_native_options_remain_separate` calls `replayed_object` without setting `LASER_SHARE_NATIVE_BUILD=1`. Because `replayed_object` bypasses `object_slot` unless that env var is `"1"`, the opposite-certificate race and altered-target/prefix tests never exercise the opt-in locking path; thread an explicit option instead of reading process-global env.

**Comparisons & K speedups:**
- `sprint3.out` shows +6.8% median (+16.8% upper) warm wall variance on `rank` with 0 Clang runs, indicating multi-process jitter dominates ~130 ms runs rather than lock metadata. Comparing K’s per-module C11+`clang` spawns against Rust’s in-process incremental `rustc` conflates driver/process overhead with verification guarantees.
- While preserving Lean-checked guarantees, K can run faster by compiling verified IR+mask in-process (eliminating C11 formatting, temp-file staging, and `clang` forks) and compiling module graphs in one session to amortize process startup and `detect_toolchain_fingerprint` probes.
