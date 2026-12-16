# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/maxstudy62.txt, SHA-256 6196c802fb2ace32a885b19078e8b4d2d22dc1e7d00a32b89e3a003ba507ccad

Packet only; nothing run. Proposals, not decisions.

## Verdict
The lane-tied inline block is the wrong unit. In the listing, 0x334–0x340 and 0x364–0x378 are Clang converting between the scalars K declares at the join (`p..s`, `m0..m3`) and the vectors the block demands. 0x37c–0x388 re-test the bound 0x324 already established. Ten transfers and two redundant compare-branches surround six selected instructions. That is a K typing and evidence gap, not a Clang failure.

## Rust comparisons
- **Rebuild win:** the 19% is algorithm and layout against a rebuild, not a language result.
- **Tuned Rust:** it skips conversion and preflight and uses native indices, so its 12–13% lead mixes validation and representation.
- **Best schedule:** no Rust control has the full combination or NEON intrinsics, so Rust hasn't had its best schedule either.
- **Carry:** it gained 42–43% in Rust and 25–28% in K, which suggests K loses value at the join, or the baselines differ.
- **Unstated:** rustc versus Clang LLVM versions, target features, LTO, panic strategy, whether `fuel` costs per iteration, variance. Report per-row linked instruction counts beside time.

## Beating Rust at equal guarantees
- **Checks:** safe Rust keeps them or goes `unsafe`. K can discharge them by proof, since `valid()` already establishes every successor and handler offset.
- **Codegen:** Rust observes it. K can require it and fail with a witness.
- **Assembly:** Rust `asm!` is unproved. K's is checked against portable meaning.

## RFCs, in order
1. **Matched protocol.** Compare portable K, equivalent Rust, hand asm and K-requested asm, with the same LLVM major and failure behavior, plus the missing Rust control. If hand asm loses to tuned Rust, change the algorithm.
2. **Vector values.** Add a portable `u64x2` with pair semantics, lowered to `uint64x2_t`. Blocks bind whole registers, rows load and store pairs, and `diff` accumulates in vectors. Test: zero transfers.
3. **Scoped evidence.** `valid` returns a witness tied to the immutable borrow of `graph` and `edges`. One guard covers an equal-length family, and checks return when the borrow ends. Test: one bound test per row.
4. **Run kernel.** Execute maximal fallthrough runs in one inner loop so the join happens per run, not per row. Portable first.
5. **Exact loop leaf.** An authored private function with labels, one back edge, a strictly decreasing counter, hoisted guards, several `edit` destinations disjoint by ownership, declared clobbers, zero stack and CFI. The existing assembler builds it, so no backend. Proof: body equivalence plus a Lean induction schema.
6. **Linked requirement.** Extract the final symbol, compare pinned words modulo declared relocations, and account for every copy. Pin authored regions only.
7. **Evidence store.** Content-addressed by words, model version and witness hash, with quota and collection, replacing fresh directories. Test: an unrelated edit replays zero proofs, and JSON reports peak and retained bytes.

Tiers, never inherited: observed, differential, result-proved, ABI-and-footprint-proved, linked-verified.

## Conflicts
- **2–4 versus 5:** 2–4 may reach parity alone, leaving 5 for residue. Withdraw inline lane-tied blocks from hot loops regardless.
- **6 versus upgrades:** it breaks on every toolchain bump unless pins stay narrow.
- **5 versus the 64-word cap:** cap the body, not the trip count.

## Aggressive alternatives
- **Pin Clang's output.** Promote an observed function to required words and, inside the fragment, prove them against portable K. That is translation validation without authoring.
- **Whole pass exact.** Make the slow path an out-of-line call under a custom clobber contract.

## Missing dimensions
Unwind and debug info for exact regions, loop alignment, feature dispatch, atomics, rounding modes, non-temporal stores, stack bounds from `-fstack-usage`, toolchain pinning, lost-choice diagnostics, and x86-64 as deferred tables.

## Decisive tests
- K-requested bytes equal hand asm after linking.
- One flipped word fails with a diff.
- One removed guard fails the proof.
- Matched K beats matched Rust on retired instructions.
