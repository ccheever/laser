# LLP 0047.010.003, Two live values — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/crossingstudy.txt, SHA-256 d5ea0c8d921428c29e8e4dfa93aeea81e366cc029e486d99377fe85ba0127873

### Design Review: Six-Way Experiment

**Selection Claims Challenged**
Deepening Sprig (`open`) and Rill (`spec`) is premature. Sprig’s revised checker **accepted a wrong-operand XOR fault** (`0xca090129`)—a false certificate that invalidates its assurance claim—and delegates lowering and ABI to Apple `clang -O2` (large TCB). Rill runs **~19x slower than K** (all-stack baseline) and forbids calls, SIMD, callee-saved pins, and frame compaction. Meanwhile, `values` used fewer tokens (1,022) and tool lines (363–419), ran near Sprig (~1.86x K), and caught *both* blind translator faults, yet was skipped. Both follow-ups also branched from *original* freezes (missing XOR-to-OR) and are uncomposed with the concurrent-loan branch. Shared Codex tooling weakens independence claims.

**Authoring, Assurance, Control (Sprig vs. Rill)**
- **Authoring:** Both cut public tokens vs. K (1,243/1,195 vs. 1,761 excl. inline asm), though `values` and `assembly` are smaller. K’s ordinary `braid` already worked once the separate `11c6b057f` listing bug was patched.
- **Assurance:** Neither shrinks K’s TCB. Sprig’s `check.py` proves neither placement nor semantics and failed the blind operand check. Rill validates pins only against its own unverified baseline compiler and checks static counts, not runtime reachability.
- **Control:** Sprig’s `x9–x15`/`x19–x22` pins are clang inline-asm materialization points, not whole-lifetime reservations; clang still controls scheduling and spills. Rill enforces exact `x9, x12–x15` slots only in leaf functions.

**Rust & Assembly Comparisons**
Speedups over optimized NEON Rust and expert assembly are **algorithmic, not linguistic**. Translating K’s adjacent-carry and pass-change algorithm in frozen Sprig (`open-adjacent`) cut runtime from ~1.77x K to ~1.13x K, flipping ~1.13x slower than Rust and assembly to ~0.73x and ~0.71x faster. Without giving Rust and assembly the same algorithm, no language win exists. There is also no shipping Rust or production comparison—only 113 zero-reset graphs on a flat C ABI against partial K proofs (`--prove-asm`).

**How K Can Beat Rust With Equal Guarantees**
To beat equal-algorithm Rust with the same safety, K must: (1) prove bounds, alignment, and disjointness once at entry to remove inner-loop checks without `unsafe`; (2) support verified register and SIMD placement across six-buffer loops where LLVM spills; and (3) replace partial `--prove-asm` with independent linked-binary semantic verification (op, operands, memory, control flow).

**Recommendation & Decisive Check**
- **Withdraw** original Tide; **quarantine** Sprig’s checker; **no ratification**.
- **Retain** only as probes: `values`, Sprig’s callee-save pin syntax, and Rill’s differential-check idea.
- **Decisive check before K changes:** (1) Benchmark safe and shipping Rust using K’s *exact* adjacent-carry algorithm to isolate language margin; (2) compose register-control and concurrent-loan branches (`partition.md` positive and negative) and re-run blind semantic-fault injection on linked binaries.
