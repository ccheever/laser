# LLP 0041, Research and three proposals, first review — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/language142.txt, SHA-256 287866925ce3e7fafe083f7b1fc03baa802a566fbdcacbcaace83f407c0d176a

**Independent Design Review: LLP 0041 and RFCs 0041.000–0041.002**
*(Review only; no adoption or ratification.)*

### LLP 0041 (Research)
LLP 0041 candidly documents the real blockers to shipping K replacements: **no benchmark cleared tuned/equal Rust** (Drift regressed 24–30%; floats lagged tuned Rust by 4.9–9.1%; music was +13.74% vs. improved Rust), Lean4 portable-K proofs missed mutable-state/queue bugs and do not certify native code or ABI, and cross-target execution (x86/Android/wasm32) is unverified. Yet its action plan pivots to three small front-end changes, only one of which (0041.000) is a soundness blocker. Moreover, its authoring evidence for 0041.001 is weak: `examples/game/geometry.lsrk` shows the 30 typed `let` bindings are mostly `0.0`, `1.0`, `2.0`, and `0.5`—not shared domain coefficients—caused by missing contextual `f32` inference (`literal_operand` handles `Expr::Int`, not `Expr::Float`). Finally, the 920/100,542 scalar filter is admittedly inadequate, yet no replacement progress metric is proposed.

---

### LLP 0041.000 — Check constants at declared width
**Verdict: Revise & Proceed (Soundness blocker before parallel porting).**
The probes prove a severe soundness hole: `u8=256`, `bool=7`, `u32=-1`, and `u32`/`u64` overflows all verify (`ok: true`).

**Must-fix items & tests:**
1. **Shift-count & signedness bug:** Matching runtime shift masking (`& 7/31/63`) still silently accepts `1 << 32` on `u32` (yielding `1` instead of `0`) and `1 << -1` on `i32` (masking `-1` to `31`). Reject out-of-range/negative constant shift counts, or explicitly justify and test signed counts.
2. **Portability (`usize`):** `mask_const_int` treats `Usize` as 64-bit, breaking `wasm32` parity. Specify fixed-64 vs. target-width semantics and test 32-bit targets.
3. **Eliminate double diagnostics:** When `eval_const_expr` emits an inner error (e.g., `LSR0117`) and returns `None`, `Item::Const` also emits `LSR0114` (seen in `before/float.json`). Return `Result` or suppress fallback.
4. **Type holes:** Reject `ByteStr` for non-`Slice[u8]` types, check referenced `const_by_name` types (`const A: i32=-1; const B: u32=A`), and define `Byte` vs. `u8` arithmetic.
5. **Strengthen keep test:** Require Pilot, C, and Lean4 agreement on boundary values and zero duplicate diagnostics.

---

### LLP 0041.001 — Named floating literals
**Verdict: Defer / Revise (Not a parallel-porting blocker).**
`geometry.lsrk` undercuts the motivation: repeated locals are `0.0`/`1.0`/`2.0`/`0.5`, while domain constants (`1.0e38`, `0.00001`, `1.175e-38`) are single-use. Extending `literal_operand` to `Expr::Float` (or adding `f32` suffixes) solves the boilerplate without module-level `const ZERO`.

**Must-fix items & tests (if pursued):**
1. **Rust parity (double rounding):** Parsing decimal→`f64`→`f32` can differ from Rust's direct decimal→`f32` on midpoint values. Parse directly or document/test the divergence.
2. **Bit-exact hashing & lowering:** Hash raw `u32`/`u64` bit patterns in `.lsri` (preserving `-0.0`), and verify `-0.0` survives C emission, Pilot, and Lean4 contracts.
3. **Revise keep test:** Compare authoring clarity against contextual `f32` literal inference, not only typed locals.

---

### LLP 0041.002 — Explain restricted K imports
**Verdict: Revise (Low priority; optional).**
`elaborate_one` already emits a K-specific hint stating the scalar/slice rule; only the primary message is misleading.

**Must-fix items & tests:**
1. **Incremental determinism:** Keeping rejection context only in memory outside `.lsri` means cached incremental builds will degrade to the generic error while fresh builds show detail. Test cached-`.lsri` vs. fresh builds.
2. **Privacy leak:** Reporting the "first unsupported component" must not print non-`pub` type names referenced in a `pub fn` signature; report parameter position/kind only and add a privacy test.
3. **Scope clarity:** Explicitly handle or document `pub const`/`record`/`sum` imports under the same rule.

---

### What Should Precede Parallel Porting
After 0041.000, the highest-leverage prerequisite is not 0041.001/0041.002 but a **mandatory pre-handoff verification and equal-Rust parity gate**: (1) automated equal-algorithm Rust vs. K benchmarks (time, allocations, stack/code size, tail latency) across x86, arm64, and wasm32; and (2) differential value-oracle plus refusal/cancellation/credit-charge trace suites to catch the stateful bugs Lean4 portable-K proofs currently miss.
