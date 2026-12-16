# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode320.txt, SHA-256 e58e288deddef2923643f58b0cdb94a232773b6db5d7f1adcc77c9b39be1db64

**One concrete diagnostic blocker. No demonstrated unsound approval in the supplied diff.**

- **`lean_diag.rs` — ambiguous rejection is misclassified.** When every cutpoint fails and no explicit dependency exists, `has_dependencies` is false and the function receives `CutpointFail`. Lean’s `modWellFormed` can produce exactly that reply without checking a body. Reproduce with two independent functions, duplicate parameter IDs in the serialized IR, and no producer notes. Expect `LEAN_INDETERMINATE`, without loop advice. Remove the dependency prerequisite for indeterminate classification. Preserve independently evidenced producer failures.

**Required regression coverage**

- **Cutpoint propagation.** The new failure examples use direct recursion. Add a genuinely failing loop cutpoint, a forward caller with independently provable arithmetic, and an unrelated successful function. Verify mixed-mask attribution, complete caller revocation, unaffected unrelated approvals and strict rejection.
- **Guards and traces.** The Wasm guard test lacks a result theorem. Give `leaf` `requires x<=3`, `ensures result>=1`, and `return x+1`. Have the caller subtract one. Verify that input 4 fails before publishing output, while valid inputs benefit from the theorem. Repeat with overlapping edits and compare trace-local identities across declaration orders and widths.

**Graph and identity** look sound in the shown implementation. Iterative SCC ordering preserves member order, and fresh replay checks scheduled IDs including empty rows. The packet does not establish exhaustive scanner coverage or downstream trace consumption.

**Performance.** Seven joins losing zero sites and identical spatial and dash objects establish no speedup or Rust parity. Benchmark equivalent optimized Rust with matching obligations. K could reduce verification overhead through ID-indexed witness lookup and certified-callee membership, preserving Lean’s independent checks. Measure compilation time and memory separately from execution.

No ratification.
