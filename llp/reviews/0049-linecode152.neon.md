# LLP 0049.019, Incremental line fitting — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/linecode152.txt, SHA-256 929e9434b2c44e993a09ee6f628f915a405746663c02306b7d847a21c5ea3f32

**Verdict:** No blocking soundness defects. The change stays within the unchanged `Checker.lean` contract: `project` only emits 2-index `FarkasCG` proofs citing pre-call (`< start`) and callee-post (`start..orig_len`) hypotheses from `afterCall`, never sibling conclusions. In `witness_ctrl.rs`, `result_hint` restricts parameters to `ParamMode::In` (empty `havocVars`), `call_facts` rejects `dst`-argument overlap (matching Lean's `argsOverlapMod`), and `post_certs.len() == after_hyps.len()` prevents positional certificate shifts.

**Non-blocking defects & simplest fixes:**
1. **Weaker-before-stronger duplicates (`call_bounds.rs`):** `covered` checks `h.rhs <= rhs`. If `facts` lists `result <= n` before `result < n`, both `result <= used` and `result < used` enter `extra`, wasting the 4-fact cap. *Fix:* before `extra.push`, run `extra.retain(|(h, _)| !(h.coeffs == goal.coeffs && h.rhs > rhs))`.
2. **Silent test skip (`extents.rs`):** `a_result_cannot_cite_its_own_projected_bound` returns early when `find_lean_check_bin()` is `None`, silently dropping the only Lean tamper check. *Fix:* fail when Lean is expected (e.g., CI env flag) instead of returning silently.
3. **Minor regression surface:** appending up to 4 facts per call grows downstream `hyps`, potentially increasing later cutpoint sizes or triggering the `>128` cap on subsequent calls.

**Scope & missed evidence:**
- Reverse orientation (`y-result` + `x-y` → `x-result`) is unit-tested only, with no end-to-end Lean probe.
- Missing end-to-end tests for the 4-fact, `>8` invariant, and `>128` hypothesis limits, plus the RFC's requested proof-size, build-cost, and old-workload regression measurements.

**Performance vs Rust & K opportunities:**
Do not claim runtime speedup from proof transfer or dropping redundant helper parameters. Rust/LLVM already removes dead parameters and many loop bounds checks via inlining and range analysis; K's safe opportunity here is cleaner, composable verified helper interfaces—any speed claim requires matched end-to-end benchmarks.
