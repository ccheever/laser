# LLP 0044, Performance control with evidence — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/controls206.txt, SHA-256 0038d66b1eb71fbe3af40ef0c04c009d9d3c1eb50a19800e8cea8b3fa7c49cbc

| Experiment | Recommendation |
|---|---|
| 0044.000 — Resource queries | **Proceed** |
| 0044.001 — Byte cursor | **Revise** |
| 0044.002 — Object inspection | **Proceed** |
| 0044.003 — Local optimization | **Proceed** |

### 0044.000 — Proceed

The revised IR attribution and graph-content binding address the principal objections. Test a provider body change that preserves its declared allocation bound. The explanatory answer may legitimately remain identical while the graph identity changes. Require both outcomes to agree with fresh execution. Measure warm invalidation cost separately from avoided analysis.

### 0044.001 — Revise

The prefix contract still implicitly assumes an empty cursor. With capacity four, count three and two incoming bytes, only one succeeds. The first refusal occurs at input index one.

Specify initial count `k`, accepted length `min(c − k, n)` and preservation of the existing prefix. Alternatively, explicitly restrict the bulk comparison to empty cursors and test incremental writes separately.

K could exploit the private count invariant to establish remaining capacity once, then lower a proven independent contiguous prefix to bulk copying. Preserve observable refusal and source evaluation order. Give optimized Rust the same opportunity.

### 0044.002 — Proceed

Relocations and archive-member identity make the evidence materially stronger. Add a failed rerun over a previously successful listing path. Consumers must be able to distinguish the prior artifact from evidence for the failed invocation. Keep unresolved provenance explicit.

### 0044.003 — Proceed

The wrong-path control now discriminates fallback from actual execution. For binary32, test `(1 + 2⁻²³) × (1 − 2⁻²³) − 1`. Separate rounding produces zero, while fusion produces `−2⁻⁴⁶`.

Prioritize eliminating temporary storage in validation and exposing GMV2 operations to inlining and scalar replacement across module boundaries. Preserve strict rounding and loan guarantees.

### Rust comparison

The queue results establish no general K storage advantage. Compare optimized Rust borrowing the original input, matching bounded-prefix semantics and retaining equivalent optimization visibility. Charge joining, initialization, cleanup and retained storage consistently. Report forced-boundary results as diagnostics. Require integrated paired evidence against freely optimized equivalent Rust before claiming parity.
