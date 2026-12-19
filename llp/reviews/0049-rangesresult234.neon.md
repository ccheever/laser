# LLP 0049.017.012.002, Consecutive ranges in one entry — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent implementation assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangesresult234.txt, SHA-256 74b7c4add2597050c194ea46150a1394ab1b9b6c7aef8927407c7ba48b489773

**Verdict: Keep experimentally** (development only, no ratification; Rust remains in production).

**Review Concerns:** Satisfied in this narrow experimental scope.
- **ABI blockers:** Resolved. Single-range record returns route through `ranges::program`, and constructor lowering preserves declaration slot order, verified by reversed-field and negative tests.
- **Zero-index rule:** Sound. `Stage.initial` is purely a hint; `Stage.localEdge` enforces maximal phase and unused steps, so `stageRun` proves `i = 0` on every arrival without weakening progress.
- **Budgets:** Aligned. `preflight` now bounds `specialize` under `withIndex` for both `false` and `true`, and statement/expansion limits (256/1024) are tested.
- **Proof boundaries:** Explicitly delimited. Lean proves modeled trace equivalence (`allLengths`); the driver verifies exact linked words and rejects substitutions (including the unexecuted `w4,w5`→`w4,w4` image). `Quad.apply` currently lacks cell stores (though propagating `permit` explicitly remains good hygiene). Frontend, ABI, caller exclusivity, and hardware stay outside the TCB (`runtime_binding_verified:false`).

**Challenging Rust Comparisons (Timing vs. Qualification):**
These paired medians across three link orders are microbenchmark timings, not production qualification; no shipping equivalent exists, and `calibrate` (with a worked example) is language triage, not an expert-assembly trial. `cascade` beats `inline16` at `n=257` (~0.90×) and fixed `7..17`, but loses to `inline16` (1.12–1.18×), `rust` (1.11–1.20×), and `fused`/`fused4` (1.27–1.48×) on mixed short `n=0`, and ties at `4096`. Meanwhile, scalar `exchange` and `calibrate` trail optimized Rust by 3–9× because LLVM auto-vectorizes. Comparing hand-tuned NEON K against `ordered` (volatile) or scalar Rust is asymmetric.

**Highest-Value Next Improvement:**
To beat optimized Rust with identical safety and ordering guarantees, add proved vector stores to `Quad` (with explicit write permissions) to vectorize write passes like `integrate` and `calibrate`, and trim short-input (`n=0`) dispatch/setup overhead where Rust still wins.
