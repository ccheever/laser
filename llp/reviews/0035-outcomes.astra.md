# LLP 0035 closed outcomes review — Astra 6.3 via Codex CLI (gpt-6.3-astra)

**Date:** 2026-12-13
**Method:** Independent read-only review. Independent packet with the proposed experiment, research, prior generated bindings, compiler sources and K and Rust controls. No reviewer saw a peer response.
**Input:** Laser-Outcomes.cUcEkh/panel/outcomes.txt, SHA-256 e0b8bed4ed56c8c3fb8db5b4d9fb7372c103b6b9dcc490872d8bab6330fa2d49
**Redacted:** No substantive redactions. Trailing whitespace normalized.

## Must fix before the experiment

1. **P0 — Make the foreign boundary valid even when the producer misbehaves.** The baseline fails to compile because `Outcome` lacks `Default`. Adding that trait would leave the more serious defect intact. A foreign write through `*mut Outcome` can create an invalid Rust discriminant before validation. Use a separate raw `repr(C)` struct throughout, including callback arguments and outputs. Initialize its tag to an invalid sentinel, check call status first, then decode. Test success without an output write, unknown tags, and traps with partially written outputs. The emitted C switch also needs a defined failure path wherever unchecked tags can reach it.

2. **P0 — Specify who retains work after a decoding failure.** An unknown result after publication cannot safely become a retryable refusal. Require owner poisoning on that path, including callback failure after mutation. Verify ordinary refusal preserves every row and queued obligation, interrupted publication prevents reuse, and byte loans end on every error path. Fieldless outcomes should remain copied values without route ownership or `Arc` cloning.

3. **P1 — Close the compatibility and authoring gaps.** Preserving the unversioned C symbol means existing generated Rust consumers can still link through it. State the migration boundary explicitly. Bind new generated consumers to signatures covering enum inputs as well as results, qualified type identity, ordered names and tags. Test stale pairs in both directions, including parameter-only reorders and unrelated same-shaped sums. Have K diagnostics enumerate missing variants. Measure whether adding a refusal forces callers to reconsider write authorization, including Rust wildcard and TypeScript numeric escape cases. The three-case example omits the fragment’s existing insufficient-holds outcome.

## Adoption gate

4. **P1 — Separate representation cost from foreign-call and algorithm costs.** The Rust planner shown returns integers. The exhaustive Rust mutation establishes a diagnostic advantage, not a runtime baseline. Compare numeric and exhaustive implementations in both languages, equivalent Rust behind the same checked ABI, and shipping Rust end to end. To beat optimized Rust, try retaining validated tags in registers across inlined plan/apply, eliminating redundant checks and scratch writes on short paths. Give Rust the same opportunity. Inspect optimized output and record paired uncertainty, allocations, stack use and integrated costs by workload. Continue experimentation after correctness and ownership checks pass. Require credible parity on every primary workload before replacement.
