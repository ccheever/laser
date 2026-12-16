# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/walkdraft60.txt, SHA-256 638e527c4d8fdc941b700960ca505d5b957636ddf1daf440057ee979c38b32a6

## 0046.036 — Vector EOR

The narrow extension is justified by the proposed schedule. The projection theorem alone does not establish correctness of the six returned fields or the convergence test.

- Prove that the two folded difference words are jointly zero iff all four old and new words agree. Connect that theorem to decoded instructions and returned lane order.
- Test the OR substitution with **equal, nonzero operands** in each half independently. Include tied destinations, identical sources and nonprojectable expressions feeding EOR.
- The highest-value compiler improvement is preserving verified vector results across an inline block boundary. Inspect whether the consumer introduces lane extraction, reloads or scalar reduction. Consider a verified loop-carried vector accumulator if those costs survive linking.

## 0046.037 — Reverse traversal

Dropping ten fields is sound given fixed uses and a completed first pass. The remaining risks are validation and state transitions.

- The prototype mutates before discovering malformed later rows. Test late invalid successors and handlers against byte-identical initial buffers. Distinguish internal failure from ordinary exhaustion so callers cannot resume invalid scratch.
- Exercise a self-loop with nonempty uses and initially unchanged after. Test resumed passes from arbitrary states. The monotonicity bound applies to empty initialization.
- Prioritize reusable, borrow-scoped evidence that validated offsets permit four-word accesses without overflow. Bind it to immutable graph contents and target extents. Verify that mutation or rebinding cannot preserve stale evidence.

## Performance controls

The previous thin Rust loss supports moving the boundary. It does not establish that exact arithmetic will win.

Give optimized Rust the same validation guarantees, carried fallthrough, first-pass specialization, sticky differences and unconditional-store alternatives. Also measure tuned Rust free to retain its preferred representation and unchanged shipping Rust end to end. Separate representation savings from compiler gains.

K’s strongest opportunity is eliminating repeated guards and successor reloads while retaining verified bounds. Measure actual fallthrough frequency, branch misses, spill traffic and stores before choosing a schedule. Require paired uncertainty bounds for integrated costs and primary workloads. Keep shipping Rust while parity remains unresolved.
