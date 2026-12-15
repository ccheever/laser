# LLP 0041, Revised research and three proposals — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/language143.txt, SHA-256 67801a5ef33c41c05f2f2b5d57130acbd0789f77b5b4bbcbe106f43e804e03b0

**Independent Review: LLP 0041 and Draft RFCs 0041.000–0041.002**

This review separates permission to run bounded compiler trials from production adoption; nothing here ratifies any RFC or certifies Exact3 replacement readiness.

### LLP 0041 Research Critique
LLP 0041 is candid about parity gaps: no comparison against tuned Rust cleared in shared-box runs (floats lost 4.9%–9.1%), Drift regressed 24%–30%, streaming music trailed improved Rust (+13.74%, CI spanning zero), and decimal parsing lost to Rust’s standard parser. However, the research admits its fix ordering is unmeasured and selects three small front-end items while leaving larger parallel-porting risks unresolved:
- **Speed vs. equal Rust:** Regressions stem from call/copy boundaries, small-budget batching, and layout—not constant syntax or import hints. Retaining a scalar/slice-only K boundary forces cross-module facades that increase marshaling overhead.
- **Portability:** Dynamic `usize` remains 64-bit in Pilot and type tables but `size_t` in the C ABI (32-bit on Wasm). Fixing only constant `usize` leaves runtime portability broken.
- **Verification gaps:** `before/*.json` shows `lean_total_sites: 0` on folded constant overflow and `certify_ok: true` even when `mismatch.json` reported a type error.

### LLP 0041.000 — Constant Checks
**Verdict: Approve for trial with must-fix items.**
The soundness bug is severe and proven (`probe.sh` / `before.values`: `u8 256 -> 0`, `bool 7 -> 1`, `u32 -1 -> ffffffff`, `u32 1<<32 -> 0`, `u64 MAX+1 -> 0`).
**Must-fix items and tests:**
1. **Byte vs. `u8` representation:** `eval_const_expr` currently handles `BinOp` only on `ConstVal::Int`, not `ConstVal::Byte`, while `compute_lsri_bytes` hashes `u8=` and `i=` differently. Specify exact mixing rules and verify `.lsri` hash stability.
2. **Signed minima:** Recursion in `eval_const_expr` will reject `i64::MIN` unless unary `-` intercepts `magnitude()` before range-checking the inner literal, mirroring `lower_expr_to_pure`.
3. **Shift RHS typing:** Currently `rhs` evaluates with the LHS `expected_ty`, breaking cross-width shift counts. Define RHS typing for literals, named constants, and subexpressions.
4. **Cache invalidation & portability:** Bump the `.lsri` version (currently `v2`) so stale caches cannot bypass new rejections. Add 32-bit Wasm vs. 64-bit native C-compiler tests for `usize` boundaries and set explicit revise/withdraw thresholds for corpus breakage.

### LLP 0041.001 — Named Floating Literals
**Verdict: Revise before trial.**
Authoring evidence is weak: 25 of 30 typed float locals in `geometry.lsrk` and `turn.lsrk` are `0.0`, `1.0`, `0.5`, or `2.0`, and the Rust scan counts raw identifier occurrences rather than uses. Alternatives—float literal suffixes (`0.0f32`) or contextual typing in binary expressions—would remove far more repetition without introducing a restricted constant subset.
**Must-fix items and tests:**
1. **Rust parity hazard:** Preserving `f64 -> f32` double-rounding (`1.0000000596046448` -> `0x3f800000` vs. Rust `0x3f800001`) silently breaks bit-exact parity during porting. Either warn/reject double-rounded `f32` literals or justify why silent divergence from equal Rust is acceptable.
2. **Bit-exact hashing & `-0.0`:** Hash `f32` as `u32` bits and `f64` as `u64` bits in `.lsri` and private hashes; test unary `-0.0`, subnormals, and contract lowering in Pilot and C.
3. **Keep test:** Measure actual duplication reduction against suffixes or contextual typing, not merely instruction equivalence to locals.

### LLP 0041.002 — Explain Restricted K Imports
**Verdict: Approve for trial with must-fix items.**
Low risk and avoids premature record-ABI expansion, but implementation boundaries have gaps:
**Must-fix items and tests:**
1. **Warm-cache contradiction:** `k_interface` strips non-scalar signatures before caching; keeping diagnostic context only in memory means cold (source) and warm (`.lsri`-cached) builds will emit different diagnostics, contradicting the RFC’s own stability test.
2. **Privacy leaks:** Verify `LSR0203` *and* follow-on `LSR0202` (unused import) produce byte-identical text and JSON for missing, private, and private `@export_abi` symbols.
3. **Filter edge cases:** Explicitly test `pub fn` returning `Unit` and projected parameters against `restrict_interface`.

### What Should Precede Parallel Porting
Run **0041.000** first (correctness blocker). Before broad parallel Exact3 ports, however, resolve **dynamic `usize` Wasm/native portability** and establish a **cross-module state/batching pattern** (opaque handle or flat-copy convention plus credit/refusal harness); both matter far more for correctness and tuned-Rust parity than 0041.001 or 0041.002.
