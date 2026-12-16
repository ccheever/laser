# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrytest61.txt, SHA-256 1df8c02d571aedd4730add087f19b252279881f78cde7a1934ab3afbb607c437

**Broader Traversal Defects & Safety**
- `walk_compact.rs` (`tuned`) checks `n > u32::MAX as usize`, permitting `n == u32::MAX` where sentinel `u32::MAX` collides with `i + 1` at `i = n - 1`; reject `n >= u32::MAX as usize`.
- In `carry.lsrk`, `step` overwrites `v4` and `v5` via `ldp q4, q5` without explicit K clobbers, relying on opaque backend tracking.
- `observe()` in `walk.py` only confirms `step`'s 6 words appear in `_exact_solve`; it never checks `solve`'s back-edge for spills, clobbers, or lane moves, missing the RFC's persistence bar.
- `walk_checks.rs` random graphs emit at most one handler per row, under-testing multi-handler joins.

**Measurement Confounds**
- Under `--carry` (`feature="broad"`), `walk_graph.rs` enables broad carry in both `flat` (`CARRY=false`) and `carried` (`CARRY=true`), differing only in 1 vs 4 diff chains. Yet `rows_exact`, `rows_portable`, and `rows_internal` compare 4-chain K against 1-chain Rust, while `live_direct_kexact` uses 4-chain `carried`.
- `repeat()` times buffer zeroing and `assert!`, diluting solver deltas; `pairs.rs` uses `rounds = 2` for `live_`, `analysis_`, and `emit_`, amplifying timer/OS jitter.

**Isolated Contiguous Probe (`chain.rs`, `chain.py`)**
- As a separate placement test (zero start, no graph or diff checks), `authored` is memory-safe on Arm64 (guarded non-empty multiple-of-4 length, disjoint slices, implicit memory/flag clobbers), and `vector.c` avoids alignment UB via `memcpy` under Rust-enforced slice exclusivity.
- Still, `exercise()` overlaps `defs` and `uses` by one `u64` (unaligned `uses`, shared cache lines), unlike `Graph`. Freezing 51 Clang 22.1.8 words (`PIN`) only checks that brittle micro-kernel, not whole-loop lowering.

**Challenging Rust & Actionable Fixes for K**
- Shipping `ibex_aot` is an unoptimized baseline; `tuned` (`walk_compact.rs`) is an asymmetric control that drops K's guarantees (omits `valid()`, empty-scratch checks, pass `limit`, and `RegSet` copying).
- To beat optimized Rust with identical bounds/fuel/no-alloc guarantees:
  1. Keep `v0..v3` in SIMD across fallthrough runs by folding `after` XOR-diff updates and paired stores into a certified vector block (or native 4-word SIMD lowering), eliminating vector-to-GPR lane transfers.
  2. Write directly into `RegSet`-layout buffers (removing the FFI copy) and fuse `first`-use accumulation into preparation.
  3. Align `rows_*` controls (4-chain vs 4-chain), raise `rounds`, and verify `_exact_solve`'s back-edge directly.
