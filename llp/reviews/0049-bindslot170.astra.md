# LLP 0049.017.009, Composition across modules — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bindslot170.txt, SHA-256 6fe0ae4cabdc5cd69d32c8bc14ae082ab14248eae554bfba7e63c3ec9c37c60a

**Verdict — ready to land as an opt-in research experiment once the rerunning suite passes.** No blocking soundness defect found in the supplied revision.

- **Tail-call collapse fixed.** `edit_parent` checks destination existence and `U32` type before collapsing the call. Mutating both destination and return to `u32::MAX` or slice slot `0` correctly isolates the missing-slot and wrong-type checks.
- **Open binding strengthened.** Replacing hook 1 with hook 0 preserves closed commands but must fail `Direct.open0`. This directly tests independent site identity.
- **Demands separated correctly.** `requiredCopy` independently fixes copy semantics. `Pin` fixes original instruction words. Double and rebound exercise distinct refusals. The publication controls distinguish initialized scratch from published results.

**Nonblocking hardening.** Read-only `SliceTake` and `SliceTail` still accept malformed source indices because the writable check short-circuits. For example, substituting `u32::MAX` can expose a default view. Validate both local indices and slice types explicitly, with a mutation test. Checked IR and the pinned schedule currently constrain this risk.

**Rust comparison.** The inline-permitted Rust variant addresses the earlier artificial restriction. Secondary Clang LTO is useful, although its Rust comparator still disables inlining. Add a combined variant. K should explore cross-module inlining, eliminating guards proven redundant at internal entries, and forwarding the last stored value while preserving public rejection paths and ownership guarantees.

Linked application execution and byte-decoder verification remain outside the demonstrated result. No performance or adoption conclusion follows.
