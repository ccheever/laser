# LLP 0049.011, Nearly free extraction — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/research121.txt, SHA-256 a2cfc04d7713a1e03377f67912e327fa339cf72a8ba576c7b5c2ec8f9d9115b0

**Independent review, not a ratification. Packet only; nothing was run.**

## Challenges

- **Baseline.** Rust can already read its own storage without a layout change: `live_in.iter().map(|s| s.len()).sum()` is zero-copy today. That is the no-change option and the arm K must beat; 0.521 against by-value `len()` is not. Add a Rust arm using NEON intrinsics for the same six instructions; if it ties, K has no codegen edge.
- **Shipping.** The emitter makes individual queries, where K is only at parity. Report consumption's share of analysis-plus-consumption time.
- **Host contract.** It leaves unspecified:
  - the remainder when `len % 4 != 0` (the loop silently drops it);
  - the empty-slice pointer;
  - whether `4·len` fits `u32`;
  - no retention after return.

  The field is private, so any view is a host change.
- **Proof.** The five approvals are in the consumer. Nothing shown ties the `unsafe asm` words to the reference body or accounts for the v0/v1 clobbers, and "same guarantees" rests on that.
- **Selector.** `check` rejects duplicate windows, so it forbids unrolling. It tests reachability, not cycle membership or dataflow.

## Requirements

- An isolated transparent copy with a lifetime-tied view, plus the recompiled unchanged control.
- Stated remainder, empty and width rules.
- Evidence that the asm equals the body.
- Checksum equality across arms.
- The real per-function length distribution.

## Experiments

1. **Typed chunk loan** (`Slice[[u64;4]]`): puts the bounds fact and remainder rule in the type.
2. **Loop-carried vector state** across blocks with a proven lane bound, deferring `uaddlv`/`umov`. This is the plausible way past LLVM, because K states the bound the vectorizer must rediscover.
3. **Infallible export** returning in a register: drops the status and out-pointer.
4. **Multi-span call**: one crossing per function for both vectors.
5. **Cycle demand**: the window must sit inside a loop component.

## Stop tests

- The transparent control shifts Ibex3 code or timing: drop the view.
- K plus the view does not beat the in-place Rust iterator on real fragmentation: keep the no-change option.
- The chunk loan yields the same object and proof count as `blocks` plus `tail.take`: do not add it.
- The cycle demand accepts a mutant with the words outside the loop: do not ship it.
- Consumption share is within noise: end the performance track.
