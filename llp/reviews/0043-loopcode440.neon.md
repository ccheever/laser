# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode440.txt, SHA-256 63cd98ba0419354d3959330e02941b67c85882db7860b9766a7a46c0bb08cc80

**Remaining Blockers**
1. **Fixed 750 ms wait ceiling (`object_work.rs`)**: Works on 435–552 ms micro-benchmarks (`sprint3.out`), but any module exceeding 750 ms in Clang stalls every waiter for 750 ms before triggering a thundering herd of duplicate builds, hurting both CPU and wall time.
2. **Missing RFC test coverage**: `effects.rs` lacks end-to-end tests for call cycles, cross-module name collisions, and unresolved/ambiguous imports (RFC `0043.044.000`). `object_work` lacks integration coverage for forced checks, target/symbol-prefix isolation, and compiler-failure fallback (RFC `0043.044.002`).
3. **Classification mismatch (`effects.rs`)**: `Arena.fill` is emitted as `MemoryEffect::Grow` but falls into `K_ALLOC_STORAGE` instead of `K_ALLOC_GROW` in `Trace::description`.

**Challenging Rust Comparisons & Speedups**
Comparing 4-way cold `clang` deduplication against Rust is skewed: `rustc` pipelines metadata and codegen in-process without C11 emission or external spawns, while K's warm path still takes 137–170 ms. K can close this gap while preserving fail-closed guarantees by:
- Skipping full `.o` BLAKE3 re-reads on warm hits (`checked_object_hit`) using read-only CAS blobs with inode/size verification and background integrity checks.
- Replacing `clang` process spawns and temp-file I/O with in-process codegen (LLVM/Cranelift) or a persistent compilation worker.
