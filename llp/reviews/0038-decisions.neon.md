# LLP 0038 and 0038.000, repeated tokens and spaces — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0038.
**Input:** Laser-Decisions.qvOLoy/panel/decisions.txt, SHA-256 971037788d481964bad5b7c78772e523bccbe6772a04effd7080219833c18440

**Recommendation (Example vs. Adoption)**
Conditionally **keep** the revised kernel in the *experimental example* only if the pending full-workload benchmarks (both link orders) meet `plan.md`'s gate: a resolved mixed-text section gain over prior K across both layouts with no resolved primary regression. Keeping an example only requires demonstrating a clean, verified improvement over prior K. **Adoption** into Exact3 is a much higher bar—requiring at least parity with *both* shipping Rust and matched optimized Rust across every primary section and integrated job, plus realistic text, styling, shaping, and poll-latency bounds. Retain shipping Rust; no new port or automatic replacement.

**Consequential Issues**
1. **Unmeasured finalist and synthetic bias.** The corrected kernel has not yet been timed on full workloads in either link order (the 37% screen used the buggy draft). Moreover, `inputs.rs` repeats single ~60-character lines 72–128 times, flattering branch predictors and repeated-token shortcuts (`ID`/`H2`/`H3`/`RI`). `plan.md` also leaves unclear whether regressions on the held-out `corpus` (18 `breaks.txt` passages) block retention.
2. **Asymmetric Rust comparison and redundant forced arm.** In full runs, `candidate.rs` can inline into `Decisions::refill`, whereas K pays an `@export_abi` call, `Result` unwrap, and length assertion—conflating FFI overhead with kernel codegen. Meanwhile, normal and forced optimized K objects are byte-identical (Clang elides both bounds checks), making the release forced arm a duplicate control rather than a check-cost measure.
3. **Proof scope gaps.** `Window.lean` proves equivalence only against *prior* K, not UAX #14 or shipping Rust. It trusts the unverified `extract.rs` TypedIR translator, `bv_decide`'s native axiom, C codegen, and Clang, and omits the Rust adapter's buffering, 10-bit masking, and edit invalidation.
4. **Brittle rule duplication.** Duplicating UAX #14 logic into hand-tuned fast paths already caused the `DOTTED`+`VF` bug and adds 208 bytes of compiled text that may hurt instruction cache or prediction on varied inputs.

**Can K Run Faster Without Weakening Guarantees?**
Yes. Zero runtime checks remain in the optimized K loop—K's safety, `no_alloc`, and `ensures` guarantees are not the bottleneck. Standalone microbenchmarks already show single-file K matching or beating matched Rust (`0.696` vs `0.723 ns/word` alphabetic; `7.769` vs `8.687` random). Remaining overhead stems from chained branch disjunctions, 16-token refill frequency, and the opaque C-ABI boundary—all reducible without weakening proofs or ownership.

**Actionable Improvement**
*Source (no language change):* replace the 14-way `b==...` disjunctions in `transition` with constant bitmask checks (split across two `u32` masks if K lacks `u64`), cutting branches and code size while remaining `bv_decide`-verifiable. *Compiler/ABI:* lower proven `no_alloc`/`no_trap` `@export_abi` functions to direct value returns (dropping `Result` status wrappers) and evaluate release-only C/Rust LLVM LTO.

**Confidence and Limits**
*High confidence* in the methodological, proof-scope, and structural findings; *low confidence* in net performance until the corrected kernel is timed across all five workloads in both link orders. Review is limited to provided artifacts; neither revised-kernel disassembly nor full-workload timings exist yet.
