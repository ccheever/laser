# LLP 0049.017.012.000, Four word registers at the cut — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent assessment of the implementation and results. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/quadresult232.txt, SHA-256 1eab802a41bb2e604e0ea74e609aded750c6712a9ea9310b9869e6f942958cbc

**Revise. Not ratified.**

**Keep:** real-content facts re-proved on every backedge, non-wrapping span, single physical clobber, per-operation concrete controls.

**Revise:** "carry four index vectors" and "peel tails" rest on two refusals sharing one diagnostic. Rust derives three index vectors per iteration at parity, so these are proof-budget workarounds, not cost rules.

**Withdraw:** any claim that K's reader beats Rust. With the writer equal (`same`), Ramp is never faster and slower in 47 of 54 (to 1.062). Chain wins over `iterator` come from the Stride writer; `fused` is naive single-loop Rust. Supported: within 3% from 256 words using LLVM's own schedule; behind at most lengths ≤17 (Peeled 2.0× at one word, 1.46× at eight).

**Comparison gaps:** no shipping counterpart; Rust arms are `inline(never)` behind function pointers, understating shipping Rust at short lengths; build flags absent; intrinsic listing truncated; 8M-word runs memory-bound.

**Limits:** runtime binding unverified; allocation premise assumed; Signal's stale-plan rejection needs a `run_tac` pre-check; two transfers, same model family, examples supplied.

**Next (untested):** scope `keep` facts to labels, established on the entering edge. A length-first scalar path then needs no vector setup or dead index updates, and invariants stop being entry-global. Peeled already leads iterator at 7 and 15 words (0.91, 0.95).
