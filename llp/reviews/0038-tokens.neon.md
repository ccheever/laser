# LLP 0038, resolving tokens across windows — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the preliminary research, implementation and first comparison. Dispositions are in LLP 0038.
**Input:** Laser-Tokens.iLwx9e/panel/port.txt, SHA-256 6457a1cac55520211ff90e950cdad6c3e3a165f0bf6f05d08179ebc138e73434

### Recommendation
**Retain** the integrated research example and **keep Exact3 on shipping Rust**. Correctness, ownership, and suspension parity are well-tested, and the recorded baselines are instructive. **Do not open a new language sub-RFC yet** (keep `0038.000-forced-checks.rfc.md`): current data points to host-staging and FFI boundary costs rather than a demonstrated K language gap.

### Prioritized Findings

#### 1. Confounded and Drifted `Matched Rust` Control (Defect)
`Matched Rust` is not a clean control for K kernel performance:
- **Inlining confound:** `resolve-rust.rs` is an ordinary in-crate Rust function without `#[inline(never)]` or `extern "C"`. LLVM can inline it into `scan_window`, scalarize `words`, and optimize across `emit`, conflating FFI boundary cost with K codegen.
- **Algorithmic drift in `decide`:** `candidate.rs` omits `k.lsrk`'s `ZW` fast path and restricts the letter fast path to `AL` (dropping `HL` and `last == ZW`), so `rules`/`css`/`job` controls are not identical.
- **Action:** Align `candidate.rs` with `k.lsrk` and add an `#[inline(never)] extern "C"` Rust control to separate call overhead from codegen.

#### 2. Benchmark Coverage and Frozen-Plan Reporting Gaps (Defect)
- **Missing scheduled and callback token benchmarks:** `measured_tokens` only times the unscheduled path with constant-foldable `|_| true`; scheduled tokenization (`Parts`, `paid`, `checkpoint().await`) and non-trivial `strict` callbacks are never timed in isolation.
- **Missing compiler observations:** The frozen plan requires compiler observations, yet the draft only *infers* Matched Rust inlines `resolve`, omitting disassembly/IR evidence for the +6.4%–26.3% K-vs-Matched token gap and omitting `prior`/`matched` cost tables.
- **Unpaired round:** `time.py` runs 17 rounds (`0..16`), leaving round 16 unpaired—contradicting "Each pair of consecutive rounds reverses randomized arm order." Use an even round count or note the unpaired round.

#### 3. Sound Suspension, but Fragile ABI and Unproved Host Preconditions (Defect / Ergonomics)
Ownership and suspension are sound: `words`/`source` stay in `scan_window`'s synchronous frame, `paid` preserves exact `work.due()` cadence, and `strict` never fires past a due checkpoint. However:
- **Overloaded bit layout:** Bit 7 means `CONTEXT`, `REPLACE`, `EAST`, and `NUMERIC` across adjacent stages; the 49-entry `CLASSES` table is duplicated across Rust and K without compile-time checks.
- **Unproved panic sites:** `resolve` proves `result == words.len` (`no_alloc`, `no_trap`), not `class <= 49` or that `class == 0` has a base; `materialize` panics on violations (`CLASSES[class - 1]`, `last.expect(...)`).
- **Syntax/ergonomics:** Sequential `if`s in `resolve` (instead of `else if` or `match`) obscure mutual exclusivity and risk extra branch checks.

#### 4. Path to Faster K With Guarantees Intact (Hypotheses)
On `ascii tokens`, K is +132.7% vs Shipping Rust and +26.3% vs Matched Rust, implying ~84% of the regression is two-pass 32-scalar staging (`words`, 512B `source`, `materialize`), not K itself. Testable hypotheses:
- **Cross-language ThinLTO / LLVM bitcode inlining** of `resolve` into `scan_window` to remove FFI overhead while preserving `no_gc`/`no_alloc`/`no_trap` and Lean proofs.
- **Single-pass K chunking without callbacks:** pass UTF-8/scalar slices and read-only class tables to K, writing resolved tokens directly into a host-owned buffer and stopping on `CJ` so Rust invokes `strict` at the boundary.
- **Amortize calls and simplify branches:** raise `INPUTS` (synchronous stack only, zero future-size growth) and replace sequential `if`s in `resolve` with `else if` or a class-map table.
