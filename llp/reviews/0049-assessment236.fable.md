# LLP 0049.017.013, Checking callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent implementation assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/assessment236.txt, SHA-256 571cf1f77a09b0a1d429a726c83082e6991e269c636712d4e27ab16189b22a7f

**No concrete blocker to landing all four as experimental work within their stated scope.** This is not ratification. I ran nothing.

**Directions against their claims**

- **Regions:** holds as a logical frame only.
- **Joins:** caller path replay is gone, but plans still match temporaries one for one.
- **Reuse:** the freeze makes same-author transfer credible. 108 of 168 swap detections confirm call-site binding is unproved.
- **Loop fragments:** the only trial answering the underlying question.
  - **Changed:** total size of a procedure with headers (256 words to 1,024 steps) and reusable addresses.
  - **Unchanged:** one view, per-path tail replay, inline expansion.
  - **Evidence gap:** peak fragments are 50 and 54 words and path steps equal words, so accepted code never exercises the per-root limit or shared-suffix charging.
  - **Withdrawal risk:** both examples unroll one definition, close to the "only padding fits" line.

**Rust comparison**

- The ABI control shares the bridge, yet K is 1.13–1.25× on mixed lengths. That cost is the leaf schedule, so "revise the bridge" addresses only the ABI-to-direct gap.
- The 257-word win vanishes at 4,096 with both in L1. It is unexplained and should not be read as throughput.
- `-O` without LTO, against a naive scalar control, is not optimized shipping Rust.

**How K could win with the same guarantees (untested)**

- Summaries prove success, so a second proved entry could return in `w0`, dropping the status check and out-slot store.
- Proved clobber sets let a verified caller keep values in registers across calls.
- Sweep is bound by one add per word. A vector prefix with an off-chain block sum writes identical words, which LLVM is unlikely to derive. It needs associativity in value comparison.

**Advice, not conditions**

- `fragment_tests.rs` negatives over `authored` have no `= true` anchor and may pass vacuously.
- Reword the summary row as total size, not fragment capacity.
