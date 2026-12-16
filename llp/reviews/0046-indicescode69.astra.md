# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indicescode69.txt, SHA-256 1798037b4291a80aeccffbcbdc580bce3e7821d3e5d9c50a5b8dc46a490a35cd

**High priority — paired-load destination aliasing.** `Validation::apply` applies both field predicates independently, even when `m.a == m.b`. Discovery rejects duplicate destinations, but consumption has no equivalent guard. Consider validated records `[0, 1]` where only slot 0 must be below a target length of 1. A subsequent `ldp w6, w6, [x2]` could attach slot 0’s bound to slot 1’s value. Arm64 treats overlapping pair-load destinations as constrained unpredictable. The supplied parser ends before any rejection is visible. Require explicit rejection and a negative test covering consumption after publication.

**High priority — flag provenance remains unverified.** `State::test` relies on the omitted `spans::previous`. Test `cmp w2,w1` followed by `mov x2,#1` and `b.hs invalid`, with original index 0 and length 1. The comparison succeeds while the replacement index is outside the view. Require an immediate unique producer or proof that its operands survive unchanged. Repeat with a predecessor bypassing the comparison. Rechecking edges through the same transfer function cannot detect this error.

**Publication and replay.** The forward-body predecessor restriction, live-field exclusion, zero-position initiation and exact-end check look conservative. I found no definite missed-edge publication in the supplied graph construction. However, `SpanCheck::Elements` does not verify the advertised publication set against `confirmed`. Record required validation IDs explicitly and check each at consumption, allowing independently verified empty extents. This would catch a mistaken publication even when the sampled access happens to fit.

**Arithmetic and joins.** I found no definite wrap or width error under the stated structural gate. Add differential tests around `MAX`, X subtraction with nonzero upper halves, sentinel/non-sentinel joins, and equal branch destinations. The packet supplies no results establishing those cases.

**Rust comparison.** The packet establishes neither coverage gains nor performance parity. Compare optimized equivalent Rust and shipping Rust separately, including preparation, validation, scratch initialization, integrated execution and memory. K could win by vectorizing immutable validation and reusing proven field bounds across repeated solver passes while preserving failure order and pre-write validation. Give optimized Rust the same opportunity. Measure paired workloads with uncertainty and inspect generated code before attributing gains to inference.
