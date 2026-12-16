# LLP 0038, Paired cut checks and LLP 0038.008 — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the guarded experiment, its first timing run and Draft LLP 0038.008 before the direct comparison revision. See LLP 0038 for the retest and dispositions.
**Input:** Laser-CutPairs.Es3NC7/panel/cutpairs.txt, SHA-256 257856a55e8a018b698649b13926fcf365a9c76fbf05b609a009c70a555a2fbb

### Exact3 paired cuts — KEEP experimentally

Keep shipping Rust. The guarded implementation has convincing differential coverage, and the short immutable borrow of live rows and mask preserves ownership without introducing stale cached state. Confirm the generated ABI cannot retain either view and that its `.expect` cannot fail for every representable input. Lean’s `sameCuts` establishes model agreement only.

Correct the “last equal row” comment. For unordered `[4,5,4]`, searching for `4` selects index 0. Specify the pinned search schedule and test this example with conflicting safety bits. Exhaustively compare small unordered arrays, duplicate masks, reversed endpoints and both execution modes against Rust. Document intentional `usize` truncation separately from view-length checks.

The primary direct regressions against matched Rust are **43% captured and 72% spaced**. Public spaced widths lose 22% against shipping. Integrated parity remains unresolved. ASCII improves against previous K but loses 31% against matched Rust. RTL’s 107% regression against matched Rust despite zero key calls warrants investigating adapter overhead and code layout.

Inspect linked assembly and add a separately compiled Rust control with equivalent checked ABI and return representation. Retain optimized intraprocedural Rust as the adoption baseline. Try returning the two candidate bases directly, comparing `u32` keys with `<=`, and fusing final equality and mask checks. This could eliminate widening, redundant probes and result reconstruction. Prove equivalence for arbitrary row order. Benchmark checked batching over one immutable borrow if crossings dominate. Repeat paired measurements, allocator accounting and text-size comparisons. Proceed experimentally once ownership checks pass.

### RFC 0038.008 — REVISE

The named widening is readable. Keep existing syntax and defer implementation until the direct-base experiment establishes whether this port still needs the rule.

Require a kernel-checked lemma deriving the bound from pre-assignment source-fit evidence through both wraps and assignment. Append it only on the specified fallback, preserving witness order. Verify the actual cast reaches that fallback.

Test zero, maximum, negative and oversized model values, destination reassignment, source reassignment, branch joins, self-casts, stale certificates and overflowing subsequent additions. Check cold and warm replay across the corpus. Measure hypothesis growth, witness bytes, verification time, peak memory and emitted instructions. Withdraw if the guards already optimize away and broader ergonomic benefits fail to justify verifier complexity.
