# LLP 0044, Performance control with evidence — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/controls204.txt, SHA-256 aaf3a12253a52934721f94e8b88a0ea6d63132f487210d5f2fe01b618b82d73d

## Ranked sub-RFC experiments

### 1. Reject misleading query results

Extend 0034.005. Gate `query layout` on the same entry and dependency checks as `check`. Emit target, stage and source identity in JSON. Apply the same validity test to effects queries.

- **Cheaper alternative** — Run `check` separately and record both exit statuses.
- **Counterexample** — A valid `Shape` beside `missing()` produces plausible layout information from an invalid program.
- **Test** — Repair the entry, break an import, change target, then repeat after dependency edits and clean builds. Measure startup-inclusive warm and cold latency.
- **Withdraw** the combined implementation if it returns stale success or exceeds the two-second warm median. Retain invalid-result rejection.

### 2. Explain one optimized caller

Extend 0034.008. Select one game-math caller using `GMV2`. Add opt-in inspection that associates its generated C with optimized compiler output. Record surviving loads, stores and calls where identifiable.

- **Cheaper alternative** — Archive existing compiler products with a handwritten comparison.
- **Counterexample** — Two source-level vector copies disappear after inlining. Counting them predicts fictitious savings.
- **Test** — Compare ordinary and deliberately uninlined builds, inspect both independently, and exercise a missing backend tool.
- **Withdraw** automatic attribution if it mislabels eliminated or merged operations. Preserve artifact access and explicit unknowns.

### 3. Scan grid names directly

Extend 0034.000. Test a borrowed byte scan against the existing validation path. If inspection finds an intermediate copy, remove only that copy. Preserve validation order and loan duration.

- **Cheaper alternative** — Reuse existing caller storage.
- **Counterexample** — A malformed name spanning segments changes the first reported failure when scanned independently.
- **Test** — Differentially compare every split of short valid and invalid inputs, including empty segments. Measure the complete caller, bytes moved and cleanup.
- **Withdraw** if borrowing changes accepted inputs, failure position or ownership, or if no avoidable movement survives optimization.

### 4. Specialize fixed storage narrowly

Extend 0034.001 with a `u8` counterpart to the existing private `u32` helpers. Then separately test whether a dominating capacity check can eliminate a repeated check within one edit loan.

- **Cheaper alternative** — Keep the checked `u32` implementation as control.
- **Counterexample** — Hoisting a batch check rejects writes that previously succeeded before the first refusal.
- **Test** — Exhaust short operation sequences at capacities zero through four against an independent queue model. Compare contents, count, status and loan termination after every operation.
- **Withdraw** either change independently on semantic disagreement or absent integrated benefit.

## Rust comparison and deferrals

The shipping-Rust edge win cannot establish a storage advantage. Equivalent contiguous Rust won all three reported workloads. Keep graphs separate. Compare matching and freely optimized Rust plus shipping Rust, charging both sides for clearing, segmentation, retained storage and growth. Record flags, boundaries, peak memory and paired intervals. Require an upper 95% K/Rust time-ratio bound ≤1 on every primary integrated workload before replacement.

Defer general allocators, register controls, new SIMD, exact encodings and backend work. Existing verification, emitters and downstream optimization remain trusted. These experiments establish bounded evidence only.
